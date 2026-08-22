use crate::{config::ConfigStore, db::Database};
use std::{collections::HashSet, path::PathBuf, sync::Mutex};

pub struct AppState {
    pub db: Database,
    pub config: ConfigStore,
    pub _data_dir: PathBuf,
    pub generating_scripts: Mutex<HashSet<i64>>,
}
impl AppState {
    pub fn initialize(data_dir: PathBuf) -> Result<Self, String> {
        std::fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
        let db = Database::open(&data_dir.join("data").join("shortforge.db"))?;
        let config = ConfigStore::load(data_dir.join("settings.json"))?;
        Ok(Self {
            db,
            config,
            _data_dir: data_dir,
            generating_scripts: Mutex::new(HashSet::new()),
        })
    }
}
