//! Persistence port for the local RadarStore.

use crate::domain::{RadarError, Store};
use std::path::Path;

pub trait RadarStore: Send + Sync {
    fn load(&self) -> Result<Store, RadarError>;
    fn save(&self, store: &Store) -> Result<(), RadarError>;
}

pub struct JsonStore {
    pub path: std::path::PathBuf,
}
impl JsonStore {
    pub fn new(path: impl Into<std::path::PathBuf>) -> Self {
        Self { path: path.into() }
    }
}
impl RadarStore for JsonStore {
    fn load(&self) -> Result<Store, RadarError> {
        crate::domain::load(&self.path)
    }
    fn save(&self, store: &Store) -> Result<(), RadarError> {
        crate::domain::save(&self.path, store)
    }
}

pub fn validate_path(path: &Path) -> Result<(), RadarError> {
    if path.as_os_str().is_empty() {
        return Err(RadarError::Data("empty store path".into()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn json_store_roundtrips_and_rejects_empty_path() {
        let path = std::env::temp_dir().join(format!("beacon-store-{}.json", std::process::id()));
        let adapter = JsonStore::new(&path);
        let store = Store::default();
        adapter.save(&store).unwrap();
        assert_eq!(adapter.load().unwrap(), store);
        assert!(validate_path(Path::new("")).is_err());
        let _ = std::fs::remove_file(path);
    }
}
