use crate::error::{AppError, AppResult};
use crate::models::{
    AppSettings, Device, ScanDiff, ScanHistoryRecord, DeviceChange, FieldChange,
    ScanTemplate,
};
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn open() -> AppResult<Self> {
        let base = super::mac_vendor::directories_base()?;
        std::fs::create_dir_all(&base)?;
        let path: PathBuf = base.join("netscope.db");
        let conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
        let db = Self { conn: Mutex::new(conn) };
        db.migrate()?;
        Ok(db)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> AppResult<Self> {
        let conn = Connection::open_in_memory()?;
        let db = Self { conn: Mutex::new(conn) };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&self) -> AppResult<()> {
        let conn = self.conn.lock().map_err(|_| AppError::Database(rusqlite::Error::InvalidQuery))?;
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS scan_history (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                target TEXT NOT NULL,
                started_at TEXT NOT NULL,
                finished_at TEXT,
                duration_ms INTEGER NOT NULL,
                total_hosts INTEGER NOT NULL,
                online_hosts INTEGER NOT NULL,
                open_ports INTEGER NOT NULL,
                config_json TEXT NOT NULL,
                devices_json TEXT NOT NULL,
                created_at TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_scan_history_created ON scan_history(created_at DESC);
            CREATE TABLE IF NOT EXISTS favorites (
                ip TEXT PRIMARY KEY,
                mac TEXT,
                hostname TEXT,
                note TEXT,
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS device_notes (
                ip TEXT PRIMARY KEY,
                note TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS templates (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                description TEXT NOT NULL,
                config_json TEXT NOT NULL,
                created_at TEXT NOT NULL
            );
            "#,
        )?;
        Ok(())
    }

    // ---------- 设置 ----------

    pub fn get_settings(&self) -> AppResult<AppSettings> {
        let guard = self.conn.lock().map_err(|_| AppError::Scan("数据库锁不可用".to_string()))?;
        let value: Option<String> = guard
            .query_row("SELECT value FROM settings WHERE key = 'app'", [], |r| r.get(0))
            .optional()?;
        match value {
            Some(json) => Ok(serde_json::from_str(&json)?),
            None => {
                let def = AppSettings::default();
                let json = serde_json::to_string(&def)?;
                guard.execute(
                    "INSERT INTO settings (key, value) VALUES ('app', ?1)",
                    params![json],
                )?;
                Ok(def)
            }
        }
    }

    pub fn save_settings(&self, settings: &AppSettings) -> AppResult<()> {
        let guard = self.conn.lock().map_err(|_| AppError::Scan("数据库锁不可用".to_string()))?;
        let json = serde_json::to_string(settings)?;
        guard.execute(
            "INSERT INTO settings (key, value) VALUES ('app', ?1) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![json],
        )?;
        Ok(())
    }

    // ---------- 历史 ----------

    pub fn save_scan(
        &self,
        record: &ScanHistoryRecord,
        devices: &[Device],
    ) -> AppResult<()> {
        let guard = self.conn.lock().map_err(|_| AppError::Scan("数据库锁不可用".to_string()))?;
        let devices_json = if devices.is_empty() {
            record.devices_json.clone()
        } else {
            serde_json::to_string(devices)?
        };
        guard.execute(
            r#"INSERT INTO scan_history
               (id, name, target, started_at, finished_at, duration_ms, total_hosts,
                online_hosts, open_ports, config_json, devices_json, created_at)
               VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
               ON CONFLICT(id) DO UPDATE SET
                name=excluded.name, finished_at=excluded.finished_at,
                duration_ms=excluded.duration_ms, total_hosts=excluded.total_hosts,
                online_hosts=excluded.online_hosts, open_ports=excluded.open_ports,
                devices_json=excluded.devices_json"#,
            params![
                record.id, record.name, record.target, record.started_at, record.finished_at,
                record.duration_ms as i64, record.total_hosts as i64,
                record.online_hosts as i64, record.open_ports as i64,
                record.config_json, devices_json, record.created_at,
            ],
        )?;
        Ok(())
    }

    pub fn list_history(&self, limit: usize) -> AppResult<Vec<ScanHistoryRecord>> {
        let guard = self.conn.lock().map_err(|_| AppError::Scan("数据库锁不可用".to_string()))?;
        let mut stmt = guard.prepare(
            "SELECT id, name, target, started_at, finished_at, duration_ms, total_hosts,
                    online_hosts, open_ports, config_json, devices_json, created_at
             FROM scan_history ORDER BY created_at DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |r| {
            Ok(ScanHistoryRecord {
                id: r.get(0)?,
                name: r.get(1)?,
                target: r.get(2)?,
                started_at: r.get(3)?,
                finished_at: r.get(4)?,
                duration_ms: r.get::<_, i64>(5)? as u64,
                total_hosts: r.get::<_, i64>(6)? as usize,
                online_hosts: r.get::<_, i64>(7)? as usize,
                open_ports: r.get::<_, i64>(8)? as usize,
                config_json: r.get(9)?,
                devices_json: r.get(10)?,
                created_at: r.get(11)?,
            })
        })?;
        let mut result = Vec::new();
        for row in rows {
            result.push(row?);
        }
        Ok(result)
    }

    pub fn get_history(&self, id: &str) -> AppResult<Option<ScanHistoryRecord>> {
        let guard = self.conn.lock().map_err(|_| AppError::Scan("数据库锁不可用".to_string()))?;
        guard
            .query_row(
                "SELECT id, name, target, started_at, finished_at, duration_ms, total_hosts,
                        online_hosts, open_ports, config_json, devices_json, created_at
                 FROM scan_history WHERE id = ?1",
                params![id],
                |r| {
                    Ok(ScanHistoryRecord {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        target: r.get(2)?,
                        started_at: r.get(3)?,
                        finished_at: r.get(4)?,
                        duration_ms: r.get::<_, i64>(5)? as u64,
                        total_hosts: r.get::<_, i64>(6)? as usize,
                        online_hosts: r.get::<_, i64>(7)? as usize,
                        open_ports: r.get::<_, i64>(8)? as usize,
                        config_json: r.get(9)?,
                        devices_json: r.get(10)?,
                        created_at: r.get(11)?,
                    })
                },
            )
            .optional()
            .map_err(Into::into)
    }

    pub fn delete_history(&self, id: &str) -> AppResult<()> {
        let guard = self.conn.lock().map_err(|_| AppError::Scan("数据库锁不可用".to_string()))?;
        guard.execute("DELETE FROM scan_history WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn history_devices(&self, id: &str) -> AppResult<Vec<Device>> {
        let record = self.get_history(id)?.ok_or_else(|| AppError::TaskNotFound(id.to_string()))?;
        Ok(serde_json::from_str(&record.devices_json)?)
    }

    pub fn compare_history(&self, a: &str, b: &str) -> AppResult<ScanDiff> {
        let da = self.history_devices(a)?;
        let db = self.history_devices(b)?;
        let map_a: HashMap<String, Device> = da.into_iter().map(|d| (d.ip.clone(), d)).collect();
        let map_b: HashMap<String, Device> = db.into_iter().map(|d| (d.ip.clone(), d)).collect();

        let mut added = Vec::new();
        let mut removed = Vec::new();
        let mut changed = Vec::new();

        for (ip, dev_b) in &map_b {
            match map_a.get(ip) {
                None => added.push(ip.clone()),
                Some(dev_a) => {
                    let mut changes = HashMap::new();
                    compare_field(&mut changes, "hostname", dev_a.hostname.as_deref(), dev_b.hostname.as_deref());
                    compare_field(&mut changes, "mac", dev_a.mac.as_deref(), dev_b.mac.as_deref());
                    compare_field(&mut changes, "status", Some(&format!("{:?}", dev_a.status)), Some(&format!("{:?}", dev_b.status)));
                    let ports_a = dev_a.ports.iter().map(|p| p.port.to_string()).collect::<Vec<_>>().join(",");
                    let ports_b = dev_b.ports.iter().map(|p| p.port.to_string()).collect::<Vec<_>>().join(",");
                    compare_field(&mut changes, "ports", Some(&ports_a), Some(&ports_b));
                    if !changes.is_empty() {
                        changed.push(DeviceChange { ip: ip.clone(), changes });
                    }
                }
            }
        }
        for ip in map_a.keys() {
            if !map_b.contains_key(ip) {
                removed.push(ip.clone());
            }
        }
        added.sort();
        removed.sort();
        changed.sort_by(|a, b| a.ip.cmp(&b.ip));
        Ok(ScanDiff { added, removed, changed })
    }

    // ---------- 收藏与备注 ----------

    pub fn set_favorite(&self, ip: &str, mac: Option<&str>, hostname: Option<&str>, favorite: bool) -> AppResult<()> {
        let guard = self.conn.lock().map_err(|_| AppError::Scan("数据库锁不可用".to_string()))?;
        if favorite {
            guard.execute(
                "INSERT INTO favorites (ip, mac, hostname, created_at) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(ip) DO UPDATE SET mac=excluded.mac, hostname=excluded.hostname",
                params![ip, mac, hostname, chrono::Utc::now().to_rfc3339()],
            )?;
        } else {
            guard.execute("DELETE FROM favorites WHERE ip = ?1", params![ip])?;
        }
        Ok(())
    }

    pub fn list_favorites(&self) -> AppResult<Vec<String>> {
        let guard = self.conn.lock().map_err(|_| AppError::Scan("数据库锁不可用".to_string()))?;
        let mut stmt = guard.prepare("SELECT ip FROM favorites ORDER BY created_at DESC")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut result = Vec::new();
        for row in rows { result.push(row?); }
        Ok(result)
    }

    pub fn set_note(&self, ip: &str, note: &str) -> AppResult<()> {
        let guard = self.conn.lock().map_err(|_| AppError::Scan("数据库锁不可用".to_string()))?;
        guard.execute(
            "INSERT INTO device_notes (ip, note, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(ip) DO UPDATE SET note=excluded.note, updated_at=excluded.updated_at",
            params![ip, note, chrono::Utc::now().to_rfc3339()],
        )?;
        Ok(())
    }

    pub fn get_note(&self, ip: &str) -> AppResult<Option<String>> {
        let guard = self.conn.lock().map_err(|_| AppError::Scan("数据库锁不可用".to_string()))?;
        guard.query_row("SELECT note FROM device_notes WHERE ip = ?1", params![ip], |r| r.get(0))
            .optional()
            .map_err(Into::into)
    }

    // ---------- 模板 ----------

    pub fn save_template(&self, template: &ScanTemplate) -> AppResult<()> {
        let guard = self.conn.lock().map_err(|_| AppError::Scan("数据库锁不可用".to_string()))?;
        let json = serde_json::to_string(&template.config)?;
        guard.execute(
            "INSERT INTO templates (id, name, description, config_json, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET name=excluded.name, description=excluded.description, config_json=excluded.config_json",
            params![template.id, template.name, template.description, json, template.created_at],
        )?;
        Ok(())
    }

    pub fn list_templates(&self) -> AppResult<Vec<ScanTemplate>> {
        let guard = self.conn.lock().map_err(|_| AppError::Scan("数据库锁不可用".to_string()))?;
        let mut stmt = guard.prepare("SELECT id, name, description, config_json, created_at FROM templates ORDER BY created_at DESC")?;
        let rows = stmt.query_map([], |r| {
            Ok(ScanTemplate {
                id: r.get(0)?,
                name: r.get(1)?,
                description: r.get(2)?,
                config: serde_json::from_str(&r.get::<_, String>(3)?).unwrap_or_default(),
                created_at: r.get(4)?,
            })
        })?;
        let mut result = Vec::new();
        for row in rows { result.push(row?); }
        Ok(result)
    }

    pub fn delete_template(&self, id: &str) -> AppResult<()> {
        let guard = self.conn.lock().map_err(|_| AppError::Scan("数据库锁不可用".to_string()))?;
        guard.execute("DELETE FROM templates WHERE id = ?1", params![id])?;
        Ok(())
    }
}

fn compare_field(
    changes: &mut HashMap<String, FieldChange>,
    name: &str,
    old: Option<&str>,
    new: Option<&str>,
) {
    if old != new {
        changes.insert(
            name.to_string(),
            FieldChange {
                old: old.map(|s| s.to_string()),
                new: new.map(|s| s.to_string()),
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(id: &str) -> ScanHistoryRecord {
        ScanHistoryRecord {
            id: id.to_string(),
            name: format!("scan-{id}"),
            target: "192.168.1.1".to_string(),
            started_at: "2026-01-01T00:00:00Z".to_string(),
            finished_at: Some("2026-01-01T00:00:01Z".to_string()),
            duration_ms: 1000,
            total_hosts: 2,
            online_hosts: 1,
            open_ports: 1,
            config_json: "{}".to_string(),
            devices_json: "[]".to_string(),
            created_at: "2026-01-01T00:00:01Z".to_string(),
        }
    }

    #[test]
    fn settings_roundtrip() {
        let db = Database::open_in_memory().unwrap();
        let mut settings = db.get_settings().unwrap();
        settings.default_concurrency = 99;
        db.save_settings(&settings).unwrap();
        assert_eq!(db.get_settings().unwrap().default_concurrency, 99);
    }

    #[test]
    fn history_crud() {
        let db = Database::open_in_memory().unwrap();
        db.save_scan(&record("a"), &[]).unwrap();
        db.save_scan(&record("b"), &[]).unwrap();
        assert_eq!(db.list_history(10).unwrap().len(), 2);
        assert!(db.get_history("a").unwrap().is_some());
        db.delete_history("a").unwrap();
        assert_eq!(db.list_history(10).unwrap().len(), 1);
    }

    #[test]
    fn compare_detects_diff() {
        let db = Database::open_in_memory().unwrap();
        let d1 = Device::new("192.168.1.1".parse().unwrap());
        let mut d2 = d1.clone();
        d2.hostname = Some("router".to_string());
        let mut r1 = record("a");
        r1.devices_json = serde_json::to_string(&vec![d1]).unwrap();
        let mut r2 = record("b");
        r2.devices_json = serde_json::to_string(&vec![d2]).unwrap();
        db.save_scan(&r1, &[]).unwrap();
        db.save_scan(&r2, &[]).unwrap();
        let diff = db.compare_history("a", "b").unwrap();
        assert_eq!(diff.changed.len(), 1);
        assert!(diff.changed[0].changes.contains_key("hostname"));
    }

    #[test]
    fn notes_and_favorites() {
        let db = Database::open_in_memory().unwrap();
        db.set_note("10.0.0.1", "核心交换机").unwrap();
        assert_eq!(db.get_note("10.0.0.1").unwrap().as_deref(), Some("核心交换机"));
        db.set_favorite("10.0.0.1", None, None, true).unwrap();
        assert!(db.list_favorites().unwrap().contains(&"10.0.0.1".to_string()));
        db.set_favorite("10.0.0.1", None, None, false).unwrap();
        assert!(db.list_favorites().unwrap().is_empty());
    }
}
