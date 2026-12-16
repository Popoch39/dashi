//! The colours of the Spatial design, by role, in a light and a dark palette. No other module
//! names a colour.

use gpui_kit::{
    App,
    component::{Theme, ThemeMode},
};

/// The colours of one theme, by role, as `0xRRGGBB`: read one with `rgb(palette.surface)`.
pub struct Palette {
    /// The ground of the window.
    pub window: u32,
    /// Panels, cards and fields that take typing.
    pub surface: u32,
    /// A sunken area inside a surface.
    pub well: u32,
    /// The fill of something under the pointer.
    pub hover: u32,
    pub border: u32,
    /// A line inside a surface.
    pub border_soft: u32,
    /// The edge of something under the pointer.
    pub border_strong: u32,

    pub text: u32,
    pub text_strong: u32,
    pub text_secondary: u32,
    pub text_muted: u32,
    pub placeholder: u32,

    /// Ink: the mark of the app.
    pub primary: u32,
    pub primary_hover: u32,
    pub on_primary: u32,
    /// The one call to action of a screen.
    pub accent: u32,
    pub accent_hover: u32,
    pub on_accent: u32,
    /// The accent, dark enough to stand out on every ground of the light palette.
    pub focus_ring: u32,

    /// A change for the better.
    pub good: u32,
    pub good_tint: u32,
    /// A change for the worse.
    pub bad: u32,
    pub bad_tint: u32,
    /// No change.
    pub neutral: u32,
    pub neutral_tint: u32,
    pub warning: u32,
    pub warning_tint: u32,
    pub error: u32,
    pub error_tint: u32,

    pub skeleton: u32,

    /// The series of the charts. Never used for text.
    pub chart_visitors: u32,
    pub chart_views: u32,
    pub chart_grid: u32,
    pub chart_axis: u32,

    pub segment_track: u32,
    pub segment_selected: u32,

    pub shadow: u32,
    /// How much darker shadows are than in the design, which is light: they hardly show on a dark
    /// ground.
    pub shadow_strength: f32,
    /// What dims the window under a dialog, with its opacity: `0xRRGGBBAA`.
    pub overlay: u32,
}

static LIGHT: Palette = Palette {
    window: 0xF2F3F5,
    surface: 0xFFFFFF,
    well: 0xF7F8FA,
    hover: 0xECEEF1,
    border: 0xE3E5EA,
    border_soft: 0xEDEEF1,
    border_strong: 0xB9BEC7,

    text: 0x0E0F12,
    text_strong: 0x2A2D33,
    text_secondary: 0x3D424C,
    text_muted: 0x5B606B,
    placeholder: 0x62666F,

    primary: 0x0E0F12,
    primary_hover: 0x2A2D33,
    on_primary: 0xFFFFFF,
    accent: 0xFF5A1F,
    accent_hover: 0xFF7240,
    on_accent: 0x0E0F12,
    focus_ring: 0xF04A0C,

    good: 0x1A5A31,
    good_tint: 0xD9F2E1,
    bad: 0xA61B12,
    bad_tint: 0xFDE8E7,
    neutral: 0x3D424C,
    neutral_tint: 0xF2F3F5,
    warning: 0xA8370B,
    warning_tint: 0xFFEDE5,
    error: 0xA61B12,
    error_tint: 0xFDE8E7,

    skeleton: 0xE3E5EA,

    chart_visitors: 0x3B5BDB,
    chart_views: 0xF04A0C,
    chart_grid: 0xEDEEF1,
    chart_axis: 0xE3E5EA,

    segment_track: 0xE9EBEE,
    segment_selected: 0xFFFFFF,

    shadow: 0x0E0F12,
    shadow_strength: 1.,
    overlay: 0x0000000D,
};

/// The ink of the light palette turned into the ground. Depth comes from lighter surfaces and from
/// borders more than from shadows.
static DARK: Palette = Palette {
    window: 0x0E0F12,
    surface: 0x1B1D22,
    well: 0x15171B,
    hover: 0x25282E,
    border: 0x2E3138,
    border_soft: 0x262930,
    border_strong: 0x4C515C,

    text: 0xF2F3F5,
    text_strong: 0xDCDFE4,
    text_secondary: 0xC9CDD4,
    text_muted: 0xA9AEB8,
    placeholder: 0x9AA0A8,

    primary: 0xF2F3F5,
    primary_hover: 0xD5D8DE,
    on_primary: 0x0E0F12,
    accent: 0xFF5A1F,
    accent_hover: 0xFF7240,
    on_accent: 0x0E0F12,
    focus_ring: 0xFF5A1F,

    good: 0x7FD69A,
    good_tint: 0x17301F,
    bad: 0xFF9B93,
    bad_tint: 0x3B1B19,
    neutral: 0xC9CDD4,
    neutral_tint: 0x2A2D33,
    warning: 0xFFB08A,
    warning_tint: 0x3B2217,
    error: 0xFF9B93,
    error_tint: 0x3B1B19,

    skeleton: 0x2E3138,

    chart_visitors: 0x6C87F5,
    chart_views: 0xF0561F,
    chart_grid: 0x262930,
    chart_axis: 0x2E3138,

    segment_track: 0x1B1D22,
    segment_selected: 0x2E3138,

    shadow: 0x000000,
    shadow_strength: 2.,
    overlay: 0x00000099,
};

impl Palette {
    /// The palette in force. Read it at render time: the theme can change at any time, and redraws
    /// every view, cached or not. The mode of the gpui-kit theme is what tells which one, so that
    /// its components and the rest of the app never differ.
    pub fn of(cx: &App) -> &'static Self {
        Self::of_mode(Theme::global(cx).mode)
    }

    pub(super) fn of_mode(mode: ThemeMode) -> &'static Self {
        match mode {
            ThemeMode::Light => &LIGHT,
            ThemeMode::Dark => &DARK,
        }
    }
}
