//! What the pointer reads on the chart: the date and the values of the nearest point.

use gpui_kit::{
    App, AvailableSpace, Bounds, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Role, Size, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, anchored,
    component::{h_flex, label::Label, v_flex},
    point, px, rgb, size,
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

/// Between the tooltip and what it leaves in sight.
const GAP: f32 = 12.;
/// Between the tooltip and the edges of the window, at least.
const WINDOW_MARGIN: f32 = 8.;
const MINIMUM_WIDTH: f32 = 150.;
const PADDING_X: f32 = 12.;
const PADDING_Y: f32 = 10.;
const ROW_GAP: f32 = 4.;
const COLUMN_GAP: f32 = 16.;

/// The tooltip of `shown`. It covers nothing of what has to stay `in_sight`, the pointer included,
/// on the side where the `chart` has the most room, and stays inside the window. All are in the
/// coordinates of the window.
pub fn tooltip(
    shown: &Point,
    pointer: gpui_kit::Point<Pixels>,
    in_sight: Bounds<Pixels>,
    chart: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    // Laid out a first time to know how much room it takes.
    let room = size(AvailableSpace::MaxContent, AvailableSpace::MaxContent);
    let size = card(shown, cx)
        .into_any_element()
        .layout_as_root(room, window, cx);
    let place = place(size, pointer, in_sight, chart, window.viewport_size());
    anchored().position(place).child(card(shown, cx))
}

/// Where a tooltip of this `size` has its top left corner: beside what is `in_sight`, on the other
/// side when it would leave the window, else below or above. In a window too small for any of these,
/// it stays inside.
fn place(
    size: Size<Pixels>,
    pointer: gpui_kit::Point<Pixels>,
    in_sight: Bounds<Pixels>,
    chart: Bounds<Pixels>,
    window: Size<Pixels>,
) -> gpui_kit::Point<Pixels> {
    let (gap, margin) = (px(GAP), px(WINDOW_MARGIN));
    let keep_inside = |place: gpui_kit::Point<Pixels>| {
        point(
            place.x.min(window.width - margin - size.width).max(margin),
            place
                .y
                .min(window.height - margin - size.height)
                .max(margin),
        )
    };
    let middle = chart.center();
    let (right, left) = (in_sight.right() + gap, in_sight.left() - gap - size.width);
    let sides = if pointer.x < middle.x {
        [right, left]
    } else {
        [left, right]
    };
    let height = if pointer.y < middle.y {
        pointer.y + gap
    } else {
        pointer.y - gap - size.height
    };
    let (below, above) = (in_sight.bottom() + gap, in_sight.top() - gap - size.height);
    let centered = pointer.x - size.width / 2.;
    let beside = sides.map(|side| point(side, keep_inside(point(side, height)).y));
    let around = [below, above].map(|side| point(keep_inside(point(centered, side)).x, side));
    beside
        .into_iter()
        .chain(around)
        .find(|place| keep_inside(*place) == *place)
        .unwrap_or_else(|| keep_inside(beside[0]))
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
