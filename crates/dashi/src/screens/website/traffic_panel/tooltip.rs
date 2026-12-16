//! What the pointer reads on the chart: the date and the values of the nearest point.

use gpui_kit::{
    Anchor, App, Bounds, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    Pixels, Role, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, anchored,
    component::{h_flex, label::Label, v_flex},
    point, px, rgb,
};

use super::{chart::Point, series::Series};
use crate::{
    format,
    theme::{
        metrics::{RADIUS_CONTROL, floating_shadow},
        palette::Palette,
        typography::Typography as _,
    },
};

/// Between the pointer and the tooltip.
const GAP: f32 = 12.;
/// Between the tooltip and the edges of the window, at least.
const WINDOW_MARGIN: f32 = 8.;
const MINIMUM_WIDTH: f32 = 150.;
const PADDING_X: f32 = 12.;
const PADDING_Y: f32 = 10.;
const ROW_GAP: f32 = 4.;
const COLUMN_GAP: f32 = 16.;

/// The tooltip of `shown`, beside the `pointer` on the side where the `chart` has the most room,
/// and inside the window. Both are in the coordinates of the window.
pub fn tooltip(
    shown: &Point,
    pointer: gpui_kit::Point<Pixels>,
    chart: Bounds<Pixels>,
    cx: &App,
) -> impl IntoElement + use<> {
    let middle = chart.center();
    let (right, below) = (pointer.x < middle.x, pointer.y < middle.y);
    let corner = match (right, below) {
        (true, true) => Anchor::TopLeft,
        (true, false) => Anchor::BottomLeft,
        (false, true) => Anchor::TopRight,
        (false, false) => Anchor::BottomRight,
    };
    let gap = |forward| if forward { px(GAP) } else { px(-GAP) };
    anchored()
        .position(pointer)
        .anchor(corner)
        .offset(point(gap(right), gap(below)))
        .snap_to_window_with_margin(px(WINDOW_MARGIN))
        .child(card(shown, cx))
}

fn card(shown: &Point, cx: &App) -> impl IntoElement + use<> {
    let palette = Palette::of(cx);
    v_flex()
        .id("tooltip")
        .role(Role::Tooltip)
        .aria_label(shown.description())
        .test_support()
        .min_w(px(MINIMUM_WIDTH))
        .px(px(PADDING_X))
        .py(px(PADDING_Y))
        .gap(px(ROW_GAP))
        .rounded(px(RADIUS_CONTROL))
        .border_1()
        .border_color(rgb(palette.border))
        .bg(rgb(palette.surface))
        .shadow(floating_shadow(cx))
        .child(
            Label::new(shown.title.clone())
                .whitespace_nowrap()
                .small_text()
                .font_weight(FontWeight::SEMIBOLD),
        )
        .children(Series::ALL.map(|series| row(series, shown, cx)))
}

fn row(series: Series, shown: &Point, cx: &App) -> impl IntoElement + use<> {
    h_flex()
        .id(series.label())
        .justify_between()
        .gap(px(COLUMN_GAP))
        .child(series.key(cx))
        .child(
            Label::new(format::full_number(series.value(shown)))
                .id("value")
                .small_text()
                .font_weight(FontWeight::MEDIUM),
        )
}
