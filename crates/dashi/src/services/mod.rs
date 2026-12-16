//! What the app needs from outside its window: the network runtime, the system keyring and files.

pub(crate) mod atomic_file;
pub mod credential_store;
pub(crate) mod runtime_bridge;
pub(crate) mod worker;
