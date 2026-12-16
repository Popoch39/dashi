//! Dashi, a desktop client that shows the analytics of a self-hosted Umami server.
//!
//! A library, so that the tests start the same app as `main`: [`app::install`], then
//! [`app::open`].

pub mod app;
pub mod environment;
pub mod services;
pub mod theme;

mod appearance;
mod components;
mod connections;
mod format;
mod preferences;
mod refresh;
mod root_view;
mod screens;
mod window_icon;
