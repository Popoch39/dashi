//! The colours of the Spatial design, by role. No other module names a colour.

use gpui_kit::App;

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
    /// The accent, darkened to stand out on every ground.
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
};

impl Palette {
    /// The palette in force. Only the light one exists so far, but every colour is read through
    /// here at render time, so that a second one changes no caller.
    pub fn of(_: &App) -> &'static Self {
        &LIGHT
    }
}
