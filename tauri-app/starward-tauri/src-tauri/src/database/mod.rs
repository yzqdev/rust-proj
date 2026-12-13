use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::errors::{AppError, AppResult};

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn open(path: &Path) -> AppResult<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
        let db = Self { conn };
        db.migrate()?;
        db.seed_catalog()?;
        Ok(db)
    }

    fn seed_catalog(&self) -> AppResult<()> {
        crate::repositories::games::GameRepository::new(self).seed_catalog()
    }

    pub fn path() -> AppResult<PathBuf> {
        let base = dirs::data_dir().ok_or_else(|| {
            AppError::InvalidArgument("cannot resolve application data directory".into())
        })?;
        Ok(base.join("starward-tauri").join("starward.db"))
    }

    fn migrate(&self) -> AppResult<()> {
        self.conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS schema_meta (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            INSERT OR IGNORE INTO schema_meta(key, value) VALUES ('version', '1');

            CREATE TABLE IF NOT EXISTS games (
                id TEXT PRIMARY KEY,
                display_name TEXT NOT NULL,
                short_name TEXT NOT NULL,
                install_path TEXT,
                version TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS play_sessions (
                id TEXT PRIMARY KEY,
                game_id TEXT NOT NULL,
                started_at TEXT NOT NULL,
                ended_at TEXT,
                duration_seconds INTEGER NOT NULL DEFAULT 0,
                FOREIGN KEY(game_id) REFERENCES games(id)
            );

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS screenshots (
                path TEXT PRIMARY KEY,
                game_id TEXT,
                file_name TEXT NOT NULL,
                created_at TEXT,
                is_favorite INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS gacha_records (
                id TEXT PRIMARY KEY,
                game_id TEXT NOT NULL,
                account_id TEXT,
                gacha_type TEXT NOT NULL,
                item_id TEXT,
                item_name TEXT,
                rarity INTEGER,
                time TEXT NOT NULL,
                source TEXT NOT NULL DEFAULT 'real'
            );
            "#,
        )?;
        Ok(())
    }

    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    pub fn conn_mut(&mut self) -> &mut Connection {
        &mut self.conn
    }
}
