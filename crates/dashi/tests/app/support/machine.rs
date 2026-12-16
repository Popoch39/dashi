//! The machine the app believes it runs on.

use std::sync::Arc;

use dashi::environment::Environment;
use gpui_kit::BackgroundExecutor;
use jiff::ZonedDateTime;

use super::{folder::TestFolder, keyring::MemoryKeyring};

/// When every test starts. The test clock moves on from here.
const START: &str = "2026-12-16T16:17:00+01:00[Europe/Paris]";

/// What the app is given instead of the real machine.
pub struct Machine {
    preferences: TestFolder,
    keyring: Arc<MemoryKeyring>,
}

impl Machine {
    /// A machine where Dashi never ran.
    pub fn new() -> Self {
        Self {
            preferences: TestFolder::new(),
            keyring: Arc::default(),
        }
    }

    /// One clock: moving the one of `executor` moves the timers of the app and its time of day
    /// together.
    pub fn environment(&self, executor: BackgroundExecutor) -> Environment {
        let start: ZonedDateTime = START.parse().expect("a valid date");
        let origin = executor.now();
        Environment {
            clock: Arc::new(move || &start + (executor.now() - origin)),
            credentials: self.keyring.clone(),
            preferences_folder: Some(self.preferences.path().to_owned()),
        }
    }
}
