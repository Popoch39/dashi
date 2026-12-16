//! The gpui-kit theme of the app: its components drawn in the palette, the type and the radii of
//! the Spatial design.

use std::rc::Rc;

use gpui_kit::{
    App, SharedString,
    component::{Theme, ThemeConfig, ThemeMode},
};

use super::{
    fonts::{self, TEXT_FAMILY},
    metrics::{RADIUS_CONTROL, RADIUS_PANEL},
    motion::{CONTROL, EASE, QUICK, SLOW},
    palette::Palette,
    typography::TEXT_SIZE,
};

/// How strongly selected text is tinted with the accent, as the alpha byte of a colour: 20%.
const SELECTION_ALPHA: u32 = 0x33;

/// Registers the embedded fonts and dresses gpui-kit in the Spatial design. Call it right after
/// `gpui_kit::init`, which installs the theme this one replaces.
///
/// # Errors
///
/// When the fonts cannot be read.
pub fn install(cx: &mut App) -> anyhow::Result<()> {
    fonts::register(cx)?;
    let light = Rc::new(config(Palette::of(cx)));
    Theme::update(cx, |theme| {
        theme.light_theme = light;
        theme.motion.duration_fast = QUICK;
        theme.motion.duration_normal = CONTROL;
        theme.motion.duration_slow = SLOW;
        theme.motion.easing_enter = EASE;
        theme.motion.easing_exit = EASE;
        theme.motion.easing_move = EASE;
    });
    // Loads the theme just registered. A theme edited in place would not survive the next change
    // of mode.
    Theme::change(ThemeMode::Light, None, cx);
    Ok(())
}

/// The colour slots gpui-kit components read, pointed at `palette`. gpui-kit's "accent" is the
/// fill of a hovered item, not a brand colour: the accent of the design is its "primary".
fn config(palette: &Palette) -> ThemeConfig {
    let color = |color: u32| Some(SharedString::from(format!("#{color:06x}")));
    let mut config = ThemeConfig::default();
    config.name = "Dashi light".into();
    config.mode = ThemeMode::Light;
    config.font_family = Some(TEXT_FAMILY.into());
    config.font_size = Some(TEXT_SIZE);
    config.radius = Some(RADIUS_CONTROL as usize);
    config.radius_lg = Some(RADIUS_PANEL as usize);

    let colors = &mut config.colors;
    colors.background = color(palette.window);
    colors.foreground = color(palette.text);
    colors.muted = color(palette.window);
    colors.muted_foreground = color(palette.text_muted);
    colors.border = color(palette.border);
    colors.input = color(palette.border);
    colors.caret = color(palette.text);
    colors.ring = color(palette.focus_ring);
    colors.selection = Some(format!("#{:06x}{SELECTION_ALPHA:02x}", palette.accent).into());
    colors.skeleton = color(palette.skeleton);
    colors.popover = color(palette.surface);
    colors.popover_foreground = color(palette.text);
    colors.accent = color(palette.hover);
    colors.accent_foreground = color(palette.text);
    colors.primary = color(palette.accent);
    colors.primary_hover = color(palette.accent_hover);
    colors.primary_active = color(palette.accent_hover);
    colors.primary_foreground = color(palette.on_accent);
    colors.danger = color(palette.error);
    colors.warning = color(palette.warning);
    config
}
