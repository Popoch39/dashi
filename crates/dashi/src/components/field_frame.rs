//! The place of a text field where the text is: a grey well whose edge darkens under the pointer,
//! and which turns to the surface with an accent edge and glow while it takes typing.

use gpui_kit::{
    BoxShadow, Context, ElementId, Entity, Focusable as _, Hsla, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, SharedString, StyleRefinement, Styled as _, Window,
    component::input::{Input, InputContentType, InputState},
    div,
    prelude::FluentBuilder as _,
    px, rgb,
};

use super::PointerState;
use crate::theme::{
    metrics::RADIUS_CONTROL, motion::ease_control, palette::Palette, typography::TEXT_SIZE,
};

const HEIGHT: f32 = 40.;
/// The glow around a field that takes typing: this wide, this strong.
const GLOW_WIDTH: f32 = 3.;
const GLOW_OPACITY: f32 = 0.15;

/// Shows and edits a text. A cached view, as it animates and its caret blinks. A
/// [`TextField`](super::TextField) puts it under its label.
pub struct FieldFrame {
    id: ElementId,
    label: SharedString,
    state: Entity<InputState>,
    content_type: InputContentType,
    is_invalid: bool,
    is_readonly: bool,
}

impl FieldFrame {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        content_type: InputContentType,
        state: Entity<InputState>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            state,
            content_type,
            is_invalid: false,
            is_readonly: false,
        }
    }

    pub fn id(&self) -> &ElementId {
        &self.id
    }

    pub fn label(&self) -> &SharedString {
        &self.label
    }

    /// Marks the text as the thing to correct, or not.
    pub fn set_invalid(&mut self, is_invalid: bool, cx: &mut Context<Self>) {
        if self.is_invalid != is_invalid {
            self.is_invalid = is_invalid;
            cx.notify();
        }
    }

    /// Keeps the text as it is, without any change of look, or lets it change.
    pub fn set_readonly(&mut self, is_readonly: bool, cx: &mut Context<Self>) {
        if self.is_readonly != is_readonly {
            self.is_readonly = is_readonly;
            cx.notify();
        }
    }

    pub fn layout() -> StyleRefinement {
        StyleRefinement::default().w_full().h(px(HEIGHT))
    }

    /// The text being edited. A secret can be shown on demand, to check what was pasted.
    fn input(&self) -> Input {
        Input::new(&self.state)
            .aria_label(self.label.clone())
            .content_type(self.content_type)
            .readonly(self.is_readonly)
            .appearance(false)
            .text_size(px(TEXT_SIZE))
            .when(self.content_type == InputContentType::Password, |input| {
                input.mask_toggle()
            })
    }
}

impl Render for FieldFrame {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let id = &self.id;
        let pointer = PointerState::track(id, window, cx);
        let focused = self.state.read(cx).focus_handle(cx).is_focused(window);
        let hovered = pointer.hovered(cx);
        let target = Look::target(self.is_invalid, focused, hovered, Palette::of(cx));
        let fill = ease_control((id.clone(), "fill"), target.fill, window, cx);
        let edge = ease_control((id.clone(), "edge"), target.edge, window, cx);
        let glow = ease_control((id.clone(), "glow"), target.glow, window, cx);
        pointer
            .attach(div().id(id.clone()))
            .flex()
            .items_center()
            .size_full()
            .rounded(px(RADIUS_CONTROL))
            .border_1()
            .border_color(edge)
            .bg(fill)
            .when(glow > 0., |frame| frame.shadow(focus_glow(edge, glow)))
            .child(self.input())
    }
}

/// What the frame eases towards.
struct Look {
    fill: Hsla,
    edge: Hsla,
    /// How far in the glow is, from 0 to 1.
    glow: f32,
}

impl Look {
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

/// The glow of a field that takes typing, `strength` of the way in, in the colour of its `edge`.
fn focus_glow(edge: Hsla, strength: f32) -> Vec<BoxShadow> {
    vec![
        BoxShadow::new(px(0.), px(0.), edge.opacity(GLOW_OPACITY * strength))
            .spread_radius(px(GLOW_WIDTH)),
    ]
}
