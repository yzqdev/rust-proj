//! services/database.rs —— 对应 Go services/database.go。
//! 核心库 wave_gacha.db（WAL）+ 演示库 sqlite_demo.db。
//! Connection 用全局互斥串行化（与 Go SetMaxOpenConns(1) 口径一致）。

use crate::services::paths::{
    backup_dir, database_path, demo_database_path, ensure_directories,
};
use crate::services::types::{
    CheckResult, GachaRecordRow, PagedGachaResult, RecordQuery, RecordSummary, SqlResult,
};
use rusqlite::{params_from_iter, Connection};
use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex, MutexGuard};
use std::time::Instant;

pub static CORE_DB: LazyLock<Mutex<Option<Connection>>> = LazyLock::new(|| Mutex::new(None));
pub static DEMO_DB: LazyLock<Mutex<Option<Connection>>> = LazyLock::new(|| Mutex::new(None));

const CREATE_SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS "GachaRecords" (
  "Id" TEXT NOT NULL PRIMARY KEY,
  "Uid" TEXT NOT NULL,
  "CardPoolId" INTEGER NOT NULL,
  "CardPoolType" TEXT NOT NULL,
  "ResourceId" INTEGER NOT NULL,
  "QualityLevel" INTEGER NOT NULL,
  "ResourceType" TEXT NOT NULL,
  "Name" TEXT NOT NULL,
  "Count" INTEGER NOT NULL,
  "Time" TEXT NOT NULL
);
CREATE UNIQUE INDEX IF NOT EXISTS "IX_GachaRecords_Id" ON "GachaRecords" ("Id");
CREATE INDEX IF NOT EXISTS "IX_GachaRecords_Uid" ON "GachaRecords" ("Uid");
CREATE INDEX IF NOT EXISTS "IX_GachaRecords_CardPoolId" ON "GachaRecords" ("CardPoolId");
CREATE INDEX IF NOT EXISTS "IX_YhGachaRecords_RoleId" ON "YhGachaRecords" ("RoleId");
CREATE TABLE IF NOT EXISTS "YhAccounts" (
  "Id" TEXT NOT NULL PRIMARY KEY,
  "PhoneMask" TEXT NOT NULL,
  "Uid" TEXT NOT NULL,
  "AccessTokenEnc" TEXT NOT NULL,
  "RefreshTokenEnc" TEXT NOT NULL,
  "DeviceId" TEXT NOT NULL,
  "RoleId" TEXT NOT NULL,
  "RoleName" TEXT NOT NULL,
  "Protocol" TEXT NOT NULL,
  "ObtainedAt" INTEGER NOT NULL,
  "Remark" TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS "IX_YhAccounts_RoleId" ON "YhAccounts" ("RoleId");
CREATE TABLE IF NOT EXISTS "YhGachaRecords" (
  "DrawKey" TEXT NOT NULL PRIMARY KEY,
  "RoleId" TEXT NOT NULL,
  "Tab" TEXT NOT NULL,
  "ItemId" TEXT NOT NULL,
  "Name" TEXT NOT NULL,
  "NameSource" TEXT NOT NULL,
  "Draws" INTEGER NOT NULL,
  "Cumulative" INTEGER NOT NULL,
  "Ts" INTEGER NOT NULL,
  "Time" TEXT NOT NULL,
  "LuckyType" INTEGER,
  "PityMax" INTEGER NOT NULL,
  "PityPct" TEXT,
  "NearPity" INTEGER NOT NULL,
  "UpdatedAt" INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS "IX_YhGachaRecords_Role_Tab" ON "YhGachaRecords" ("RoleId", "Tab");
"#;

/// 打开并初始化核心数据库（WAL 模式，与原版一致）
pub fn init_database() {
    let dir = database_path().parent().unwrap_or(std::path::Path::new(".")).to_path_buf();
    let _ = std::fs::create_dir_all(&dir);
    let conn = Connection::open(database_path()).expect("open gacha db");
    let _ = conn.pragma_update(None, "journal_mode", "WAL");
    conn.execute_batch(CREATE_SCHEMA_SQL).expect("init gacha schema");
    *CORE_DB.lock().unwrap() = Some(conn);
}

/// 获取核心库连接守卫（懒初始化）
pub fn with_core_db<T>(f: impl FnOnce(&Connection) -> T) -> T {
    let mut guard = CORE_DB.lock().unwrap();
    if guard.is_none() {
        drop(guard);
        init_database();
        guard = CORE_DB.lock().unwrap();
    }
    let conn = guard.as_ref().expect("core db");
    f(conn)
}

/// 需要可变连接时（VACUUM / restore）
fn with_core_db_mut<T>(f: impl FnOnce(&mut Connection) -> T) -> T {
    let mut guard = CORE_DB.lock().unwrap();
    if guard.is_none() {
        drop(guard);
        init_database();
        guard = CORE_DB.lock().unwrap();
    }
    let conn = guard.as_mut().expect("core db");
    f(conn)
}

#[allow(dead_code)]
pub fn core_db_guard() -> MutexGuard<'static, Option<Connection>> {
    CORE_DB.lock().unwrap()
}

const RECORD_COLS: &str = "\"Id\",\"Uid\",\"CardPoolId\",\"CardPoolType\",\"ResourceId\",\"QualityLevel\",\"ResourceType\",\"Name\",\"Count\",\"Time\"";

fn row_to_record(row: &rusqlite::Row) -> rusqlite::Result<GachaRecordRow> {
    Ok(GachaRecordRow {
        id: row.get("Id")?,
        uid: row.get("Uid")?,
        card_pool_id: row.get("CardPoolId")?,
        card_pool_type: row.get("CardPoolType")?,
        resource_id: row.get("ResourceId")?,
        quality_level: row.get("QualityLevel")?,
        resource_type: row.get("ResourceType")?,
        name: row.get("Name")?,
        count: row.get("Count")?,
        time: row.get("Time")?,
    })
}

/// 批量 upsert 抽卡记录（分块 500，与原版一致）
pub fn upsert_records(rows: &[GachaRecordRow]) -> i64 {
    if rows.is_empty() {
        return 0;
    }
    with_core_db(|conn| {
        const CHUNK: usize = 500;
        for chunk in rows.chunks(CHUNK) {
            if conn.execute_batch("BEGIN").is_err() {
                continue;
            }
            for r in chunk {
                let res = conn.execute(
                    &format!(
                        "INSERT INTO \"GachaRecords\" ({RECORD_COLS}) VALUES (?,?,?,?,?,?,?,?,?,?)
                         ON CONFLICT(\"Id\") DO UPDATE SET
                         \"Uid\"=excluded.\"Uid\", \"CardPoolId\"=excluded.\"CardPoolId\", \"CardPoolType\"=excluded.\"CardPoolType\",
                         \"ResourceId\"=excluded.\"ResourceId\", \"QualityLevel\"=excluded.\"QualityLevel\",
                         \"ResourceType\"=excluded.\"ResourceType\", \"Name\"=excluded.\"Name\",
                         \"Count\"=excluded.\"Count\", \"Time\"=excluded.\"Time\""
                    ),
                    rusqlite::params![
                        r.id, r.uid, r.card_pool_id, r.card_pool_type, r.resource_id,
                        r.quality_level, r.resource_type, r.name, r.count, r.time
                    ],
                );
                if let Err(e) = res {
                    crate::log_errorf!("db", "upsert 记录失败 id={}: {}", r.id, e);
                }
            }
            let _ = conn.execute_batch("COMMIT");
        }
        rows.len() as i64
    })
}

pub fn delete_records_by_uid(uid: &str) -> i64 {
    with_core_db(|conn| conn.execute("DELETE FROM \"GachaRecords\" WHERE \"Uid\"=?1", [uid]).unwrap_or(0) as i64)
}

pub fn count_by_uid(uid: &str) -> i64 {
    with_core_db(|conn| {
        conn.query_row("SELECT COUNT(*) FROM \"GachaRecords\" WHERE \"Uid\"=?1", [uid], |r| r.get::<_, i64>(0))
            .unwrap_or(0)
    })
}

pub fn list_uids() -> Vec<String> {
    with_core_db(|conn| {
        let mut stmt = match conn.prepare("SELECT DISTINCT \"Uid\" FROM \"GachaRecords\"") {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = match stmt.query_map([], |r| r.get::<_, String>(0)) {
            Ok(iter) => iter,
            Err(_) => return Vec::new(),
        };
        let collected: Vec<String> = rows.flatten().filter(|u| !u.is_empty()).collect();
        collected
    })
}

fn select_records(where_clause: &str, params: &[&dyn rusqlite::ToSql]) -> Vec<GachaRecordRow> {
    with_core_db(|conn| {
        let sql = if where_clause.is_empty() {
            format!("SELECT {RECORD_COLS} FROM \"GachaRecords\"")
        } else {
            format!("SELECT {RECORD_COLS} FROM \"GachaRecords\" WHERE {where_clause}")
        };
        let mut stmt = match conn.prepare(&sql) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let rows = stmt.query_map(params_from_iter(params.iter()), row_to_record);
        let collected: Vec<GachaRecordRow> = match rows {
            Ok(iter) => iter.flatten().collect(),
            Err(_) => Vec::new(),
        };
        collected
    })
}

fn build_conditions(q: &RecordQuery) -> (Vec<String>, Vec<Box<dyn rusqlite::ToSql>>) {
    let mut conds: Vec<String> = Vec::new();
    let mut args: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();
    if let Some(uid) = &q.uid {
        if !uid.is_empty() {
            conds.push("\"Uid\"=?".into());
            args.push(Box::new(uid.clone()));
        }
    }
    if let Some(v) = q.card_pool_id {
        conds.push("\"CardPoolId\"=?".into());
        args.push(Box::new(v));
    }
    if let Some(v) = q.quality_level {
        conds.push("\"QualityLevel\"=?".into());
        args.push(Box::new(v));
    }
    if let Some(kw) = &q.keyword {
        if !kw.is_empty() {
            conds.push("\"Name\" LIKE ?".into());
            args.push(Box::new(format!("%{kw}%")));
        }
    }
    if let Some(t) = &q.start_time {
        if !t.is_empty() {
            conds.push("\"Time\">=?".into());
            args.push(Box::new(t.clone()));
        }
    }
    if let Some(t) = &q.end_time {
        if !t.is_empty() {
            conds.push("\"Time\"<=?".into());
            args.push(Box::new(t.clone()));
        }
    }
    (conds, args)
}

/// 分页查询（内存排序，与原版口径一致）
pub fn query_records(q: &RecordQuery) -> PagedGachaResult {
    let (conds, args) = build_conditions(q);
    let cond_sql = conds.join(" AND ");
    let param_refs: Vec<&dyn rusqlite::ToSql> = args.iter().map(|b| b.as_ref()).collect();
    let mut all = select_records(&cond_sql, &param_refs);
    let sort_by = crate::services::constants::valid_sort_by(&q.sort_by);
    let desc = q.sort_order != "asc";
    // Go sort.SliceStable + desc 用 !less 实现（非严格弱序），结果与 stable desc 等价
    match sort_by {
        "qualityLevel" => all.sort_by_key(|r| r.quality_level),
        "cardPoolId" => all.sort_by_key(|r| r.card_pool_id),
        "name" => all.sort_by(|a, b| a.name.cmp(&b.name)),
        _ => all.sort_by(|a, b| a.time.cmp(&b.time)),
    }
    if desc {
        all.reverse();
    }
    let page = crate::services::constants::clamp_i64(q.page.unwrap_or(1), 1, 1 << 30);
    let page_size = crate::services::constants::clamp_i64(q.page_size.unwrap_or(50), 1, 500);
    let start = ((page - 1) * page_size) as usize;
    let (mut five, mut four, mut three) = (0i64, 0i64, 0i64);
    for r in &all {
        match r.quality_level {
            5 => five += 1,
            4 => four += 1,
            3 => three += 1,
            _ => {}
        }
    }
    let total = all.len() as i64;
    let items: Vec<GachaRecordRow> = if start < all.len() {
        let end = (start + page_size as usize).min(all.len());
        all[start..end].to_vec()
    } else {
        Vec::new()
    };
    let rate = if total > 0 {
        five as f64 / total as f64 * 100.0
    } else {
        0.0
    };
    PagedGachaResult {
        items,
        total,
        page,
        page_size,
        summary: RecordSummary {
            total,
            five_star: five,
            four_star: four,
            three_star: three,
            five_star_rate: rate,
        },
    }
}

pub fn get_records_for_stats(uid: &str, card_pool_id: i64) -> Vec<GachaRecordRow> {
    select_records("\"Uid\"=?1 AND \"CardPoolId\"=?2", &[&uid, &card_pool_id])
}

pub fn get_all_records_by_uid(uid: &str) -> Vec<GachaRecordRow> {
    select_records("\"Uid\"=?1", &[&uid])
}

pub fn create_record(r: &GachaRecordRow) -> GachaRecordRow {
    with_core_db(|conn| {
        let _ = conn.execute(
            &format!(
                "INSERT OR REPLACE INTO \"GachaRecords\" ({RECORD_COLS}) VALUES (?,?,?,?,?,?,?,?,?,?)"
            ),
            rusqlite::params![
                r.id, r.uid, r.card_pool_id, r.card_pool_type, r.resource_id,
                r.quality_level, r.resource_type, r.name, r.count, r.time
            ],
        );
    });
    r.clone()
}

pub fn update_record(r: &GachaRecordRow) -> GachaRecordRow {
    with_core_db(|conn| {
        let _ = conn.execute(
            "UPDATE \"GachaRecords\" SET \"Uid\"=?1, \"CardPoolId\"=?2, \"CardPoolType\"=?3, \"ResourceId\"=?4, \"QualityLevel\"=?5, \"ResourceType\"=?6, \"Name\"=?7, \"Count\"=?8, \"Time\"=?9 WHERE \"Id\"=?10",
            rusqlite::params![
                r.uid, r.card_pool_id, r.card_pool_type, r.resource_id,
                r.quality_level, r.resource_type, r.name, r.count, r.time, r.id
            ],
        );
    });
    r.clone()
}

pub fn delete_record(id: &str) {
    with_core_db(|conn| {
        let _ = conn.execute("DELETE FROM \"GachaRecords\" WHERE \"Id\"=?1", [id]);
    });
}

/// 数据库完整性检查
pub fn check_database() -> CheckResult {
    with_core_db(|conn| match conn.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0)) {
        Ok(msg) => {
            if msg == "ok" {
                CheckResult { ok: true, message: "数据库完整".into() }
            } else {
                CheckResult { ok: false, message: msg }
            }
        }
        Err(e) => CheckResult { ok: false, message: e.to_string() },
    })
}

fn backup_name() -> String {
    format!("wave_gacha_{}.db", chrono::Local::now().format("%Y%m%d_%H%M%S"))
}

/// 备份数据库（VACUUM INTO），保留最近 30 份
pub fn backup_database() -> Result<String, String> {
    ensure_directories();
    let target = backup_dir().join(backup_name());
    let target_str = target.to_string_lossy().replace('\'', "''");
    with_core_db_mut(|conn| {
        conn.execute_batch(&format!("VACUUM INTO '{target_str}'")).map_err(|e| e.to_string())?;
        Ok::<_, String>(())
    })?;
    let backups = list_db_backups();
    if backups.len() > crate::services::constants::MAX_DB_BACKUPS {
        for old in &backups[crate::services::constants::MAX_DB_BACKUPS..] {
            let _ = std::fs::remove_file(backup_dir().join(old));
        }
    }
    Ok(target.to_string_lossy().into_owned())
}

/// 列出数据库备份（新在前）
pub fn list_db_backups() -> Vec<String> {
    ensure_directories();
    let mut out: Vec<(String, std::time::SystemTime)> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(backup_dir()) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.ends_with(".db") {
                let mtime = e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::SystemTime::UNIX_EPOCH);
                out.push((name, mtime));
            }
        }
    }
    out.sort_by(|a, b| b.1.cmp(&a.1));
    out.into_iter().map(|(n, _)| n).collect()
}

