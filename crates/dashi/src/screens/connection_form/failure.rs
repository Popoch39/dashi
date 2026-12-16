//! Why connecting failed, in words that tell the user what to fix.

use gpui_kit::SharedString;
use umami::Error;

use super::Field;

/// A message about what was sent or kept, and the field to correct.
pub struct Failure {
    pub message: SharedString,
    /// None when no field is at fault.
    pub field: Option<Field>,
}

impl Failure {
    fn new(message: impl Into<SharedString>, field: impl Into<Option<Field>>) -> Self {
        Self {
            message: message.into(),
            field: field.into(),
        }
    }

    /// The key that worked until now no longer does.
    pub fn key_refused() -> Self {
        Self::new(
            "The server no longer accepts your API key. Paste a new one to reconnect.",
            Field::ApiKey,
        )
    }

    /// The user disconnected, but the key may still be on this computer.
    pub fn key_not_erased() -> Self {
        Self::new(
            "You are disconnected, but Dashi couldn’t erase your API key from the system keyring. \
             If it is still there, you can remove it yourself.",
            None,
        )
    }
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        match error {
            // A Server too old for API keys answers the same, hence the version.
            Error::Unauthorized => Self::new(
                "The server refused this API key. Check the key, and that the server runs Umami \
                 v3.4.0 or later.",
                Field::ApiKey,
            ),
            Error::InvalidServerUrl => Self::new(
                "This isn’t a valid URL. It should start with https:// or http://.",
                Field::ServerUrl,
            ),
            Error::Transport(_) => Self::new(
                "Dashi can’t reach this server. Check the URL and your network.",
                Field::ServerUrl,
            ),
            // Connecting asks for no Website in particular: none is unavailable.
            Error::NotUmami { .. } | Error::Decode(_) | Error::WebsiteUnavailable => Self::new(
                "This address answers, but not as Umami. Check the URL, including any path after \
                 the domain.",
                Field::ServerUrl,
            ),
            Error::Redirected { location } => {
                let target = location.as_deref().unwrap_or("another address");
                Self::new(
                    format!("This address redirects to {target}. Check the URL."),
                    Field::ServerUrl,
                )
            }
            Error::Status { status } => Self::new(
                format!("The server answered with an error ({status}). Try again in a moment."),
                None,
            ),
        }
    }
}
