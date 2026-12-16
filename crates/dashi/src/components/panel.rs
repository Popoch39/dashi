//! The surface the parts of a page rest on.

use gpui_kit::{App, Div, Styled as _, component::v_flex, px, rgb};

use crate::theme::{
    metrics::{RADIUS_PANEL, resting_shadow},
    palette::Palette,
};

const BORDER: f32 = 1.;
const PADDING_X: f32 = 20.;
const PADDING_Y: f32 = 18.;
/// How far the content is from the sides of a panel, and from its top and bottom.
pub const PANEL_INSET_X: f32 = BORDER + PADDING_X;
pub const PANEL_INSET_Y: f32 = BORDER + PADDING_Y;
/// How much taller than its content a panel is.
pub const PANEL_FRAME_HEIGHT: f32 = 2. * PANEL_INSET_Y;

/// A panel that fills its place.
pub fn panel(cx: &App) -> Div {
    let palette = Palette::of(cx);
    v_flex()
        .size_full()
        .px(px(PADDING_X))
        .py(px(PADDING_Y))
        .rounded(px(RADIUS_PANEL))
        .border(px(BORDER))
        .border_color(rgb(palette.border))
        .bg(rgb(palette.surface))
        .shadow(resting_shadow(cx))
}
