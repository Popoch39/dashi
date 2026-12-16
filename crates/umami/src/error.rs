//! Why a call to a Server failed.

/// Why a call to a Server failed. No variant carries the API key.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The text is not the URL of a web server.
    #[error("not an http or https URL")]
    InvalidServerUrl,
    /// The Server refused the API key. One older than v3.4.0, which has no API keys, answers the
    /// same.
    #[error("the server refused the API key")]
    Unauthorized,
    /// The Website is gone, or the user can no longer see it.
    #[error("the website is not available")]
    WebsiteUnavailable,
    /// The Server sends to another address. The client does not go there: the API key is only
    /// for the address the user gave.
    #[error("the server redirects to {}", location.as_deref().unwrap_or("an unknown address"))]
    Redirected {
        /// Where to, when the Server says so, without the path of the request: what to give as
        /// the URL of the Server, if it is the one meant.
        location: Option<String>,
    },
    /// Something answers with a failure that Umami never gives. Umami itself says what is wrong
    /// in JSON.
    #[error("the answer, of status {status}, is not one of Umami")]
    NotUmami {
        /// The HTTP status.
        status: u16,
    },
    /// The Server answered with another failing status.
    #[error("the server answered with status {status}")]
    Status {
        /// The HTTP status.
        status: u16,
    },
    /// The request could not be sent, or its answer not be received.
    #[error("could not reach the server")]
    Transport(#[source] reqwest::Error),
    /// The answer is not one of Umami.
    #[error("the answer is not one of Umami")]
    Decode(#[source] serde_json::Error),
}
