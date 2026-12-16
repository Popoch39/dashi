//! What the chart draws: its points in words and numbers, and the scale they are read on.

use gpui_kit::SharedString;
use umami::{TrafficPoint, Unit};

use super::series::Series;
use crate::format;

/// How many steps the value axis has, above zero.
const STEPS: u64 = 4;

/// The traffic of a Website over a Period, ready to be drawn.
pub struct Chart {
    /// Oldest first.
    pub points: Vec<Point>,
    /// The value from one line of the grid to the next.
    step: u64,
}

pub struct Point {
    /// The date under the axis: `Sun 13`.
    pub tick: SharedString,
    /// The date in full: `Sunday, December 13`.
    pub title: SharedString,
    pub visitors: u64,
    pub views: u64,
}

impl Chart {
    /// The chart of `points`, which last a `unit` each.
    pub fn new(points: &[TrafficPoint], unit: Unit) -> Self {
        let highest = points.iter().map(|point| point.visitors.max(point.views));
        Self {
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
        let (tick, title) = match unit {
            Unit::Day => ("%a %-d", "%A, %B %-d"),
        };
        Self {
            tick: point.time.strftime(tick).to_string().into(),
            title: point.time.strftime(title).to_string().into(),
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
