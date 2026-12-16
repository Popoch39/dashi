//! A keyring in memory.

use std::{
    collections::HashMap,
    sync::{Mutex, MutexGuard},
};

use dashi::services::credential_store::CredentialStore;

/// Stands for the system keyring, which no test may touch.
#[derive(Default)]
pub struct MemoryKeyring {
    api_keys: Mutex<HashMap<String, String>>,
}

impl MemoryKeyring {
    fn api_keys(&self) -> MutexGuard<'_, HashMap<String, String>> {
        self.api_keys.lock().expect("no test panics holding it")
    }
}

impl CredentialStore for MemoryKeyring {
    fn load(&self, server: &str) -> keyring::Result<Option<String>> {
        Ok(self.api_keys().get(server).cloned())
    }

    fn save(&self, server: &str, api_key: &str) -> keyring::Result<()> {
        self.api_keys()
            .insert(server.to_owned(), api_key.to_owned());
        Ok(())
    }

    fn delete(&self, server: &str) -> keyring::Result<()> {
        self.api_keys().remove(server);
        Ok(())
    }
}
