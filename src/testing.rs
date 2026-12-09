//! Lightweight in-memory [`StorageBackend`] for unit tests and `nsh_testing::Headless` suites.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use nsh_core::storage::{StorageBackend, StorageChange};

/// Thread-safe in-memory [`StorageBackend`] pre-seeded or inspected during tests.
#[derive(Debug, Default)]
pub struct MemoryStorage {
    entries: Mutex<BTreeMap<String, String>>,
}

impl MemoryStorage {
    /// Creates an empty [`MemoryStorage`] wrapped in [`Arc`].
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    /// Creates a [`MemoryStorage`] pre-populated with `pairs`, wrapped in [`Arc`].
    pub fn seeded<K, V>(pairs: impl IntoIterator<Item = (K, V)>) -> Arc<Self>
    where
        K: Into<String>,
        V: Into<String>,
    {
        let map = pairs
            .into_iter()
            .map(|(k, v)| (k.into(), v.into()))
            .collect();
        Arc::new(Self {
            entries: Mutex::new(map),
        })
    }

    /// Reads a single key from the in-memory store.
    pub fn get(&self, key: &str) -> Option<String> {
        self.entries
            .lock()
            .ok()
            .and_then(|map| map.get(key).cloned())
    }

    /// Returns a snapshot of all entries currently stored.
    pub fn entries(&self) -> BTreeMap<String, String> {
        self.entries
            .lock()
            .map(|map| map.clone())
            .unwrap_or_default()
    }
}

impl StorageBackend for MemoryStorage {
    fn load(&self) -> Result<BTreeMap<String, String>, String> {
        self.entries
            .lock()
            .map(|map| map.clone())
            .map_err(|_| "MemoryStorage mutex poisoned".to_owned())
    }

    fn write(&self, change: StorageChange) -> Result<(), String> {
        let mut entries = self
            .entries
            .lock()
            .map_err(|_| "MemoryStorage mutex poisoned".to_owned())?;
        match change {
            StorageChange::Set(k, v) => {
                entries.insert(k, v);
            }
            StorageChange::Remove(k) => {
                entries.remove(&k);
            }
            StorageChange::Clear => entries.clear(),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_storage_seeds_reads_writes_and_clears() {
        let storage = MemoryStorage::seeded([("theme", "dark"), ("locale", "en-US")]);
        assert_eq!(storage.get("theme").as_deref(), Some("dark"));
        assert_eq!(storage.load().unwrap().len(), 2);

        storage
            .write(StorageChange::Set("accent".into(), "matcha".into()))
            .unwrap();
        assert_eq!(storage.get("accent").as_deref(), Some("matcha"));

        storage
            .write(StorageChange::Remove("locale".into()))
            .unwrap();
        assert_eq!(storage.get("locale"), None);

        storage.write(StorageChange::Clear).unwrap();
        assert!(storage.entries().is_empty());
    }
}