/// 还原数据库备份并重新初始化
pub fn restore_database(file_path: &str) -> Result<(), String> {
    let data = std::fs::read(file_path).map_err(|e| e.to_string())?;
    {
        let mut guard = CORE_DB.lock().unwrap();
        *guard = None; // Close + 置空
    }
    std::fs::write(database_path(), data).map_err(|e| e.to_string())?;
    init_database();
    Ok(())
}

// ---------------- SQLite 演示库（与核心库完全隔离） ----------------

const DEMO_SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS Categories (Id INTEGER PRIMARY KEY, Name TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS Products (
  Id INTEGER PRIMARY KEY, Name TEXT NOT NULL, CategoryId INTEGER, Price REAL NOT NULL, Stock INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS OrderItems (Id INTEGER PRIMARY KEY, ProductId INTEGER, Quantity INTEGER, Amount REAL);
"#;

fn get_demo_db() -> Option<MutexGuard<'static, Option<Connection>>> {
    let mut guard = DEMO_DB.lock().ok()?;
    if guard.is_none() {
        ensure_directories();
        let conn = Connection::open(demo_database_path()).ok()?;
        guard.replace(conn);
    }
    Some(guard)
}

/// 初始化演示库（reset=true 时清空重建）
pub fn init_demo_database(reset: bool) {
    let Some(mut guard) = get_demo_db() else { return };
    let conn = guard.as_mut().unwrap();
    if reset {
        let _ = conn.execute_batch("DROP TABLE IF EXISTS OrderItems; DROP TABLE IF EXISTS Products; DROP TABLE IF EXISTS Categories;");
    }
    if conn.execute_batch(DEMO_SCHEMA).is_err() {
        return;
    }
    let n: i64 = conn.query_row("SELECT count(*) FROM Categories", [], |r| r.get(0)).unwrap_or(0);
    if n == 0 {
        let _ = conn.execute_batch("INSERT INTO Categories (Id, Name) VALUES (1, '角色'), (2, '武器')");
        let products: [(&str, i64, f64, i64); 5] = [
            ("维里奈", 1, 160.0, 12),
            ("安可", 1, 160.0, 8),
            ("卡卡罗", 1, 160.0, 5),
            ("千古洵流", 2, 160.0, 20),
            ("飞景", 2, 90.0, 30),
        ];
        for (i, (name, cat, price, stock)) in products.iter().enumerate() {
            let _ = conn.execute(
                "INSERT INTO Products (Id, Name, CategoryId, Price, Stock) VALUES (?,?,?,?,?)",
                rusqlite::params![(i as i64) + 1, name, cat, price, stock],
            );
        }
        let _ = conn.execute_batch("INSERT INTO OrderItems (Id, ProductId, Quantity, Amount) VALUES (1, 1, 2, 320), (2, 4, 1, 160)");
    }
}

fn normalize_sql_value(v: rusqlite::types::Value) -> serde_json::Value {
    match v {
        rusqlite::types::Value::Null => serde_json::Value::Null,
        rusqlite::types::Value::Integer(i) => serde_json::Value::from(i),
        rusqlite::types::Value::Real(f) => serde_json::Value::from(f),
        rusqlite::types::Value::Text(s) => serde_json::Value::from(s),
        rusqlite::types::Value::Blob(b) => serde_json::Value::from(String::from_utf8_lossy(&b).into_owned()),
    }
}

/// 在演示库上执行任意 SQL（SELECT 返回行表，其他返回影响行数）
pub fn execute_demo_sql(sql: &str, params: &[serde_json::Value]) -> SqlResult {
    let started = Instant::now();
    let mut result = SqlResult::default();
    let Some(guard) = get_demo_db() else {
        result.error = Some("演示库不可用".into());
        return result;
    };
    let conn = guard.as_ref().unwrap();
    let mut stmt = match conn.prepare(sql) {
        Ok(s) => s,
        Err(e) => {
            result.error = Some(e.to_string());
            result.elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
            return result;
        }
    };
    let column_count = stmt.column_count();
    let bind_values: Vec<rusqlite::types::Value> = params
        .iter()
        .map(|p| match p {
            serde_json::Value::Null => rusqlite::types::Value::Null,
            serde_json::Value::Bool(b) => rusqlite::types::Value::Integer(*b as i64),
            serde_json::Value::Number(n) => {
                if let Some(i) = n.as_i64() {
                    rusqlite::types::Value::Integer(i)
                } else {
                    rusqlite::types::Value::Real(n.as_f64().unwrap_or(0.0))
                }
            }
            serde_json::Value::String(s) => rusqlite::types::Value::Text(s.clone()),
            other => rusqlite::types::Value::Text(other.to_string()),
        })
        .collect();
    if column_count == 0 {
        // 非 SELECT：执行并返回影响行数
        match stmt.execute(rusqlite::params_from_iter(bind_values.iter())) {
            Ok(changes) => {
                result.changes = changes as i64;
            }
            Err(e) => {
                result.error = Some(e.to_string());
            }
        }
        result.elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
        return result;
    }
    let col_names: Vec<String> = stmt.column_names().iter().map(|s| s.to_string()).collect();
    result.columns = col_names.clone();
    let mut rows = match stmt.query(rusqlite::params_from_iter(bind_values.iter())) {
        Ok(r) => r,
        Err(e) => {
            result.error = Some(e.to_string());
            result.elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
            return result;
        }
    };
    loop {
        match rows.next() {
            Ok(Some(row)) => {
                let mut map = BTreeMap::new();
                for (i, col) in col_names.iter().enumerate() {
                    let v: rusqlite::types::Value = row.get(i).unwrap_or(rusqlite::types::Value::Null);
                    map.insert(col.clone(), normalize_sql_value(v));
                }
                result.rows.push(map);
            }
            _ => break,
        }
    }
    result.elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
    result
}
