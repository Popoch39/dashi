//! The button of the design. Its fill and edge ease between rest and hover, it gives in under a
//! press, and a ring surrounds it while it holds the keyboard focus. gpui-kit's button, transparent over
//! the fill, keeps the focus, the keys, the spinner and the accessibility.

use gpui_kit::{
    App, ClickEvent, Div, ElementId, FocusHandle, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, ParentElement as _, RenderOnce, SharedString, Styled, Window,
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
    metrics::{RADIUS_BUTTON, RADIUS_CONTROL, RING_GAP, RING_WIDTH},
    motion::ease_control,
    palette::Palette,
    typography::TEXT_SIZE,
};

const ACCENT_HEIGHT: f32 = 44.;
const OUTLINE_HEIGHT: f32 = 34.;
/// The space on each side of the content, and the one before a leading icon.
const PADDING: f32 = 12.;
const ICON_PADDING: f32 = 8.;
/// How far the fill draws back on each side under a press, as a share of the width.
pub(super) const PRESS_INSET: f32 = 0.02;
const ICON_SIZE: f32 = 16.;
/// The share of the size of a gpui-kit button its icon takes.
const KIT_ICON_SHARE: f32 = 0.75;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A colour at rest and under the pointer.
struct Shades {
    rest: Hsla,
    hover: Hsla,
}

/// What tells one kind of button from another.
struct Look {
    fill: Shades,
    edge: Option<Shades>,
    text: Hsla,
    weight: FontWeight,
    height: f32,
    radius: f32,
    /// Whether it fills the width it is given, rather than fitting its content.
    fills_width: bool,
}

/// It animates, so it belongs in a cached view.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    icon: Option<IconName>,
    look: Look,
    loading: bool,
    on_click: Option<ClickHandler>,
}

impl Button {
    /// The call to action of a screen, which has one at most. It fills the width it is given.
    pub fn accent(id: impl Into<ElementId>, label: impl Into<SharedString>, cx: &App) -> Self {
        let palette = Palette::of(cx);
        let look = Look {
            fill: Shades {
                rest: rgb(palette.accent).into(),
                hover: rgb(palette.accent_hover).into(),
            },
            edge: None,
            text: rgb(palette.on_accent).into(),
            weight: FontWeight::SEMIBOLD,
            height: ACCENT_HEIGHT,
            radius: RADIUS_BUTTON,
            fills_width: true,
        };
        Self::new(id, label, look)
    }

    /// A secondary action, as wide as its content.
    pub fn outline(id: impl Into<ElementId>, label: impl Into<SharedString>, cx: &App) -> Self {
        let palette = Palette::of(cx);
        let look = Look {
            fill: Shades {
                rest: rgb(palette.surface).into(),
                hover: rgb(palette.surface).into(),
            },
            edge: Some(Shades {
                rest: rgb(palette.border).into(),
                hover: rgb(palette.border_strong).into(),
            }),
            text: rgb(palette.text).into(),
            weight: FontWeight::MEDIUM,
            height: OUTLINE_HEIGHT,
            radius: RADIUS_CONTROL,
            fills_width: false,
        };
        Self::new(id, label, look)
    }

    /// Goes ahead with what cannot be undone, as wide as its content.
    pub fn destructive(id: impl Into<ElementId>, label: impl Into<SharedString>, cx: &App) -> Self {
        let palette = Palette::of(cx);
        let mut button = Self::outline(id, label, cx);
        let tint = rgb(palette.error_tint).into();
        button.look.fill = Shades {
            rest: tint,
            hover: tint,
        };
        button.look.edge = Some(Shades {
            rest: tint,
            hover: rgb(palette.error).into(),
        });
        button.look.text = rgb(palette.error).into();
        button
    }

    fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, look: Look) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            look,
            loading: false,
            on_click: None,
        }
    }

    /// An icon before the label.
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// How tall it is, in logical pixels, when its kind does not suit its place.
    pub fn height(mut self, height: f32) -> Self {
        self.look.height = height;
        self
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
        let leading = if self.icon.is_some() {
            ICON_PADDING
        } else {
            PADDING
        };
        KitButton::new("button")
            .custom(
                ButtonCustomVariant::new(cx)
                    .foreground(text)
                    .hover_foreground(text),
            )
            .track_focus(focus_handle)
            .focus_ring(false)
            .label(self.label)
            .when_some(self.icon, KitButton::icon)
            .loading(self.loading)
            .loading_icon(IconName::LoaderCircle)
            .disabled(self.loading)
            // The size only sets the icon, as the button fills its parent.
            .with_size(px(ICON_SIZE / KIT_ICON_SHARE))
            .size_full()
            .pl(px(leading))
            .pr(px(PADDING))
            // Set here, these also hold while the button is disabled.
            .bg(transparent)
            .border_color(transparent)
            .text_color(text)
            .text_size(px(TEXT_SIZE))
            .font_weight(self.look.weight)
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

        let target = |shades: &Shades| if hovered { shades.hover } else { shades.rest };
        let fill = ease_control((id.clone(), "fill"), target(&self.look.fill), window, cx);
        let edge = self.look.edge.as_ref().map(target);
        let edge = edge.map(|edge| ease_control((id.clone(), "edge"), edge, window, cx));
        let inset = if pressed { PRESS_INSET } else { 0. };
        let inset = ease_control((id.clone(), "press"), inset, window, cx);

        let radius = self.look.radius;
        let fill = fill_layer(fill, inset, radius)
            .when_some(edge, |fill, edge| fill.border_1().border_color(edge));

        pointer
            .attach(div().id(id))
            .relative()
            .flex_none()
            .when(self.look.fills_width, Styled::w_full)
            .h(px(self.look.height))
            .child(fill)
            .when(shows_focus, |button| button.child(focus_ring(radius, cx)))
            .child(self.kit_button(&focus_handle, cx))
    }
}

/// The fill of the button, drawn back from its edges by `inset`, a share of its size.
pub(super) fn fill_layer(fill: Hsla, inset: f32, radius: f32) -> Div {
    let inset = gpui_kit::relative(inset);
    div()
        .absolute()
        .top(inset)
        .bottom(inset)
        .left(inset)
        .right(inset)
        .rounded(px(radius))
        .bg(fill)
}

pub(super) fn focus_ring(radius: f32, cx: &App) -> impl IntoElement {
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
