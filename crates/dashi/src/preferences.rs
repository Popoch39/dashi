//! What the app remembers from one launch to the next, in a file. API keys are not part of it: they
//! are only in the system keyring.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use gpui_kit::{App, Global};
use serde::{Deserialize, Deserializer, Serialize, de::DeserializeOwned};
use umami::ServerUrl;

use crate::{environment::Environment, services::atomic_file::write_atomically};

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

impl Preferences {
    /// Reads the preferences. A file that is missing or cannot be read gives the defaults.
    pub fn install(cx: &mut App) {
        let preferences = Self::file(cx).map(read).unwrap_or_default();
        cx.set_global(preferences);
    }

    /// The Server of the saved Connection.
    pub fn server(cx: &App) -> Option<ServerUrl> {
        let connection = cx.global::<Self>().connections.first()?;
        ServerUrl::parse(&connection.server_url).ok()
    }

    /// Saves the Connection to `server` in place of any other.
    pub fn set_server(server: Option<&ServerUrl>, cx: &mut App) {
        Self::update(cx, |preferences| {
            preferences.connections = server
                .map(|server| SavedConnection {
                    server_url: server.to_string(),
                })
                .into_iter()
                .collect();
        });
    }

    /// The theme the user wants.
    pub fn theme(cx: &App) -> ThemeChoice {
        cx.global::<Self>().theme
    }

    pub fn set_theme(theme: ThemeChoice, cx: &mut App) {
        Self::update(cx, |preferences| preferences.theme = theme);
    }

    /// Changes the preferences, and their file with them.
    fn update(cx: &mut App, change: impl FnOnce(&mut Self)) {
        let mut preferences = cx.global::<Self>().clone();
        change(&mut preferences);
        if preferences == *cx.global::<Self>() {
            return;
        }
        // Without a file, they last until the app closes.
        if let Some(file) = Self::file(cx)
            && let Err(error) = preferences.write(&file)
        {
            eprintln!("Dashi cannot save its preferences: {error}");
        }
        cx.set_global(preferences);
    }

    fn write(&self, file: &Path) -> io::Result<()> {
        write_atomically(file, &serde_json::to_vec_pretty(self)?)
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

fn read(file: PathBuf) -> Preferences {
    let content = match fs::read(file) {
        Ok(content) => content,
        // The first launch.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Preferences::default(),
        Err(error) => {
            eprintln!("Dashi cannot read its preferences: {error}");
            return Preferences::default();
        }
    };
    serde_json::from_slice(&content).unwrap_or_else(|error| {
        eprintln!("Dashi starts with new preferences, as it cannot read the saved ones: {error}");
        Preferences::default()
    })
}
