use crate::{
    database::Database,
    errors::AppResult,
    models::Game,
};

pub struct GameRepository<'a> {
    db: &'a Database,
}

impl<'a> GameRepository<'a> {
    pub fn new(db: &'a Database) -> Self {
        Self { db }
    }

    pub fn seed_catalog(&self) -> AppResult<()> {
        let catalog = [
            ("hk4e_cn", "原神", "Genshin", "5.5.0"),
            ("hkrpg_cn", "崩坏：星穹铁道", "Star Rail", "3.2.0"),
            ("nap_cn", "绝区零", "ZZZ", "1.7.0"),
            ("bh3_cn", "崩坏3", "Honkai 3", "7.0.0"),
        ];
        for (id, display_name, short_name, version) in catalog {
            self.db.conn().execute(
                "INSERT INTO games(id, display_name, short_name, version) VALUES (?1, ?2, ?3, ?4) \
                 ON CONFLICT(id) DO UPDATE SET display_name=excluded.display_name, \
                 short_name=excluded.short_name, \
                 version=CASE WHEN games.version IS NULL OR games.version='' THEN excluded.version ELSE games.version END",
                rusqlite::params![id, display_name, short_name, version],
            )?;
        }
        Ok(())
    }

    pub fn list(&self) -> AppResult<Vec<Game>> {
        let mut stmt = self.db.conn().prepare(
            "SELECT id, display_name, short_name, install_path, version FROM games ORDER BY rowid",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Game {
                id: row.get(0)?,
                display_name: row.get(1)?,
                short_name: row.get(2)?,
                installed: row.get::<_, Option<String>>(3)?.is_some(),
                install_path: row.get(3)?,
                version: row.get(4)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }
}
