//! A choice between a few options side by side, one of which always holds. A pill slides under the
//! one chosen.

use std::rc::Rc;

use gpui_kit::{
    App, Axis, Div, ElementId, FocusHandle, FontWeight, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, SharedString, StatefulInteractiveElement as _, Styled as _,
    Window,
    base::{Radio, RadioGroup},
    component::label::Label,
    div,
    prelude::FluentBuilder as _,
    px, rgb,
};

use super::PointerState;
use crate::theme::{
    metrics::{RADIUS_CONTROL, RADIUS_SEGMENT, RING_WIDTH, segment_shadow},
    motion::{ease_control, ease_slide},
    palette::Palette,
    typography::Typography as _,
};

const OPTION_HEIGHT: f32 = 28.;
/// Around the options.
const PADDING: f32 = 3.;

type ChangeHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// One stop of the Tab key, where the arrows change the choice. It animates, so it belongs in a
/// cached view.
#[derive(IntoElement)]
pub struct Segmented {
    id: ElementId,
    label: SharedString,
    options: Vec<SharedString>,
    chosen: usize,
    option_width: f32,
    on_change: ChangeHandler,
}

impl Segmented {
    pub const HEIGHT: f32 = OPTION_HEIGHT + 2. * PADDING;

    /// The `options`, each `option_width` logical pixels wide, where the one number `chosen`
    /// holds. `label` says what they are, for who does not see them. `on_change` is given the
    /// number of the one asked for instead.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        options: impl IntoIterator<Item = impl Into<SharedString>>,
        chosen: usize,
        option_width: f32,
        on_change: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            options: options.into_iter().map(Into::into).collect(),
            chosen,
            option_width,
            on_change: Rc::new(on_change),
        }
    }

    /// How wide one of `count` options is.
    pub const fn width(count: usize, option_width: f32) -> f32 {
        count as f32 * option_width + 2. * PADDING
    }

    /// The keyboard focus of each option.
    fn focus_handles(&self, window: &mut Window, cx: &mut App) -> Vec<FocusHandle> {
        let count = self.options.len();
        window
            .use_keyed_state((self.id.clone(), "focus"), cx, |_, cx| {
                (0..count).map(|_| cx.focus_handle()).collect::<Vec<_>>()
            })
            .read(cx)
            .clone()
    }

    /// What marks the option chosen. The keyboard focus is always on that one, so the ring is
    /// here and slides along.
    fn pill(&self, shows_focus: bool, window: &mut Window, cx: &mut App) -> Div {
        let place = self.chosen as f32 * self.option_width;
        let place = ease_slide((self.id.clone(), "pill"), place, window, cx);
        let palette = Palette::of(cx);
        div()
            .absolute()
            .top(px(PADDING))
            .left(px(PADDING + place))
            .w(px(self.option_width))
            .h(px(OPTION_HEIGHT))
            .rounded(px(RADIUS_SEGMENT))
            .bg(rgb(palette.segment_selected))
            .shadow(segment_shadow(cx))
            .when(shows_focus, |pill| {
                pill.border(px(RING_WIDTH))
                    .border_color(rgb(palette.focus_ring))
            })
    }

    fn option(
        &self,
        number: usize,
        focus_handle: &FocusHandle,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let id = ElementId::from((self.id.clone(), number.to_string()));
        let pointer = PointerState::track(&id, window, cx);
        let is_chosen = number == self.chosen;
        let palette = Palette::of(cx);
        let color: Hsla = if is_chosen || pointer.hovered(cx) {
            rgb(palette.text).into()
        } else {
            rgb(palette.text_secondary).into()
        };
        let color = ease_control((id.clone(), "text"), color, window, cx);
        let label = self.options[number].clone();
        let on_change = self.on_change.clone();
        let radio = Radio::new("option")
            .checked(is_chosen)
            .accessibility_label(label.clone())
            .set_position(number + 1, self.options.len())
            .track_focus(focus_handle)
            .on_change(move |_, _, window, cx| on_change(number, window, cx))
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                Label::new(label)
                    .small_text()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(color),
            );
        pointer
            .attach(div().id(id))
            .w(px(self.option_width))
            .h(px(OPTION_HEIGHT))
            .child(radio)
    }
}

impl RenderOnce for Segmented {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus_handles = self.focus_handles(window, cx);
        let is_focused = focus_handles.iter().any(|handle| handle.is_focused(window));
        // As CSS `:focus-visible`: a click focuses an option without a ring.
        let pill = self.pill(is_focused && window.last_input_was_keyboard(), window, cx);
        let options: Vec<_> = focus_handles
            .iter()
            .enumerate()
            .map(|(number, handle)| self.option(number, handle, window, cx))
            .collect();
        RadioGroup::new(self.id)
            .axis(Axis::Horizontal)
            .aria_label(self.label)
            .relative()
            .flex()
            .flex_none()
            .p(px(PADDING))
            .rounded(px(RADIUS_CONTROL))
            .bg(rgb(Palette::of(cx).segment_track))
            .child(pill)
            .children(options)
    }
}
