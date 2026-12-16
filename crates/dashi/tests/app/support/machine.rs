//! The machine the app believes it runs on.

use std::{
    fs,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use dashi::environment::Environment;
use gpui_kit::{BackgroundExecutor, WindowAppearance};
use jiff::ZonedDateTime;

use super::{folder::TestFolder, keyring::MemoryKeyring};

/// When a test starts unless it says otherwise. The test clock moves on from here.
const START: &str = "2026-12-16T16:17:00+01:00[Europe/Paris]";
/// Real time given to the app to save its preferences.
const PATIENCE: Duration = Duration::from_secs(10);

/// What the app is given instead of the real machine.
pub struct Machine {
    start: ZonedDateTime,
    preferences: TestFolder,
    /// Whether its desktop is dark, rather than light.
    is_dark: Arc<AtomicBool>,
    pub keyring: Arc<MemoryKeyring>,
}

impl Machine {
    /// A machine where Dashi never ran.
    pub fn new() -> Self {
        Self::starting_at(START)
    }

    /// One where the test starts at `start`, a date with its time zone.
    pub fn starting_at(start: &str) -> Self {
        Self {
            start: start.parse().expect("a valid date"),
            preferences: TestFolder::new(),
            is_dark: Arc::default(),
            keyring: Arc::new(MemoryKeyring::new()),
        }
    }

    /// A machine without a keyring, where Dashi never ran.
    pub fn without_keyring() -> Self {
        let machine = Self::new();
        machine.keyring.remove();
        machine
    }

    /// A machine where Dashi remembers the Connection to `server`, with `api_key`.
    pub fn remembering(server: &str, api_key: &str) -> Self {
        let machine = Self::new();
        let preferences = format!(r#"{{"connections": [{{"server_url": "{server}"}}]}}"#);
        fs::write(machine.preferences_file(), preferences).expect("the folder is writable");
        machine.keyring.insert(server, api_key);
        machine
    }

    /// Turns its desktop dark, or light. The app only hears of it through its window: see
    /// [`Dashi::turn_system_dark`](super::Dashi::turn_system_dark).
    pub fn turn_dark(&self, is_dark: bool) {
        self.is_dark.store(is_dark, Ordering::Relaxed);
    }

    /// The file of the preferences.
    pub fn preferences_file(&self) -> PathBuf {
        self.preferences.path().join("preferences.json")
    }

    /// Replaces the preferences by `preferences`, once they hold `saved`: the app saves them in the
    /// background.
    #[track_caller]
    pub fn replace_preferences(&self, saved: &str, preferences: &str) {
        let file = self.preferences_file();
        let deadline = Instant::now() + PATIENCE;
        while !fs::read_to_string(&file).is_ok_and(|content| content.contains(saved)) {
            assert!(Instant::now() < deadline, "{saved:?} was never saved");
            thread::sleep(Duration::from_millis(2));
        }
        fs::write(file, preferences).expect("the folder is writable");
    }

    /// The content of every file the app wrote.
    pub fn written_files(&self) -> Vec<String> {
        fs::read_dir(self.preferences.path())
            .expect("the folder of the preferences is readable")
            .map(|entry| {
                let file = entry.expect("the folder is readable").path();
                String::from_utf8_lossy(&fs::read(file).expect("the file is readable")).into_owned()
            })
            .collect()
    }

    /// One clock: moving the one of `executor` moves the timers of the app and its time of day
    /// together.
    pub fn environment(&self, executor: BackgroundExecutor) -> Environment {
        let start = self.start.clone();
        let origin = executor.now();
        let is_dark = self.is_dark.clone();
        Environment {
            clock: Arc::new(move || &start + (executor.now() - origin)),
            credentials: self.keyring.clone(),
            preferences_folder: Some(self.preferences.path().to_owned()),
            appearance: Arc::new(move |_| {
                if is_dark.load(Ordering::Relaxed) {
                    WindowAppearance::Dark
                } else {
                    WindowAppearance::Light
                }
            }),
        }
    }
}
