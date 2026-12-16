//! The address of a Server.

use std::fmt;

use reqwest::Url;

use crate::Error;

/// The address of a Server, in one form however it was typed: without a trailing slash, and with
/// the sub-path the Server lives under, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerUrl(Url);

impl ServerUrl {
    /// Reads an address typed by a user.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidServerUrl`] when `text` is not an `http` or `https` URL.
    pub fn parse(text: &str) -> Result<Self, Error> {
        let mut url = Url::parse(text.trim()).map_err(|_| Error::InvalidServerUrl)?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err(Error::InvalidServerUrl);
        }
        // A name and password would take the place of the API key in the requests.
        url.set_username("").map_err(|()| Error::InvalidServerUrl)?;
        url.set_password(None)
            .map_err(|()| Error::InvalidServerUrl)?;
        url.set_query(None);
        url.set_fragment(None);
        let path = url.path().trim_end_matches('/').to_owned();
        url.set_path(&path);
        Ok(Self(url))
    }

    /// The name or address of the machine, with its port when it is not the usual one.
    pub fn host(&self) -> String {
        let host = self.0.host_str().unwrap_or_default();
        match self.0.port() {
            Some(port) => format!("{host}:{port}"),
            None => host.to_owned(),
        }
    }

    /// The address of `path`, such as `/api/websites`, on the Server. Umami redirects a path
    /// that starts or ends with one slash too many.
    pub(crate) fn join(&self, path: &str) -> String {
        format!("{self}{path}")
    }
}

impl fmt::Display for ServerUrl {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        // A URL without a path is written with one slash all the same.
        formatter.write_str(self.0.as_str().trim_end_matches('/'))
    }
}
