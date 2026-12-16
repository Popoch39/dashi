//! What answers at an address that is not the one of an Umami.

use serde_json::json;
use wiremock::ResponseTemplate;

use super::answers;

/// Another server, which knows nothing of Umami.
#[derive(Debug, Clone, Copy)]
pub enum Stranger {
    /// It answers every path with the page of its app.
    SinglePageApp,
    /// It has no page at the paths of Umami.
    Website,
    /// It asks for a name and a password before anything else.
    PasswordProtected,
    /// It has an API of its own.
    OtherApi,
}

impl Stranger {
    pub const ALL: [Self; 4] = [
        Self::SinglePageApp,
        Self::Website,
        Self::PasswordProtected,
        Self::OtherApi,
    ];

    pub fn answer(self) -> ResponseTemplate {
        match self {
            Self::SinglePageApp => {
                ResponseTemplate::new(200).set_body_raw("<!DOCTYPE html><html></html>", "text/html")
            }
            Self::Website => answers::not_found(),
            Self::PasswordProtected => ResponseTemplate::new(401)
                .insert_header("www-authenticate", "Basic")
                .set_body_raw("<h1>401 Authorization Required</h1>", "text/html"),
            Self::OtherApi => ResponseTemplate::new(200).set_body_json(json!({"status": "ok"})),
        }
    }
}
