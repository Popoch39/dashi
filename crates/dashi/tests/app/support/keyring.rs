//! A keyring in memory.

use std::{
    collections::HashMap,
    sync::{Mutex, MutexGuard},
    thread::{self, ThreadId},
    time::Duration,
};

use dashi::services::credential_store::CredentialStore;

/// Stands for the system keyring, which no test may touch.
pub struct MemoryKeyring {
    api_keys: Mutex<HashMap<String, String>>,
    state: Mutex<State>,
    /// The thread of the test, which is also the one that draws the app.
    ui_thread: ThreadId,
}

/// How the keyring fares.
#[derive(Default, Clone, Copy)]
struct State {
    is_missing: bool,
    is_read_only: bool,
    /// Whether it refuses to erase, and only that.
    keeps_all: bool,
    /// How long it takes to save, as while the user unlocks it.
    delay: Duration,
}

impl MemoryKeyring {
    pub fn new() -> Self {
        Self {
            api_keys: Mutex::default(),
            state: Mutex::default(),
            ui_thread: thread::current().id(),
        }
    }

    /// Makes every operation fail, as on a system without a keyring.
    pub fn remove(&self) {
        self.state().is_missing = true;
    }

    /// Makes it refuse any change.
    pub fn protect(&self) {
        self.state().is_read_only = true;
    }

    /// Makes it refuse to erase a key, and only that.
    pub fn refuse_erasing(&self) {
        self.state().keeps_all = true;
    }

    /// Makes it erase keys again.
    pub fn accept_erasing(&self) {
        self.state().keeps_all = false;
    }

    /// Makes it take `delay` to save.
    pub fn slow_down(&self, delay: Duration) {
        self.state().delay = delay;
    }

    /// Holds `api_key` for `server`, as after an earlier launch.
    pub fn insert(&self, server: &str, api_key: &str) {
        self.api_keys()
            .insert(server.to_owned(), api_key.to_owned());
    }

    /// Loses every key, as when the user removes them.
    pub fn clear(&self) {
        self.api_keys().clear();
    }

    /// The API keys it holds, each with the Server it is for.
    pub fn entries(&self) -> Vec<(String, String)> {
        self.api_keys().clone().into_iter().collect()
    }

    fn api_keys(&self) -> MutexGuard<'_, HashMap<String, String>> {
        self.api_keys.lock().expect("no test panics holding it")
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().expect("no test panics holding it")
    }

    fn access(&self) -> keyring::Result<State> {
        assert_ne!(
            thread::current().id(),
            self.ui_thread,
            "the keyring can block: it must not be used on the UI thread"
        );
        let state = *self.state();
        if state.is_missing {
            Err(keyring::Error::NoDefaultStore)
        } else {
            Ok(state)
        }
    }

    fn change(&self) -> keyring::Result<State> {
        let state = self.access()?;
        if state.is_read_only {
            Err(keyring::Error::NotSupportedByStore("read only".to_owned()))
        } else {
            Ok(state)
        }
    }
}

impl CredentialStore for MemoryKeyring {
    fn load(&self, server: &str) -> keyring::Result<Option<String>> {
        self.access()?;
        Ok(self.api_keys().get(server).cloned())
    }

    fn save(&self, server: &str, api_key: &str) -> keyring::Result<()> {
        thread::sleep(self.change()?.delay);
        self.insert(server, api_key);
        Ok(())
    }

    fn delete(&self, server: &str) -> keyring::Result<()> {
        if self.change()?.keeps_all {
            return Err(keyring::Error::NotSupportedByStore("no erasing".to_owned()));
        }
        self.api_keys().remove(server);
        Ok(())
    }
}
