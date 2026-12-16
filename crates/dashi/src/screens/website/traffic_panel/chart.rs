//! What the chart draws: its points in words and numbers, and the scale they are read on.

use gpui_kit::SharedString;
use umami::{TrafficPoint, Unit};

use super::{super::period_choice::PeriodChoice, series::Series};
use crate::format;

/// How many steps the value axis has, above zero.
const STEPS: u64 = 4;

/// The traffic of a Website over a Period, ready to be drawn.
#[derive(PartialEq, Eq)]
pub struct Chart {
    /// What it shows, for who does not see it.
    pub description: &'static str,
    /// Oldest first.
    pub points: Vec<Point>,
    /// The dates or times under the axis, each with the number of its point.
    pub ticks: Vec<(usize, SharedString)>,
    /// The value from one line of the grid to the next.
    step: u64,
}

#[derive(PartialEq, Eq)]
pub struct Point {
    /// The date in full: `Sunday, December 13`, with the hour if the point lasts one.
    pub title: SharedString,
    pub visitors: u64,
    pub views: u64,
}

impl Chart {
    /// The chart of `points`, which last a `unit` each, over the Period `choice`.
    pub fn new(points: &[TrafficPoint], choice: PeriodChoice, unit: Unit) -> Self {
        let highest = points.iter().map(|point| point.visitors.max(point.views));
        Self {
            description: match unit {
                Unit::Hour => "Visitors and Views hour by hour",
                Unit::Day => "Visitors and Views day by day",
            },
            ticks: ticks(points, choice),
            step: round_step(highest.max().unwrap_or_default()),
            points: points.iter().map(|point| Point::new(point, unit)).collect(),
        }
    }

    /// The values of the lines of the grid, from zero up.
    pub fn levels(&self) -> impl Iterator<Item = u64> {
        (0..=STEPS).map(|number| self.step.saturating_mul(number))
    }

    /// How high `value` is, as a share of the value axis.
    pub fn height_of(&self, value: u64) -> f32 {
        (value as f64 / (STEPS as f64 * self.step as f64)) as f32
    }

    /// How far the point number `index` is from the first, as a share of the Period.
    pub fn position_of(&self, index: usize) -> f32 {
        index as f32 / self.last_index().max(1) as f32
    }

    /// The point nearest to `position`, a share of the Period.
    pub fn nearest(&self, position: f32) -> usize {
        let index = (position * self.last_index() as f32).round();
        (index.max(0.) as usize).min(self.last_index())
    }

    fn last_index(&self) -> usize {
        self.points.len().saturating_sub(1)
    }
}

impl Point {
    fn new(point: &TrafficPoint, unit: Unit) -> Self {
        let date = point.time.strftime("%A, %B %-d");
        let title = match unit {
            Unit::Hour => {
                let hour = point.time.hour();
                let next = (hour + 1) % 24;
                format!("{date}, {hour:02}:00–{next:02}:00")
            }
            Unit::Day => date.to_string(),
        };
        Self {
            title: title.into(),
            visitors: point.visitors,
            views: point.views,
        }
    }

    /// The whole in words, for who does not see the chart.
    pub fn description(&self) -> SharedString {
        let [visitors, views] = Series::ALL.map(|series| {
            format!(
                "{} {}",
                series.label(),
                format::full_number(series.value(self))
            )
        });
        format!("{}: {visitors}, {views}", self.title).into()
    }
}

/// The dates or times that fit under the axis, such as `14:00`, `Sun 13` or `Dec 13`. They are
/// counted back from the last point, so that the current hour or day always has its own.
fn ticks(points: &[TrafficPoint], choice: PeriodChoice) -> Vec<(usize, SharedString)> {
    let (format, interval) = match choice {
        PeriodChoice::Last24Hours => ("%H:00", 4),
        PeriodChoice::Last7Days => ("%a %-d", 1),
        PeriodChoice::Last30Days => ("%b %-d", 5),
    };
    let points = points.iter().enumerate().rev().step_by(interval);
    let mut ticks: Vec<_> = points
        .map(|(index, point)| (index, point.time.strftime(format).to_string().into()))
        .collect();
    ticks.reverse();
    ticks
}

/// The smallest step, of 1, 2, 2.5 or 5 times a power of ten, that takes the axis up to
/// `highest`. Whole, as half a Visitor means nothing.
fn round_step(highest: u64) -> u64 {
    let least = highest.div_ceil(STEPS);
    let mut unit: u64 = 1;
    loop {
        let five = unit.saturating_mul(5);
        // Of 1, the third is 2 again instead of 2.5.
        let steps = [unit, unit.saturating_mul(2), five / 2, five];
        if let Some(step) = steps.into_iter().find(|step| *step >= least) {
            return step;
        }
        unit = unit.saturating_mul(10);
    }
}
