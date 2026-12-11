use crate::models::{AppSettings, NotePage, NotesData, RecycleItem};
use rusqlite::{params, Connection};
use std::path::PathBuf;

pub fn data_dir() -> PathBuf {
    #[cfg(windows)]
    {
        let base = std::env::var("APPDATA").unwrap_or_else(|_| {
            dirs_fallback()
        });
        let dir = PathBuf::from(base).join("QuickNote-Tauri");
        let _ = std::fs::create_dir_all(&dir);
        dir
    }
    #[cfg(not(windows))]
    {
        let base = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        let dir = PathBuf::from(base).join(".quicknote");
        let _ = std::fs::create_dir_all(&dir);
        dir
    }
}

#[cfg(windows)]
fn dirs_fallback() -> String {
    std::env::var("USERPROFILE")
        .map(|p| PathBuf::from(p).join("AppData").join("Roaming").to_string_lossy().into_owned())
        .unwrap_or_else(|_| ".".into())
}

pub fn open() -> Result<Connection, String> {
    let path = data_dir().join("quicknote.db");
    let conn = Connection::open(path).map_err(|e| e.to_string())?;
    let _: String = conn
        .query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    init_schema(&conn)?;
    Ok(conn)
}

fn init_schema(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS pages(
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            content TEXT NOT NULL,
            readonly INTEGER NOT NULL DEFAULT 0,
            pinned INTEGER NOT NULL DEFAULT 0,
            sort_order INTEGER NOT NULL DEFAULT 0,
            updated_at TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS recycle(
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            content TEXT NOT NULL,
            deleted_at TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS settings(
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL);
        "#,
    )
    .map_err(|e| e.to_string())
}

pub fn load_notes(conn: &Connection) -> Result<NotesData, String> {
    let mut data = NotesData::default();
    let mut stmt = conn
        .prepare("SELECT id,title,content,readonly,pinned,sort_order,updated_at FROM pages ORDER BY sort_order")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(NotePage {
                id: r.get(0)?,
                title: r.get(1)?,
                content: r.get(2)?,
                read_only: r.get::<_, i64>(3)? != 0,
                pinned: r.get::<_, i64>(4)? != 0,
                order: r.get(5)?,
                updated_at: r.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?;
    for row in rows {
        data.pages.push(row.map_err(|e| e.to_string())?);
    }
    drop(stmt);

    let mut stmt = conn
        .prepare("SELECT id,title,content,deleted_at FROM recycle ORDER BY deleted_at DESC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(RecycleItem {
                id: r.get(0)?,
                title: r.get(1)?,
                content: r.get(2)?,
                deleted_at: r.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?;
    for row in rows {
        data.recycle_bin.push(row.map_err(|e| e.to_string())?);
    }
    Ok(data)
}

pub fn save_notes(conn: &mut Connection, data: &NotesData) -> Result<(), String> {
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    tx.execute_batch("DELETE FROM pages; DELETE FROM recycle;")
        .map_err(|e| e.to_string())?;
    {
        let mut stmt = tx
            .prepare("INSERT INTO pages(id,title,content,readonly,pinned,sort_order,updated_at) VALUES(?1,?2,?3,?4,?5,?6,?7)")
            .map_err(|e| e.to_string())?;
        for p in &data.pages {
            stmt.execute(params![
                p.id,
                p.title,
                p.content,
                p.read_only as i32,
                p.pinned as i32,
                p.order,
                p.updated_at,
            ])
            .map_err(|e| e.to_string())?;
        }
    }
    {
        let mut stmt = tx
            .prepare("INSERT INTO recycle(id,title,content,deleted_at) VALUES(?1,?2,?3,?4)")
            .map_err(|e| e.to_string())?;
        for r in &data.recycle_bin {
            stmt.execute(params![r.id, r.title, r.content, r.deleted_at])
                .map_err(|e| e.to_string())?;
        }
    }
    tx.commit().map_err(|e| e.to_string())
}

pub fn load_settings(conn: &Connection) -> Result<AppSettings, String> {
    let value: Option<String> = conn
        .query_row("SELECT value FROM settings WHERE key='app'", [], |r| r.get(0))
        .map_err(|e| e.to_string())
        .ok()
        .flatten();
    match value {
        Some(json) => serde_json::from_str(&json).map_err(|e| {
            eprintln!("[qn] invalid settings JSON, using defaults: {e}");
            e
        }).or_else(|_| Ok(AppSettings::default())),
        None => Ok(AppSettings::default()),
    }
}

pub fn save_settings(conn: &Connection, settings: &AppSettings) -> Result<(), String> {
    let json = serde_json::to_string(settings).map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO settings(key,value) VALUES('app',?1) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
        params![json],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
