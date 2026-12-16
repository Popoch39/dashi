//! What is written for each Key figure: its value, and how it changed since the Previous period.

use gpui_kit::SharedString;
use umami::{ComparedKeyFigures, KeyFigures};

use crate::format;

const NO_VALUE: &str = "–";
const NO_EARLIER_DATA: &str = "No earlier data";

/// One Key figure, ready to be shown.
#[derive(PartialEq, Eq)]
pub struct Figure {
    pub label: &'static str,
    pub value: SharedString,
    /// None when there is no value to compare.
    pub comparison: Option<Comparison>,
    /// The whole in words, for who does not see it.
    pub description: SharedString,
}

/// How a Key figure compares to the Previous period.
#[derive(PartialEq, Eq)]
pub enum Comparison {
    Change(Change),
    /// Why no change can be given.
    Note(SharedString),
}

#[derive(PartialEq, Eq)]
pub struct Change {
    pub direction: Direction,
    pub verdict: Verdict,
    /// How much, without the direction.
    pub amount: SharedString,
    description: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Flat,
}

/// Whether a change is good news.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Good,
    Bad,
    Neutral,
}

impl Figure {
    /// The five Key figures, in the order they are shown.
    pub fn all(figures: &ComparedKeyFigures) -> [Self; 5] {
        let (current, previous) = (&figures.current, &figures.previous);
        [
            Self::count("Visitors", current.visitors, previous.visitors),
            Self::count("Visits", current.visits, previous.visits),
            Self::count("Views", current.views, previous.views),
            Self::bounce_rate(current, previous),
            Self::visit_duration(current, previous),
        ]
    }

    fn count(label: &'static str, current: u64, previous: u64) -> Self {
        let comparison = match previous {
            0 => Comparison::Note(NO_EARLIER_DATA.into()),
            _ => Comparison::Change(Change::relative(current as f64, previous as f64)),
        };
        Self::new(label, format::number(current), comparison)
    }

    fn bounce_rate(current: &KeyFigures, previous: &KeyFigures) -> Self {
        let label = "Bounce rate";
        let Some(rate) = current.bounce_rate() else {
            return Self::without_value(label);
        };
        let comparison = match previous.bounce_rate() {
            None => Comparison::Note(NO_EARLIER_DATA.into()),
            Some(previous) => Comparison::Change(Change::of_bounce_rate(rate, previous)),
        };
        Self::new(label, format!("{:.0}%", rate * 100.).into(), comparison)
    }

    fn visit_duration(current: &KeyFigures, previous: &KeyFigures) -> Self {
        let label = "Visit duration";
        let Some(duration) = current.visit_duration() else {
            return Self::without_value(label);
        };
        let comparison = match previous.visit_duration() {
            None => Comparison::Note(NO_EARLIER_DATA.into()),
            // There were Visits, but nothing is a percentage of no time at all.
            Some(previous) if previous.is_zero() => {
                Comparison::Note(format!("Was {}", format::duration(previous)).into())
            }
            Some(previous) => Comparison::Change(Change::relative(
                duration.as_secs_f64(),
                previous.as_secs_f64(),
            )),
        };
        Self::new(label, format::duration(duration), comparison)
    }

    fn new(label: &'static str, value: SharedString, comparison: Comparison) -> Self {
        let compared = match &comparison {
            Comparison::Change(change) => change.description.clone(),
            Comparison::Note(note) => note.to_lowercase(),
        };
        Self {
            label,
            description: format!("{label} {value}, {compared}").into(),
            value,
            comparison: Some(comparison),
        }
    }

    fn without_value(label: &'static str) -> Self {
        Self {
            label,
            value: NO_VALUE.into(),
            comparison: None,
            description: format!("{label}, no value").into(),
        }
    }
}

impl Change {
    /// The change from `previous`, which is not zero, as a percentage of it. More is better.
    fn relative(current: f64, previous: f64) -> Self {
        let change = (current - previous) / previous * 100.;
        let direction = Direction::of(change);
        let verdict = match direction {
            Direction::Up => Verdict::Good,
            Direction::Down => Verdict::Bad,
            Direction::Flat => Verdict::Neutral,
        };
        let percentage = format!("{}%", format::number(change.abs().round() as u64));
        let description = direction.describe(&percentage);
        Self {
            direction,
            verdict,
            amount: percentage.into(),
            description,
        }
    }

    /// The change between two Bounce rates, in percentage points. Less is better.
    fn of_bounce_rate(current: f64, previous: f64) -> Self {
        let change = (current - previous) * 100.;
        let direction = Direction::of(change);
        let verdict = match direction {
            Direction::Up => Verdict::Bad,
            Direction::Down => Verdict::Good,
            Direction::Flat => Verdict::Neutral,
        };
        let points = change.abs().round();
        let (short, long) = if points == 1. {
            ("pt", "point")
        } else {
            ("pts", "points")
        };
        Self {
            direction,
            verdict,
            amount: format!("{points} {short}").into(),
            description: direction.describe(&format!("{points} {long}")),
        }
    }
}

impl Direction {
    /// The direction of a change that is shown without decimals.
    fn of(change: f64) -> Self {
        match change.round() {
            change if change > 0. => Self::Up,
            change if change < 0. => Self::Down,
            _ => Self::Flat,
        }
    }

    fn describe(self, amount: &str) -> String {
        match self {
            Self::Up => format!("up {amount}"),
            Self::Down => format!("down {amount}"),
            Self::Flat => "no change".to_owned(),
        }
    }
}
