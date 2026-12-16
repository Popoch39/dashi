//! What holds the place of something that loads. Put what is waited for together in one
//! [`pulse`](crate::theme::motion::pulse), so that it moves as one.

use gpui_kit::{App, Div, Styled as _, div, px, rgb};

use crate::theme::palette::Palette;

const RADIUS: f32 = 6.;

/// A block of `width` by `height` logical pixels.
pub fn placeholder(width: f32, height: f32, cx: &App) -> Div {
    div()
        .flex_none()
        .w(px(width))
        .max_w_full()
        .h(px(height))
        .rounded(px(RADIUS))
        .bg(rgb(Palette::of(cx).skeleton))
}
