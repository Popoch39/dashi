//! Why a panel of the page has nothing to show, in the words of the user.

use gpui_kit::SharedString;
use umami::Error;

pub struct Failure {
    pub title: SharedString,
    pub reason: SharedString,
    /// Whether asking again may help.
    pub can_retry: bool,
}

impl Failure {
    /// `title` says what could not be loaded.
    pub fn new(title: &'static str, error: &Error) -> Self {
        if matches!(error, Error::WebsiteUnavailable) {
            return Self {
                title: "This website is no longer available".into(),
                reason: "It was deleted in Umami, or you no longer have access to it.".into(),
                can_retry: false,
            };
        }
        Self {
            title: title.into(),
            reason: reason(error),
            can_retry: true,
        }
    }
}

fn reason(error: &Error) -> SharedString {
    match error {
        Error::Transport(error) if error.is_timeout() => {
            "The server took too long to answer.".into()
        }
        Error::Transport(_) => "Dashi can’t reach the server. Check your network.".into(),
        Error::Unauthorized => "The server no longer accepts your API key.".into(),
        Error::Status { status } => format!("The server answered with an error ({status}).").into(),
        Error::InvalidServerUrl
        | Error::WebsiteUnavailable
        | Error::Redirected { .. }
        | Error::NotUmami { .. }
        | Error::Decode(_) => "The server no longer answers as Umami.".into(),
    }
}
