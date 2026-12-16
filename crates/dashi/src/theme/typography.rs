//! The type of the Spatial design: Inter for text, the default of the window, and Space Grotesk
//! for titles and numbers.

use gpui_kit::{FontWeight, Styled, px, relative};

use super::fonts::DISPLAY_FAMILY;

/// Body text, in pixels.
pub const TEXT_SIZE: f32 = 13.;
/// Labels, hints and secondary lines, in pixels.
const SMALL_TEXT_SIZE: f32 = 12.;
/// The axes of a chart, in pixels.
const AXIS_TEXT_SIZE: f32 = 11.;

/// The sizes of the design, each with its line height. A gpui-kit `Label` has a line height of its
/// own, meant for body text only: set one of these on every label.
pub trait Typography: Styled + Sized {
    /// A title or a number, in Space Grotesk, `size` pixels high.
    fn display_text(self, size: f32) -> Self {
        self.font_family(DISPLAY_FAMILY)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(size))
            .line_height(relative(1.2))
    }

    fn body_text(self) -> Self {
        self.text_size(px(TEXT_SIZE)).line_height(relative(1.5))
    }

    /// A label, a hint or a secondary line.
    fn small_text(self) -> Self {
        self.text_size(px(SMALL_TEXT_SIZE))
            .line_height(relative(1.4))
    }

    /// A value or a date along the axis of a chart, 16 pixels high.
    fn axis_text(self) -> Self {
        self.text_size(px(AXIS_TEXT_SIZE)).line_height(px(16.))
    }
}

impl<E: Styled> Typography for E {}
