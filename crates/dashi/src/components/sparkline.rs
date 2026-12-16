//! A small curve without any axis, to see a trend at a glance.

use std::rc::Rc;

use gpui_kit::{
    App, Bounds, Hsla, Pixels, Window,
    component::plot::{
        Curve, IntoPlot, Plot,
        shape::{Area, Line},
    },
    px,
};

const LINE_WIDTH: f32 = 2.;
/// How strong the wash under the line is.
const WASH_OPACITY: f32 = 0.12;

/// Fills the space it is given, from zero at the bottom to the highest value at the top. Straight
/// between two values: a rounded curve would dip below zero next to one.
#[derive(IntoPlot)]
pub struct Sparkline {
    values: Rc<[f32]>,
    color: Hsla,
}

impl Sparkline {
    pub fn new(values: Rc<[f32]>, color: impl Into<Hsla>) -> Self {
        Self {
            values,
            color: color.into(),
        }
    }

    /// Where each value goes in a space of this `width` and `height`. The line stays whole at the
    /// top and at the bottom.
    fn points(&self, width: f32, height: f32) -> Vec<(f32, f32)> {
        // All at zero, the values are a flat line at the bottom.
        let highest = self.values.iter().copied().fold(1., f32::max);
        let step = width / self.values.len().saturating_sub(1).max(1) as f32;
        let bottom = height - LINE_WIDTH / 2.;
        let climb = height - LINE_WIDTH;
        self.values
            .iter()
            .enumerate()
            .map(|(position, value)| (position as f32 * step, bottom - value / highest * climb))
            .collect()
    }
}

impl Plot for Sparkline {
    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, _: &mut App) {
        let height = bounds.size.height.as_f32();
        let points = self.points(bounds.size.width.as_f32(), height);
        Area::new()
            .data(points.clone())
            .curve(Curve::Linear)
            .x(|(x, _)| Some(*x))
            .y0(height)
            .y1(|(_, y)| Some(*y))
            .fill(self.color.opacity(WASH_OPACITY))
            .stroke(self.color.opacity(0.))
            .paint(&bounds, window);
        Line::new()
            .data(points)
            .curve(Curve::Linear)
            .stroke_width(px(LINE_WIDTH))
            .stroke(self.color)
            .x(|(x, _)| Some(*x))
            .y(|(_, y)| Some(*y))
            .paint(&bounds, window);
    }
}
