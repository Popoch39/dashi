//! The machine the app believes it runs on.

use std::sync::Arc;

use dashi::environment::Environment;
use gpui_kit::BackgroundExecutor;
use jiff::ZonedDateTime;

use super::{folder::TestFolder, keyring::MemoryKeyring};

/// When a test starts unless it says otherwise. The test clock moves on from here.
const START: &str = "2026-12-16T16:17:00+01:00[Europe/Paris]";

/// What the app is given instead of the real machine.
pub struct Machine {
    preferences: TestFolder,
    keyring: Arc<MemoryKeyring>,
    start: ZonedDateTime,
}

impl Machine {
    /// A machine where Dashi never ran.
    pub fn new() -> Self {
        Self::starting_at(START)
    }

    /// The same, with its clock at `start`, such as `2026-12-16T16:17:00+01:00[Europe/Paris]`.
    pub fn starting_at(start: &str) -> Self {
        Self {
            start: start.parse().expect("a valid date"),
            preferences: TestFolder::new(),
            keyring: Arc::default(),
        }
    }

    /// One clock: moving the one of `executor` moves the timers of the app and its time of day
    /// together.
    pub fn environment(&self, executor: BackgroundExecutor) -> Environment {
        let start = self.start.clone();
        let origin = executor.now();
        Environment {
            clock: Arc::new(move || &start + (executor.now() - origin)),
            credentials: self.keyring.clone(),
            preferences_folder: Some(self.preferences.path().to_owned()),
        }
    }
}
