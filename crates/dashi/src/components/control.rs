//! What every kind of button shares: how it answers the pointer and the keyboard.

use gpui_kit::{
    App, Div, ElementId, FocusHandle, Hsla, IntoElement, ParentElement as _, Stateful, Styled as _,
    Window, div, prelude::FluentBuilder as _, px, relative, rgb,
};

use super::PointerState;
use crate::theme::{
    metrics::{RING_GAP, RING_WIDTH},
    motion::ease_control,
    palette::Palette,
};

/// How far the fill draws back on each side under a press, as a share of the size.
const PRESS_INSET: f32 = 0.02;

/// The state of the button `id`, kept for as long as it renders.
pub(super) struct Control {
    id: ElementId,
    pointer: PointerState,
    focus_handle: FocusHandle,
}

impl Control {
    pub fn track(id: &ElementId, window: &mut Window, cx: &mut App) -> Self {
        Self {
            id: id.clone(),
            pointer: PointerState::track(id, window, cx),
            focus_handle: window
                .use_keyed_state((id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone(),
        }
    }

    pub fn focus_handle(&self) -> &FocusHandle {
        &self.focus_handle
    }

    pub fn hovered(&self, cx: &App) -> bool {
        self.pointer.hovered(cx)
    }

    /// Keeps the state in step with the pointer over `element`.
    pub fn attach(&self, element: Stateful<Div>) -> Stateful<Div> {
        self.pointer.attach(element)
    }

    /// What is under the content: the fill and the edge, which ease towards these colours, and a
    /// ring while the button holds the keyboard focus. The fill gives in under a press, unless the
    /// button takes none.
    pub fn surface(
        &self,
        fill: Hsla,
        edge: Option<Hsla>,
        radius: f32,
        takes_press: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let id = &self.id;
        let is_pressed = takes_press && self.pointer.pressed(cx);
        let fill = ease_control((id.clone(), "fill"), fill, window, cx);
        let edge = edge.map(|edge| ease_control((id.clone(), "edge"), edge, window, cx));
        let inset = if is_pressed { PRESS_INSET } else { 0. };
        let inset = ease_control((id.clone(), "press"), inset, window, cx);
        // As CSS `:focus-visible`: a click focuses the button without a ring.
        let shows_focus = self.focus_handle.is_focused(window) && window.last_input_was_keyboard();
        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(
                fill_layer(fill, inset, radius)
                    .when_some(edge, |fill, edge| fill.border_1().border_color(edge)),
            )
            .when(shows_focus, |surface| surface.child(focus_ring(radius, cx)))
    }
}

/// The fill, drawn back from the edges by `inset`, a share of the size.
fn fill_layer(fill: Hsla, inset: f32, radius: f32) -> Div {
    let inset = relative(inset);
    div()
        .absolute()
        .top(inset)
        .bottom(inset)
        .left(inset)
        .right(inset)
        .rounded(px(radius))
        .bg(fill)
}

fn focus_ring(radius: f32, cx: &App) -> impl IntoElement + use<> {
    let offset = px(-(RING_GAP + RING_WIDTH));
    div()
        .absolute()
        .top(offset)
        .bottom(offset)
        .left(offset)
        .right(offset)
        .rounded(px(radius + RING_GAP + RING_WIDTH))
        .border(px(RING_WIDTH))
        .border_color(rgb(Palette::of(cx).focus_ring))
}
