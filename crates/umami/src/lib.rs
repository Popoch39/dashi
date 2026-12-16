//! A read-only client for the API of a self-hosted Umami, from v3.4.0 on.
//!
//! [`Client`] acts for one user of one Server with an API key. It only ever sends `GET`.

#![deny(missing_docs)]

mod client;
mod error;
mod key_figures;
mod period;
mod server_url;
mod traffic;
mod visitor_trend;
mod website;

pub use client::Client;
pub use error::Error;
pub use key_figures::{ComparedKeyFigures, KeyFigures};
pub use period::Period;
pub use server_url::ServerUrl;
pub use traffic::{TrafficPoint, Unit};
pub use visitor_trend::VisitorTrend;
pub use website::Website;
