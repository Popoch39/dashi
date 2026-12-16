//! A text field under its label: a grey well whose edge darkens under the pointer, and which turns
//! to the surface with an accent edge and glow while it takes typing.

use gpui_kit::{
    App, BoxShadow, ElementId, Entity, Focusable as _, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window,
    component::{
        input::{Input, InputContentType, InputState},
        label::Label,
        v_flex,
    },
    div,
    prelude::FluentBuilder as _,
    px, rgb,
};

use super::PointerState;
use crate::theme::{
    metrics::RADIUS_CONTROL,
    motion::ease_control,
    palette::Palette,
    typography::{TEXT_SIZE, Typography as _},
};

const HEIGHT: f32 = 40.;
/// Between the label, the field and the hint.
const GAP: f32 = 6.;
/// The glow around a field that takes typing: this wide, this strong.
const GLOW_WIDTH: f32 = 3.;
const GLOW_OPACITY: f32 = 0.15;

/// Fills the width it is given. It animates, so it belongs in a cached view.
#[derive(IntoElement)]
pub struct TextField {
    id: ElementId,
    label: SharedString,
    state: Entity<InputState>,
    content_type: InputContentType,
    hint: Option<SharedString>,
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
            hint: None,
            readonly: false,
        }
    }

    /// A line of help under the field.
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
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
        let target = FrameLook::target(focused, pointer.hovered(cx), Palette::of(cx));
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
            .when(glow > 0., |frame| frame.shadow(focus_glow(glow, cx)))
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
    fn target(focused: bool, hovered: bool, palette: &Palette) -> Self {
        let (fill, edge) = match (focused, hovered) {
            (true, _) => (palette.surface, palette.accent),
            (false, true) => (palette.window, palette.border_strong),
            (false, false) => (palette.window, palette.border),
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
            .child(frame)
            .when_some(self.hint, |field, hint| {
                field.child(
                    Label::new(hint)
                        .id((self.id, "hint"))
                        .small_text()
                        .text_color(rgb(palette.text_muted)),
                )
            })
    }
}

/// The glow of a field that takes typing, `strength` of the way in.
fn focus_glow(strength: f32, cx: &App) -> Vec<BoxShadow> {
    let accent: Hsla = rgb(Palette::of(cx).accent).into();
    vec![
        BoxShadow::new(px(0.), px(0.), accent.opacity(GLOW_OPACITY * strength))
            .spread_radius(px(GLOW_WIDTH)),
    ]
}
