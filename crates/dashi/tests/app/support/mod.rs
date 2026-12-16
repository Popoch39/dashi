//! What the tests act with: the app in its window, the Umami it talks to, and the parts of the
//! machine they replace.

mod dashi;
mod folder;
mod keyring;
mod machine;
mod studio;
mod umami;

pub use dashi::Dashi;
pub use machine::Machine;
pub use studio::Studio;
pub use umami::{DayCount, Figures, HourCount, Role, Stranger, Umami, Version};
