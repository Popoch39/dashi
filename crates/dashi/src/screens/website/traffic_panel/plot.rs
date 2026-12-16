//! The drawing of the chart: the grid, an area for each series, and what follows the pointer.

use std::sync::Arc;

use gpui_kit::{
    AnyElement, App, Bounds, ElementId, Hsla, IntoElement, ParentElement as _, Pixels, Size,
    Window,
    component::plot::{
        Curve, Grid, IntoPlot, PathCaches, Plot, TooltipState,
        shape::{Area, Line},
        tooltip::{CrossLine, Dot, Tooltip},
    },
    point, px, rgb, size,
};

use super::{chart::Chart, series::Series, tooltip::tooltip};
use crate::theme::palette::Palette;

/// Between each side of the plot and the points nearest to it.
pub const INSET: f32 = 8.;
const LINE_WIDTH: f32 = 2.;
/// The mark of the point read, and the surface that sets it apart from the lines.
const DOT_SIZE: f32 = 10.;
const DOT_OUTLINE: f32 = 2.;
const MARK_SIZE: f32 = DOT_SIZE + 2. * DOT_OUTLINE;

/// Fills the place it is given. It redraws the current view when the pointer moves over it, so it
/// belongs in a cached view.
#[derive(IntoPlot)]
pub struct TrafficPlot {
    chart: Arc<Chart>,
}

impl TrafficPlot {
    pub fn new(chart: Arc<Chart>) -> Self {
        Self { chart }
    }

    /// Where the point number `index` of `series` is, from the corner of the plot.
    fn place(
        &self,
        index: usize,
        series: Series,
        bounds: Bounds<Pixels>,
    ) -> gpui_kit::Point<Pixels> {
        let width = bounds.size.width - px(2. * INSET);
        let value = series.value(&self.chart.points[index]);
        point(
            px(INSET) + width * self.chart.position_of(index),
            bounds.size.height * (1. - self.chart.height_of(value)),
        )
    }

    fn paint_grid(&self, bounds: &Bounds<Pixels>, window: &mut Window, cx: &App) {
        let palette = Palette::of(cx);
        let heights = self.chart.levels().map(|level| self.chart.height_of(level));
        let lines = heights.map(|height| bounds.size.height * (1. - height));
        // The first is the baseline.
        let colors =
            std::iter::once(palette.chart_axis).chain(std::iter::repeat(palette.chart_grid));
        for (line, color) in lines.zip(colors) {
            Grid::new()
                .y([line])
                .stroke(rgb(color))
                .paint(bounds, window);
        }
    }

    /// Straight from point to point: a smooth curve would dip below zero beside a day without
    /// traffic.
    fn paint_series(&self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        // Kept from one frame to the next, as the shapes stay the same while the pointer moves.
        let shapes = PathCaches::for_paint("areas", window, cx);
        let strokes = PathCaches::for_paint("lines", window, cx);
        let colors = Series::ALL.map(|series| series.color(cx));
        for (number, series) in Series::ALL.into_iter().enumerate().rev() {
            let color = colors[number];
            let places = (0..self.chart.points.len()).map(|index| {
                let place = self.place(index, series, bounds);
                (place.x.as_f32(), place.y.as_f32())
            });
            let places: Vec<_> = places.collect();
            shapes.update(cx, |shapes, _| {
                let (fill, edge) = shapes.slot_pair(number);
                Area::new()
                    .data(places.iter().copied())
                    .curve(Curve::Linear)
                    .x(|place: &(f32, f32)| Some(place.0))
                    .y0(bounds.size.height.as_f32())
                    .y1(|place: &(f32, f32)| Some(place.1))
                    .fill(color.opacity(series.wash()))
                    .paint_cached(&bounds, fill, edge, window);
            });
            strokes.update(cx, |strokes, _| {
                Line::new()
                    .data(places)
                    .curve(Curve::Linear)
                    .x(|place: &(f32, f32)| Some(place.0))
                    .y(|place: &(f32, f32)| Some(place.1))
                    .stroke_width(px(LINE_WIDTH))
                    .stroke(color)
                    .paint_cached(&bounds, strokes.slot(number), window);
            });
        }
    }
}

/// The marks of the point read, each over the surface that sets it apart.
fn dots(state: &TooltipState, cx: &App) -> impl Iterator<Item = Dot> {
    let surface: Hsla = rgb(Palette::of(cx).surface).into();
    let dot = |place, size, color| Dot::new(place).size(px(size)).stroke(color).fill(color);
    state
        .dots
        .iter()
        .zip(Series::ALL)
        .rev()
        .flat_map(move |(place, series)| {
            [
                dot(*place, MARK_SIZE, surface),
                dot(*place, DOT_SIZE, series.color(cx)),
            ]
        })
}

impl Plot for TrafficPlot {
    /// What makes it follow the pointer.
    fn id(&self) -> Option<ElementId> {
        Some("plot".into())
    }

    fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        self.paint_grid(&bounds, window, cx);
        self.paint_series(bounds, window, cx);
    }

    fn tooltip_state(
        &self,
        position: gpui_kit::Point<Pixels>,
        bounds: Bounds<Pixels>,
        _: &App,
    ) -> Option<TooltipState> {
        if self.chart.points.is_empty() {
            return None;
        }
        let width = bounds.size.width - px(2. * INSET);
        let index = self.chart.nearest((position.x - px(INSET)) / width);
        let dots = Series::ALL.map(|series| self.place(index, series, bounds));
        Some(TooltipState::new(index, dots[0], dots.into()))
    }

    fn tooltip(
        &self,
        state: &TooltipState,
        cursor: gpui_kit::Point<Pixels>,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let shown = self.chart.points.get(state.index)?;
        let marks = state.dots.iter().map(|place| {
            Bounds::centered_at(bounds.origin + *place, size(px(MARK_SIZE), px(MARK_SIZE)))
        });
        let pointer = bounds.origin + cursor;
        let in_sight = marks.fold(Bounds::new(pointer, Size::default()), |all, mark| {
            all.union(&mark)
        });
        let tooltip = tooltip(shown, pointer, in_sight, bounds, window, cx);
        // gpui-kit's own box shows text the tests cannot read, and can leave the window.
        let overlay = Tooltip::new(cursor, bounds.size)
            .appearance(false)
            .cross_line(CrossLine::new(state.cross_line))
            .dots(dots(state, cx))
            .child(tooltip);
        Some(overlay.into_any_element())
    }
}
