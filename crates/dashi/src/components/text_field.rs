//! A text field under its label, with what helps to fill it in.

use gpui_kit::{
    App, Entity, FontWeight, IntoElement, ParentElement as _, RenderOnce, SharedString,
    Styled as _, Window,
    assets::IconName,
    component::{Icon, h_flex, label::Label, v_flex},
    px, rgb,
};

use super::{FieldFrame, reveal};
use crate::theme::{palette::Palette, typography::Typography as _};

/// Between the label, the field and the hints.
const GAP: f32 = 6.;
const NOTE_ICON_SIZE: f32 = 14.;

/// What has to be known about the text of a field.
#[derive(Clone)]
pub enum Note {
    Warning(SharedString),
    Error(SharedString),
}

/// Fills the width it is given. Only its frame is a cached view: the rest has no height of its own.
#[derive(IntoElement)]
pub struct TextField {
    frame: Entity<FieldFrame>,
    hints: Vec<SharedString>,
    note: Option<Note>,
}

impl TextField {
    /// The field whose text is in `frame`.
    pub fn new(frame: &Entity<FieldFrame>) -> Self {
        Self {
            frame: frame.clone(),
            hints: Vec::new(),
            note: None,
        }
    }

    /// Lines of help under the field.
    pub fn hints(mut self, hints: impl IntoIterator<Item = &'static str>) -> Self {
        self.hints = hints.into_iter().map(SharedString::from).collect();
        self
    }

    /// A line right under the field, above its hints, for as long as there is something to say.
    pub fn note(mut self, note: Option<Note>) -> Self {
        self.note = note;
        self
    }
}

impl RenderOnce for TextField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = Palette::of(cx);
        let frame = self.frame.read(cx);
        let (id, label) = (frame.id().clone(), frame.label().clone());
        let note = reveal((id.clone(), "note"), self.note, note_line, window, cx);
        let frame = self.frame.cached(FieldFrame::layout());
        v_flex()
            .w_full()
            .gap(px(GAP))
            .child(
                Label::new(label)
                    .id((id.clone(), "label"))
                    .small_text()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(palette.text_secondary)),
            )
            .child(v_flex().w_full().child(frame).children(note))
            .children(self.hints.into_iter().enumerate().map(|(number, hint)| {
                Label::new(hint)
                    .id((id.clone(), format!("hint-{number}")))
                    .small_text()
                    .text_color(rgb(palette.text_muted))
            }))
    }
}

fn note_line(note: Note, cx: &mut App) -> impl IntoElement + use<> {
    let palette = Palette::of(cx);
    let (message, color) = match note {
        Note::Warning(message) => (message, palette.warning),
        Note::Error(message) => (message, palette.error),
    };
    h_flex()
        .w_full()
        .items_start()
        .gap(px(GAP))
        .pt(px(GAP))
        .child(
            Icon::new(IconName::TriangleAlert)
                .flex_none()
                // Centred on the first line of the message.
                .mt(px(1.))
                .size(px(NOTE_ICON_SIZE))
                .text_color(rgb(color)),
        )
        .child(
            Label::new(message)
                .flex_1()
                .min_w_0()
                .small_text()
                .text_color(rgb(color)),
        )
}
