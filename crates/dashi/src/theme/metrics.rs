//! The shapes of the Spatial design: corner radii and shadows, in logical pixels.

use gpui_kit::{App, BoxShadow, Hsla, px, rgb};

use super::palette::Palette;

/// Panels and cards.
pub const RADIUS_PANEL: f32 = 14.;
/// Main buttons and messages.
pub const RADIUS_BUTTON: f32 = 12.;
/// Fields and toolbar buttons.
pub const RADIUS_CONTROL: f32 = 10.;

/// The space around the content of a page.
pub const PAGE_PADDING: f32 = 20.;

/// How dark the shadow under a resting surface is.
const RESTING_SHADOW_OPACITY: f32 = 0.05;

/// How dark the two shadows under a floating surface are: the wide one, then the close one.
const FLOATING_SHADOW_OPACITIES: [f32; 2] = [0.18, 0.1];

/// The faint shadow a panel rests on. gpui blurs twice as wide as CSS for the same number, so
/// the blurs of the design are halved.
pub fn resting_shadow(cx: &App) -> Vec<BoxShadow> {
    let ink: Hsla = rgb(Palette::of(cx).primary).into();
    vec![BoxShadow::new(px(0.), px(1.), ink.opacity(RESTING_SHADOW_OPACITY)).blur_radius(px(1.))]
}
/// The shadow of what floats above the page, such as a tooltip.
pub fn floating_shadow(cx: &App) -> Vec<BoxShadow> {
    let ink: Hsla = rgb(Palette::of(cx).primary).into();
    let [wide, close] = FLOATING_SHADOW_OPACITIES.map(|opacity| ink.opacity(opacity));
    vec![
        BoxShadow::new(px(0.), px(18.), wide).blur_radius(px(20.)),
        BoxShadow::new(px(0.), px(2.), close).blur_radius(px(3.)),
    ]
}
