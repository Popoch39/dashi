//! What the app remembers from one launch to the next, in a file. API keys are not part of it: they
//! are only in the system keyring.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use gpui_kit::{App, Global};
use serde::{Deserialize, Deserializer, Serialize, de::DeserializeOwned};
use umami::ServerUrl;

use crate::{
    environment::Environment,
    services::{atomic_file::write_atomically, worker::Worker},
};

const FILE_NAME: &str = "preferences.json";

/// The preferences, as in their file. What the file leaves out has its default, and so has what
/// cannot be read in it: the rest is kept.
#[derive(Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    /// The app keeps one at most so far.
    #[serde(deserialize_with = "readable_or_default")]
    connections: Vec<SavedConnection>,
    #[serde(
        deserialize_with = "readable_or_default",
        skip_serializing_if = "ThemeChoice::is_system"
    )]
    theme: ThemeChoice,
}

/// The theme the user wants.
#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeChoice {
    /// The one of the system, as it changes.
    #[default]
    System,
    Light,
    Dark,
}

impl ThemeChoice {
    fn is_system(&self) -> bool {
        *self == Self::System
    }
}

/// A Connection without its API key, which is in the keyring.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct SavedConnection {
    server_url: String,
}

impl Global for Preferences {}

/// The thread that writes the file, whose path it holds; none when the system names no place for
/// it: the preferences then last until the app closes.
struct PreferencesFile(Option<Worker<PathBuf>>);

impl Global for PreferencesFile {}

impl Preferences {
    /// Reads the preferences. A file that is missing or cannot be read gives the defaults.
    ///
    /// # Errors
    ///
    /// When the thread that writes the file cannot start.
    pub fn install(cx: &mut App) -> io::Result<()> {
        let file = Self::file(cx);
        let preferences = file.as_deref().and_then(read).unwrap_or_default();
        cx.set_global(preferences);
        let worker = file
            .map(|file| Worker::start("preferences", file))
            .transpose()?;
        cx.set_global(PreferencesFile(worker));
        cx.on_app_quit(|cx| {
            // The last change has to be saved before the app is gone, however slow the disk is:
            // gpui would not wait long for a future.
            if let PreferencesFile(Some(worker)) = cx.global() {
                worker.run(|_| ()).blocking_recv().ok();
            }
            async {}
        })
        .detach();
        Ok(())
    }

    /// The Server of the saved Connection.
    pub fn server(cx: &App) -> Option<ServerUrl> {
        let connection = cx.global::<Self>().connections.first()?;
        ServerUrl::parse(&connection.server_url).ok()
    }

    /// Saves the Connection to `server` in place of any other.
    pub fn set_server(server: Option<&ServerUrl>, cx: &mut App) {
        let connection = server.map(|server| SavedConnection {
            server_url: server.to_string(),
        });
        Self::update(cx, move |preferences| {
            preferences.connections = connection.iter().cloned().collect();
        });
    }

    /// The theme the user wants.
    pub fn theme(cx: &App) -> ThemeChoice {
        cx.global::<Self>().theme
    }

    pub fn set_theme(theme: ThemeChoice, cx: &mut App) {
        Self::update(cx, move |preferences| preferences.theme = theme);
    }

    /// Changes the preferences, and their file with them.
    fn update(cx: &mut App, change: impl Fn(&mut Self) + Send + 'static) {
        change(cx.global_mut::<Self>());
        let preferences = cx.global::<Self>().clone();
        if let PreferencesFile(Some(worker)) = cx.global() {
            worker.run(move |file| {
                if let Err(error) = preferences.save(file, change) {
                    eprintln!("Dashi cannot save its preferences: {error}");
                }
            });
        }
    }

    /// Makes `change` in `file` and leaves the rest as it is there: another Dashi may have saved
    /// something else meanwhile. A file that cannot be read is replaced by these preferences.
    fn save(self, file: &Path, change: impl Fn(&mut Self)) -> io::Result<()> {
        let saved = read(file);
        let mut preferences = saved.clone().unwrap_or(self);
        change(&mut preferences);
        if saved.as_ref() == Some(&preferences) {
            return Ok(());
        }
        write_atomically(file, &serde_json::to_vec_pretty(&preferences)?)
    }

    /// None when the system names no place for it.
    fn file(cx: &App) -> Option<PathBuf> {
        let folder = cx.global::<Environment>().preferences_folder.as_ref()?;
        Some(folder.join(FILE_NAME))
    }
}

/// Reads one preference, whatever the file holds in its place.
fn readable_or_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned + Default,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or_else(|error| {
        eprintln!("Dashi drops a preference it cannot read: {error}");
        T::default()
    }))
}

/// The preferences saved in `file`; none when it is missing or cannot be read.
fn read(file: &Path) -> Option<Preferences> {
    let content = match fs::read(file) {
        Ok(content) => content,
        // Nothing was saved yet.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        Err(error) => {
            eprintln!("Dashi cannot read its preferences: {error}");
            return None;
        }
    };
    serde_json::from_slice(&content)
        .inspect_err(|error| eprintln!("Dashi cannot read its preferences: {error}"))
        .ok()
}
