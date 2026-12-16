//! Where the API key of a Connection is kept between launches: the system keyring.

use keyring::Entry;

/// The service the API keys are filed under in the system keyring.
const KEYRING_SERVICE: &str = "io.github.popoch39.Dashi";

/// A place that keeps the API key of each Server across launches. Its operations can block, such
/// as while the user unlocks the keyring, so they run off the UI thread.
pub trait CredentialStore: Send + Sync {
    /// The API key kept for `server`, if any.
    fn load(&self, server: &str) -> keyring::Result<Option<String>>;
    /// Keeps `api_key` for `server`, replacing the one kept before.
    fn save(&self, server: &str, api_key: &str) -> keyring::Result<()>;
    /// Forgets the API key kept for `server`, if any.
    fn delete(&self, server: &str) -> keyring::Result<()>;
}

/// The system keyring: the Secret Service on Linux, the Keychain on macOS, the Credential
/// Manager on Windows.
pub struct SystemKeyring;

impl CredentialStore for SystemKeyring {
    fn load(&self, server: &str) -> keyring::Result<Option<String>> {
        match Entry::new(KEYRING_SERVICE, server)?.get_password() {
            Ok(api_key) => Ok(Some(api_key)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(error),
        }
    }

    fn save(&self, server: &str, api_key: &str) -> keyring::Result<()> {
        Entry::new(KEYRING_SERVICE, server)?.set_password(api_key)
    }

    fn delete(&self, server: &str) -> keyring::Result<()> {
        match Entry::new(KEYRING_SERVICE, server)?.delete_credential() {
            Err(keyring::Error::NoEntry) => Ok(()),
            result => result,
        }
    }
}
