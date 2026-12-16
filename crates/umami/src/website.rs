//! A site or app tracked by Umami.

use serde::Deserialize;

/// A site or app tracked by Umami.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[non_exhaustive]
pub struct Website {
    /// What identifies it on its Server.
    pub id: String,
    /// The name it was given, which is not unique.
    pub name: String,
    /// The domain it was given, if any.
    pub domain: Option<String>,
}
