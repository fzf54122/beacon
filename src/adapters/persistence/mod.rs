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

    /// Return the deterministic sidecar path used for a recoverable backup.
    pub fn backup_path(&self) -> std::path::PathBuf {
        backup_path(&self.path)
    }

    /// Validate and import a JSON snapshot without changing this store.
    pub fn import_json(&self, data: &[u8]) -> Result<Store, RadarError> {
        import_store_json(data)
    }

    /// Write a validated snapshot to the sidecar backup path.
    pub fn export_backup(&self, store: &Store) -> Result<std::path::PathBuf, RadarError> {
        validate_store(store)?;
        let path = self.backup_path();
        crate::domain::save(&path, store)?;
        Ok(path)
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

pub fn backup_path(path: &Path) -> std::path::PathBuf {
    let mut backup = path.as_os_str().to_os_string();
    backup.push(".bak");
    backup.into()
}

pub fn validate_store(store: &Store) -> Result<(), RadarError> {
    if store.version != 1 {
        return Err(RadarError::Data(format!(
            "unsupported store version {}",
            store.version
        )));
    }
    Ok(())
}

pub fn import_store_json(data: &[u8]) -> Result<Store, RadarError> {
    let store: Store = serde_json::from_slice(data)
        .map_err(|error| RadarError::Data(format!("invalid store JSON: {error}")))?;
    validate_store(&store)?;
    Ok(store)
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
        assert_eq!(adapter.backup_path(), backup_path(&path));
        let json = serde_json::to_vec(&store).unwrap();
        assert_eq!(adapter.import_json(&json).unwrap(), store);
        let mut unsupported = store.clone();
        unsupported.version = 2;
        let unsupported_json = serde_json::to_vec(&unsupported).unwrap();
        assert!(adapter.import_json(&unsupported_json).is_err());
        let _ = std::fs::remove_file(path);
    }
}
