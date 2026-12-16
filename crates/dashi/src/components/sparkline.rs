//! A small curve without any axis, to see a trend at a glance.

use std::rc::Rc;

use gpui_kit::{
    App, Bounds, Hsla, Pixels, Window,
    component::plot::{
        Curve as Interpolation, IntoPlot, Plot,
        shape::{Area, Line},
    },
    px,
};

const LINE_WIDTH: f32 = 2.;
/// How strong the wash under the line is.
const WASH_OPACITY: f32 = 0.12;

/// How high each value goes, from zero to 1 for the highest. Worked out once, as the curve is drawn
/// again on every frame of a scroll.
#[derive(Clone)]
pub struct Curve(Rc<[f32]>);

impl Curve {
    pub fn new(values: &[u64]) -> Self {
        // All at zero, the values are a flat line at the bottom.
        let highest = values.iter().copied().max().unwrap_or_default().max(1);
        let heights = values.iter().map(|value| *value as f32 / highest as f32);
        Self(heights.collect())
    }
}

/// Fills the space it is given, from zero at the bottom to the highest value at the top. Straight
/// between two values: a rounded curve would dip below zero next to one.
#[derive(IntoPlot)]
pub struct Sparkline {
    curve: Curve,
    color: Hsla,
}

impl Sparkline {
    pub fn new(curve: Curve, color: impl Into<Hsla>) -> Self {
        Self {
            curve,
            color: color.into(),
        }
    }

    /// Where each value goes in a space of this `width` and `height`. The line stays whole at the
    /// top and at the bottom.
    fn points(&self, width: f32, height: f32) -> Vec<(f32, f32)> {
        let Curve(heights) = &self.curve;
        let step = width / heights.len().saturating_sub(1).max(1) as f32;
        let bottom = height - LINE_WIDTH / 2.;
        let climb = height - LINE_WIDTH;
        heights
            .iter()
            .enumerate()
            .map(|(position, share)| (position as f32 * step, bottom - share * climb))
            .collect()
    }
}

impl Plot for Sparkline {
    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, _: &mut App) {
        let height = bounds.size.height.as_f32();
        let points = self.points(bounds.size.width.as_f32(), height);
        Area::new()
            .data(points.iter().copied())
            .curve(Interpolation::Linear)
            .x(|(x, _)| Some(*x))
            .y0(height)
            .y1(|(_, y)| Some(*y))
            .fill(self.color.opacity(WASH_OPACITY))
            .stroke(self.color.opacity(0.))
            .paint(&bounds, window);
        Line::new()
            .data(points)
            .curve(Interpolation::Linear)
            .stroke_width(px(LINE_WIDTH))
            .stroke(self.color)
            .x(|(x, _)| Some(*x))
            .y(|(_, y)| Some(*y))
            .paint(&bounds, window);
    }
}
