use std::sync::Mutex;

use crate::{database::Database, errors::AppResult};

pub struct AppState {
    pub db: Mutex<Database>,
}

impl AppState {
    pub fn new() -> AppResult<Self> {
        Ok(Self {
            db: Mutex::new(Database::open(&Database::path()?)?),
        })
    }
}
