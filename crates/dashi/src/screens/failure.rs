//! Why a screen, or a part of one, has nothing to show, in the words of the user.

use gpui_kit::{App, ClickEvent, SharedString, Window};
use umami::Error;

use crate::components::{Button, LoadFailure};

#[derive(PartialEq, Eq)]
pub struct Failure {
    title: SharedString,
    reason: SharedString,
    /// Whether asking again may help.
    can_retry: bool,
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

    /// Says it in place of what could not be loaded, with a button that asks again when it may
    /// help.
    pub fn message(
        &self,
        ask_again: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> LoadFailure {
        let message = LoadFailure::new(self.title.clone(), self.reason.clone());
        if !self.can_retry {
            return message;
        }
        message.action(Button::outline("try-again", "Try again", cx).on_click(ask_again))
    }
}

fn reason(error: &Error) -> SharedString {
    match error {
        Error::Transport(error) if error.is_timeout() => {
            "The server took too long to answer.".into()
        }
        Error::Transport(_) => "Dashi can’t reach the server. Check your network.".into(),
        // `ask_server` leads to the Connection form instead.
        Error::Unauthorized => "The server no longer accepts your API key.".into(),
        Error::Status { status } => format!("The server answered with an error ({status}).").into(),
        Error::Redirected { location } => {
            let target = location.as_deref().unwrap_or("another address");
            format!("The server’s address redirects to {target}.").into()
        }
        Error::InvalidServerUrl
        | Error::WebsiteUnavailable
        | Error::NotUmami { .. }
        | Error::Decode(_) => "The server no longer answers as Umami.".into(),
    }
}
