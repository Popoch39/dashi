//! The Periods the page of a Website offers.

use gpui_kit::{App, Entity};
use jiff::ZonedDateTime;
use umami::Period;

/// The Period chosen for a Website. Its one owner is the entity the page creates: the switch
/// changes it, and each panel observes it.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum PeriodChoice {
    Last24Hours,
    /// The one of the cards, so that a Website opens on what its card showed.
    #[default]
    Last7Days,
    Last30Days,
}

impl PeriodChoice {
    /// From the shortest to the longest.
    pub const ALL: [Self; 3] = [Self::Last24Hours, Self::Last7Days, Self::Last30Days];

    /// How long it is.
    pub fn label(self) -> &'static str {
        match self {
            Self::Last24Hours => "24 hours",
            Self::Last7Days => "7 days",
            Self::Last30Days => "30 days",
        }
    }

    /// The Period itself, when it ends `now`.
    pub fn ending(self, now: &ZonedDateTime) -> Period {
        match self {
            Self::Last24Hours => Period::last_24_hours(now),
            Self::Last7Days => Period::last_7_days(now),
            Self::Last30Days => Period::last_30_days(now),
        }
    }

    /// Makes this the Period `chosen`.
    pub fn choose(self, chosen: &Entity<Self>, cx: &mut App) {
        chosen.update(cx, |chosen, cx| {
            if *chosen != self {
                *chosen = self;
                cx.notify();
            }
        });
    }
}
