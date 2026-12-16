//! A text field under its label: a grey well whose edge darkens under the pointer, and which turns
//! to the surface with an accent edge and glow while it takes typing.

use gpui_kit::{
    App, BoxShadow, ElementId, Entity, Focusable as _, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window,
    assets::IconName,
    component::{
        Icon, h_flex,
        input::{Input, InputContentType, InputState},
        label::Label,
        v_flex,
    },
    div,
    prelude::FluentBuilder as _,
    px, rgb,
};

use super::{PointerState, reveal};
use crate::theme::{
    metrics::RADIUS_CONTROL,
    motion::ease_control,
    palette::Palette,
    typography::{TEXT_SIZE, Typography as _},
};

const HEIGHT: f32 = 40.;
/// Between the label, the field and the hints.
const GAP: f32 = 6.;
/// The glow around a field that takes typing: this wide, this strong.
const GLOW_WIDTH: f32 = 3.;
const GLOW_OPACITY: f32 = 0.15;
const NOTE_ICON_SIZE: f32 = 14.;

/// What has to be known about the text of a field.
#[derive(Clone)]
pub enum Note {
    Warning(SharedString),
    Error(SharedString),
}

/// Fills the width it is given. It animates, so it belongs in a cached view.
#[derive(IntoElement)]
pub struct TextField {
    id: ElementId,
    label: SharedString,
    state: Entity<InputState>,
    content_type: InputContentType,
    hints: Vec<SharedString>,
    note: Option<Note>,
    invalid: bool,
    readonly: bool,
}

impl TextField {
    /// A field that shows and edits `state`.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        content_type: InputContentType,
        state: &Entity<InputState>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            state: state.clone(),
            content_type,
            hints: Vec::new(),
            note: None,
            invalid: false,
            readonly: false,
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

    /// Marks the text as the thing to correct.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Keeps the text as it is, without any change of look.
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    /// The text being edited. A secret can be shown on demand, to check what was pasted.
    fn input(&self) -> Input {
        Input::new(&self.state)
            .aria_label(self.label.clone())
            .content_type(self.content_type)
            .readonly(self.readonly)
            .appearance(false)
            .text_size(px(TEXT_SIZE))
            .when(self.content_type == InputContentType::Password, |input| {
                input.mask_toggle()
            })
    }

    fn frame(&self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let id = &self.id;
        let pointer = PointerState::track(id, window, cx);
        let focused = self.state.read(cx).focus_handle(cx).is_focused(window);
        let target = FrameLook::target(self.invalid, focused, pointer.hovered(cx), Palette::of(cx));
        let fill = ease_control((id.clone(), "fill"), target.fill, window, cx);
        let edge = ease_control((id.clone(), "edge"), target.edge, window, cx);
        let glow = ease_control((id.clone(), "glow"), target.glow, window, cx);
        pointer
            .attach(div().id(id.clone()))
            .flex()
            .items_center()
            .w_full()
            .h(px(HEIGHT))
            .rounded(px(RADIUS_CONTROL))
            .border_1()
            .border_color(edge)
            .bg(fill)
            .when(glow > 0., |frame| frame.shadow(focus_glow(edge, glow)))
            .child(self.input())
    }
}

/// What the frame of a field eases towards.
struct FrameLook {
    fill: Hsla,
    edge: Hsla,
    /// How far in the glow is, from 0 to 1.
    glow: f32,
}

impl FrameLook {
    fn target(invalid: bool, focused: bool, hovered: bool, palette: &Palette) -> Self {
        let fill = if focused {
            palette.surface
        } else {
            palette.window
        };
        let edge = match (focused, hovered) {
            _ if invalid => palette.error,
            (true, _) => palette.accent,
            (false, true) => palette.border_strong,
            (false, false) => palette.border,
        };
        Self {
            fill: rgb(fill).into(),
            edge: rgb(edge).into(),
            glow: if focused { 1. } else { 0. },
        }
    }
}

impl RenderOnce for TextField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = Palette::of(cx);
        let frame = self.frame(window, cx);
        let note = reveal((self.id.clone(), "note"), self.note, note_line, window, cx);
        v_flex()
            .w_full()
            .gap(px(GAP))
            .child(
                Label::new(self.label)
                    .id((self.id.clone(), "label"))
                    .small_text()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(palette.text_secondary)),
            )
            .child(v_flex().w_full().child(frame).children(note))
            .children(self.hints.into_iter().enumerate().map(|(number, hint)| {
                Label::new(hint)
                    .id((self.id.clone(), format!("hint-{number}")))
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

/// The glow of a field that takes typing, `strength` of the way in, in the colour of its `edge`.
fn focus_glow(edge: Hsla, strength: f32) -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), edge.opacity(GLOW_OPACITY * strength))
            .spread_radius(px(GLOW_WIDTH)),
    ]
}
