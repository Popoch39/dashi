//! What the app takes from the machine it runs on, and what the tests replace.

use std::{env, path::PathBuf, sync::Arc};

use gpui_kit::{App, Global, Window, WindowAppearance};
use jiff::ZonedDateTime;

use crate::services::credential_store::{CredentialStore, SystemKeyring};

/// The folder of Dashi in the configuration folder of the user.
const APPLICATION_FOLDER: &str = "dashi";

/// The machine the app runs on. [`Environment::system`] gives the real one.
///
/// Timers and durations do not come from here but from gpui's executor, whose time the tests
/// move too.
#[derive(Clone)]
pub struct Environment {
    /// The current date and time, in the time zone of the user.
    pub clock: Arc<dyn Fn() -> ZonedDateTime + Send + Sync>,
    /// Where API keys are kept.
    pub credentials: Arc<dyn CredentialStore>,
    /// Where the preferences are kept; none when the system names no place for them.
    pub preferences_folder: Option<PathBuf>,
    /// Whether the system is light or dark, as it tells a window.
    pub appearance: Arc<dyn Fn(&Window) -> WindowAppearance + Send + Sync>,
}

impl Global for Environment {}

impl Environment {
    /// The current date and time, in the time zone of the user.
    pub fn now(cx: &App) -> ZonedDateTime {
        (cx.global::<Self>().clock)()
    }

    /// Whether the system is light or dark, as it tells `window`.
    pub fn appearance(window: &Window, cx: &App) -> WindowAppearance {
        (cx.global::<Self>().appearance)(window)
    }

    /// The real clock, keyring, preferences folder and appearance.
    pub fn system() -> Self {
        Self {
            clock: Arc::new(ZonedDateTime::now),
            credentials: Arc::new(SystemKeyring),
            preferences_folder: configuration_folder()
                .map(|folder| folder.join(APPLICATION_FOLDER)),
            appearance: Arc::new(Window::appearance),
        }
    }
}

/// The configuration folder of the user: `XDG_CONFIG_HOME` when it is set, else the one of the
/// system.
fn configuration_folder() -> Option<PathBuf> {
    let folder = |variable: &str| {
        env::var_os(variable)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    };
    folder("XDG_CONFIG_HOME").or_else(|| {
        if cfg!(target_os = "windows") {
            folder("APPDATA")
        } else if cfg!(target_os = "macos") {
            folder("HOME").map(|home| home.join("Library").join("Application Support"))
        } else {
            folder("HOME").map(|home| home.join(".config"))
        }
    })
}
