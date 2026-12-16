//! The client: the requests it can make, one area per child module, and what they all share.

mod analytics;
mod websites;

use std::time::Duration;

use reqwest::{
    Response, StatusCode,
    header::{AUTHORIZATION, HeaderValue, LOCATION},
    redirect,
};
use serde::{Serialize, de::DeserializeOwned};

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
        let body = accept(response)?.bytes().await.map_err(Error::Transport)?;
        serde_json::from_slice(&body).map_err(Error::Decode)
    }
}

/// Lets a success through. The status alone tells a failure: the body of one can be empty, text
/// or a whole page.
fn accept(response: Response) -> Result<Response, Error> {
    let status = response.status();
    if status.is_success() {
        Ok(response)
    } else if status == StatusCode::UNAUTHORIZED {
        Err(Error::Unauthorized)
    } else if status.is_redirection() {
        Err(Error::Redirected {
            location: redirect_target(&response),
        })
    } else {
        Err(Error::Status {
            status: status.as_u16(),
        })
    }
}

/// The address `response` redirects to, which it may give relative to its own.
fn redirect_target(response: &Response) -> Option<String> {
    let location = response.headers().get(LOCATION)?.to_str().ok()?;
    response.url().join(location).ok().map(String::from)
}
