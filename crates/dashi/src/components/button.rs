//! The button of the design. Its fill eases between rest and hover and gives in under a press,
//! and a ring surrounds it while it holds the keyboard focus. gpui-kit's button, transparent over
//! the fill, keeps the focus, the keys, the spinner and the accessibility.

use gpui_kit::{
    App, ClickEvent, ElementId, FocusHandle, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window,
    assets::IconName,
    component::{
        Disableable as _, FocusableExt as _, Sizable as _,
        button::{Button as KitButton, ButtonCustomVariant, ButtonVariants as _},
    },
    div,
    prelude::FluentBuilder as _,
    px, rgb,
};

use super::PointerState;
use crate::theme::{
    metrics::RADIUS_BUTTON, motion::ease_control, palette::Palette, typography::TEXT_SIZE,
};

const HEIGHT: f32 = 44.;
/// How far the fill draws back on each side under a press, as a share of the width.
const PRESS_INSET: f32 = 0.02;
const ICON_SIZE: f32 = 16.;
/// The share of the size of a gpui-kit button its icon takes.
const KIT_ICON_SHARE: f32 = 0.75;
/// The focus ring: this wide, this far outside the button.
const RING_WIDTH: f32 = 2.;
const RING_GAP: f32 = 2.;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// The colours a button is drawn in.
struct Look {
    rest: Hsla,
    hover: Hsla,
    text: Hsla,
}

/// Fills the width it is given. It animates, so it belongs in a cached view.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    look: Look,
    loading: bool,
    on_click: Option<ClickHandler>,
}

impl Button {
    /// The call to action of a screen, which has one at most.
    pub fn accent(id: impl Into<ElementId>, label: impl Into<SharedString>, cx: &App) -> Self {
        let palette = Palette::of(cx);
        Self {
            id: id.into(),
            label: label.into(),
            look: Look {
                rest: rgb(palette.accent).into(),
                hover: rgb(palette.accent_hover).into(),
                text: rgb(palette.on_accent).into(),
            },
            loading: false,
            on_click: None,
        }
    }

    /// Shows that what the button started still runs, and takes no click meanwhile.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }

    fn kit_button(self, focus_handle: &FocusHandle, cx: &App) -> KitButton {
        let text = self.look.text;
        let transparent = text.opacity(0.);
        KitButton::new("button")
            .custom(
                ButtonCustomVariant::new(cx)
                    .foreground(text)
                    .hover_foreground(text),
            )
            .track_focus(focus_handle)
            .focus_ring(false)
            .label(self.label)
            .loading(self.loading)
            .loading_icon(IconName::LoaderCircle)
            .disabled(self.loading)
            // The size only sets the icon, as the button fills its parent.
            .with_size(px(ICON_SIZE / KIT_ICON_SHARE))
            .size_full()
            // Set here, these also hold while the button is disabled.
            .bg(transparent)
            .border_color(transparent)
            .text_color(text)
            .text_size(px(TEXT_SIZE))
            .font_weight(FontWeight::SEMIBOLD)
            .when_some(self.on_click, |button, handler| {
                button.on_click(move |event, window, cx| handler(event, window, cx))
            })
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let loading = self.loading;
        let pointer = PointerState::track(&id, window, cx);
        let focus_handle = window
            .use_keyed_state((id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        // As CSS `:focus-visible`: a click focuses the button without a ring.
        let shows_focus = focus_handle.is_focused(window) && window.last_input_was_keyboard();
        let hovered = pointer.hovered(cx) && !loading;
        let pressed = pointer.pressed(cx) && !loading;

        let fill = if hovered {
            self.look.hover
        } else {
            self.look.rest
        };
        let fill = ease_control((id.clone(), "fill"), fill, window, cx);
        let inset = if pressed { PRESS_INSET } else { 0. };
        let inset = ease_control((id.clone(), "press"), inset, window, cx);

        pointer
            .attach(div().id(id))
            .relative()
            .flex_none()
            .w_full()
            .h(px(HEIGHT))
            .child(fill_layer(fill, inset))
            .when(shows_focus, |button| button.child(focus_ring(cx)))
            .child(self.kit_button(&focus_handle, cx))
    }
}

/// The fill of the button, drawn back from its edges by `inset`, a share of its size.
fn fill_layer(fill: Hsla, inset: f32) -> impl IntoElement {
    let inset = gpui_kit::relative(inset);
    div()
        .absolute()
        .top(inset)
        .bottom(inset)
        .left(inset)
        .right(inset)
        .rounded(px(RADIUS_BUTTON))
        .bg(fill)
}

fn focus_ring(cx: &App) -> impl IntoElement {
    let offset = px(-(RING_GAP + RING_WIDTH));
    div()
        .absolute()
        .top(offset)
        .bottom(offset)
        .left(offset)
        .right(offset)
        .rounded(px(RADIUS_BUTTON + RING_GAP + RING_WIDTH))
        .border(px(RING_WIDTH))
        .border_color(rgb(Palette::of(cx).focus_ring))
}
