//! The shapes of the Spatial design: corner radii and shadows, in logical pixels.

use gpui_kit::{App, BoxShadow, Hsla, px, rgb};

use super::palette::Palette;

/// Panels and cards.
pub const RADIUS_PANEL: f32 = 14.;
/// Main buttons and messages.
pub const RADIUS_BUTTON: f32 = 12.;
/// Fields and toolbar buttons.
pub const RADIUS_CONTROL: f32 = 10.;
/// What lies inside a control, such as the option chosen.
pub const RADIUS_SEGMENT: f32 = 8.;

/// The space around the content of a page.
pub const PAGE_PADDING: f32 = 20.;

/// How dark the shadow under a resting surface is.
const RESTING_SHADOW_OPACITY: f32 = 0.05;
/// How dark the shadow under the option chosen in a control is.
const SEGMENT_SHADOW_OPACITY: f32 = 0.12;
/// How dark the shadow under a lifted surface is.
const LIFTED_SHADOW_OPACITY: f32 = 0.3;

/// The focus ring: this wide, this far outside its element.
pub const RING_WIDTH: f32 = 2.;
pub const RING_GAP: f32 = 2.;

/// How dark the two shadows under a floating surface are: the wide one, then the close one.
const FLOATING_SHADOW_OPACITIES: [f32; 2] = [0.18, 0.1];

/// The faint shadow a panel rests on. gpui blurs twice as wide as CSS for the same number, so
/// the blurs of the design are halved.
pub fn resting_shadow(cx: &App) -> Vec<BoxShadow> {
    close_shadow(RESTING_SHADOW_OPACITY, cx)
}

/// The shadow of the option chosen in a control.
pub fn segment_shadow(cx: &App) -> Vec<BoxShadow> {
    close_shadow(SEGMENT_SHADOW_OPACITY, cx)
}

fn close_shadow(opacity: f32, cx: &App) -> Vec<BoxShadow> {
    vec![BoxShadow::new(px(0.), px(1.), shade(opacity, cx)).blur_radius(px(1.))]
}

/// The colour of a shadow that the design makes this dark.
fn shade(opacity: f32, cx: &App) -> Hsla {
    let palette = Palette::of(cx);
    let shadow: Hsla = rgb(palette.shadow).into();
    shadow.opacity(opacity * palette.shadow_strength)
}

/// The shadow of what floats above the page, such as a tooltip.
pub fn floating_shadow(cx: &App) -> Vec<BoxShadow> {
    let [wide, close] = FLOATING_SHADOW_OPACITIES.map(|opacity| shade(opacity, cx));
    vec![
        BoxShadow::new(px(0.), px(18.), wide).blur_radius(px(20.)),
        BoxShadow::new(px(0.), px(2.), close).blur_radius(px(3.)),
    ]
}

/// The shadow of a surface `lift` of the way up, from 0 at rest to 1.
pub fn lifting_shadow(lift: f32, cx: &App) -> Vec<BoxShadow> {
    let mut shadows = resting_shadow(cx);
    if lift > 0. {
        let lifted = shade(LIFTED_SHADOW_OPACITY * lift, cx);
        shadows.push(
            BoxShadow::new(px(0.), px(14.), lifted)
                .blur_radius(px(14.))
                .spread_radius(px(-16.)),
        );
    }
    shadows
}

/// The ring around an opaque element that holds the keyboard focus on the ground of the window:
/// the gap between the two is filled with that ground.
pub fn focus_ring(cx: &App) -> [BoxShadow; 2] {
    let palette = Palette::of(cx);
    let around = |color: u32, spread: f32| {
        BoxShadow::new(px(0.), px(0.), rgb(color).into()).spread_radius(px(spread))
    };
    [
        around(palette.focus_ring, RING_GAP + RING_WIDTH),
        around(palette.window, RING_GAP),
    ]
}
