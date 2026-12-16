//! The client: the requests it can make, one area per child module, and what they all share.

mod analytics;
mod visitor_trends;
mod websites;

use std::time::Duration;

use reqwest::{
    Response, StatusCode,
    header::{AUTHORIZATION, HeaderValue, LOCATION},
    redirect,
};
use serde::{
    Deserialize, Serialize,
    de::{DeserializeOwned, IgnoredAny},
};

use crate::{Error, ServerUrl};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// Acts for one user of one Server. Its futures need a tokio runtime.
pub struct Client {
    http: reqwest::Client,
    server: ServerUrl,
    authorization: HeaderValue,
}

impl Client {
    /// A client that reads `server` with `api_key`. Nothing is sent yet.
    ///
    /// # Errors
    ///
    /// [`Error::Unauthorized`] when `api_key` holds characters no Server could accept, and
    /// [`Error::Transport`] when the HTTP stack cannot be set up.
    pub fn new(server: ServerUrl, api_key: &str) -> Result<Self, Error> {
        let mut authorization = HeaderValue::from_str(&format!("Bearer {}", api_key.trim()))
            .map_err(|_| Error::Unauthorized)?;
        // Keeps the key out of the debug output of requests.
        authorization.set_sensitive(true);
        let http = reqwest::Client::builder()
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(REQUEST_TIMEOUT)
            // Followed, a redirect to another host would lose the key, and the 401 that comes
            // back would blame the key instead of the URL.
            .redirect(redirect::Policy::none())
            .build()
            .map_err(Error::Transport)?;
        Ok(Self {
            http,
            server,
            authorization,
        })
    }

    /// The Server it reads.
    pub fn server(&self) -> &ServerUrl {
        &self.server
    }

    async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, impl Serialize)],
    ) -> Result<T, Error> {
        let response = self
            .http
            .get(self.server.join(path))
            .query(query)
            .header(AUTHORIZATION, self.authorization.clone())
            .send()
            .await
            .map_err(Error::Transport)?;
        let status = response.status();
        if status.is_redirection() {
            return Err(Error::Redirected {
                location: redirect_target(&response, path),
            });
        }
        let body = response.bytes().await.map_err(Error::Transport)?;
        if !status.is_success() {
            return Err(refusal(status, &body));
        }
        serde_json::from_slice(&body).map_err(Error::Decode)
    }
}

/// What a failing answer means.
fn refusal(status: StatusCode, body: &[u8]) -> Error {
    /// What the failures of every version of Umami have in common.
    #[derive(Deserialize)]
    struct Refusal {
        #[serde(rename = "error")]
        _error: IgnoredAny,
    }

    let is_from_umami = serde_json::from_slice::<Refusal>(body).is_ok();
    // A proxy that asks for a password also answers 401.
    if is_from_umami && status == StatusCode::UNAUTHORIZED {
        return Error::Unauthorized;
    }
    // A Server that is down answers through its proxy, or with nothing at all.
    let is_server_error = status.is_server_error();
    let status = status.as_u16();
    if is_from_umami || is_server_error {
        Error::Status { status }
    } else {
        Error::NotUmami { status }
    }
}

/// The address that `response`, the answer to a request for `path`, redirects to. It may give it
/// relative to its own.
fn redirect_target(response: &Response, path: &str) -> Option<String> {
    let location = response.headers().get(LOCATION)?.to_str().ok()?;
    let target = response.url().join(location).ok()?;
    let target = ServerUrl::parse(target.as_str()).ok()?.to_string();
    Some(target.strip_suffix(path).unwrap_or(&target).to_owned())
}
