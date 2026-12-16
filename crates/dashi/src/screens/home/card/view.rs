//! How a card looks.

use gpui_kit::{
    AnyElement, App, Context, Div, ElementId, FontWeight, Hsla, InteractiveElement as _,
    IntoElement, ParentElement as _, Render, Role, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window,
    assets::IconName,
    component::{Icon, h_flex, label::Label, v_flex},
    div,
    prelude::FluentBuilder as _,
    px, rgb,
};

use super::{CardEvent, Figures, ReadyFigures, WebsiteCard};
use crate::{
    components::{PointerState, Sparkline, placeholder, wide_placeholder},
    theme::{
        metrics::{RADIUS_PANEL, focus_ring, lifting_shadow},
        motion::{RISE, ease_control, pulse},
        palette::Palette,
        typography::Typography as _,
    },
};

const PADDING: f32 = 16.;
const NAME_SIZE: f32 = 14.;
const VISITORS_SIZE: f32 = 28.;
const FIGURES_HEIGHT: f32 = 48.;
const FIGURES_GAP: f32 = 16.;
const CURVE_HEIGHT: f32 = 44.;
const ICON_SIZE: f32 = 14.;
/// How far a card comes up under the pointer.
const LIFT: f32 = 2.;

impl Render for WebsiteCard {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let id = ElementId::from("card");
        let pointer = PointerState::track(&id, window, cx);
        // The surface moves inside this element, which stays put: moving with it, the edge would
        // slip from under the pointer and the card would tremble.
        let card = div()
            .id(id)
            .role(Role::Button)
            .aria_label(self.name.clone())
            .aria_description(self.description.clone());
        pointer
            .attach(card)
            .test_support()
            .track_focus(&self.focus_handle)
            .on_click(cx.listener(|_, _, _, cx| cx.emit(CardEvent::Activated)))
            .size_full()
            .child(self.surface(&pointer, window, cx))
    }
}

impl WebsiteCard {
    fn surface(
        &self,
        pointer: &PointerState,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let palette = Palette::of(cx);
        let hovered = pointer.hovered(cx);
        let raised = hovered && !pointer.pressed(cx);
        let edge: Hsla = if hovered {
            rgb(palette.border_strong).into()
        } else {
            rgb(palette.border).into()
        };
        let edge = ease_control("edge", edge, window, cx);
        let lift = ease_control("lift", if raised { 1. } else { 0. }, window, cx);
        let entered = self.entrance.progress(window, cx);

        let mut shadows = lifting_shadow(lift, cx);
        if self.focus_handle.is_focused(window) && window.last_input_was_keyboard() {
            shadows.extend(focus_ring(cx));
        }
        v_flex()
            .relative()
            .top(px(RISE * (1. - entered) - LIFT * lift))
            .opacity(entered)
            .size_full()
            .justify_between()
            .p(px(PADDING))
            .rounded(px(RADIUS_PANEL))
            .border_1()
            .border_color(edge)
            .bg(rgb(palette.surface))
            .shadow(shadows)
            .child(self.identity(palette))
            .child(self.figures(window, cx))
    }

    fn identity(&self, palette: &Palette) -> impl IntoElement + use<> {
        v_flex()
            .w_full()
            .gap(px(2.))
            .child(
                Label::new(self.name.clone())
                    .truncate()
                    .body_text()
                    .text_size(px(NAME_SIZE))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .when_some(self.domain.clone(), |identity, domain| {
                identity.child(
                    Label::new(domain)
                        .truncate()
                        .small_text()
                        .text_color(rgb(palette.text_muted)),
                )
            })
    }

    fn figures(&self, window: &Window, cx: &App) -> AnyElement {
        match &self.figures {
            Figures::Loading => pulse(figures_placeholder(cx), "pulse").into_any_element(),
            Figures::Ready(figures) => figures_row()
                .opacity(figures.entrance.progress(window, cx))
                .child(visitors(figures, cx))
                .child(curve(figures, cx))
                .into_any_element(),
            Figures::Unavailable => figures_row().child(unavailable(cx)).into_any_element(),
        }
    }
}

/// A card whose Website is not known yet.
pub fn loading_card(cx: &App) -> impl IntoElement + use<> {
    let palette = Palette::of(cx);
    v_flex()
        .h(px(WebsiteCard::HEIGHT))
        .justify_between()
        .p(px(PADDING))
        .rounded(px(RADIUS_PANEL))
        .border_1()
        .border_color(rgb(palette.border))
        .bg(rgb(palette.surface))
        .child(
            v_flex()
                .gap(px(8.))
                .child(placeholder(140., 14., cx))
                .child(placeholder(100., 10., cx)),
        )
        .child(figures_placeholder(cx))
}

fn figures_row() -> Div {
    h_flex()
        .flex_none()
        .w_full()
        .h(px(FIGURES_HEIGHT))
        .items_end()
        .gap(px(FIGURES_GAP))
}

fn figures_placeholder(cx: &App) -> Div {
    figures_row()
        .child(number_placeholder(cx))
        .child(wide_placeholder(CURVE_HEIGHT, cx))
}

fn number_placeholder(cx: &App) -> impl IntoElement + use<> {
    v_flex()
        .flex_none()
        .gap(px(6.))
        .child(placeholder(72., 24., cx))
        .child(placeholder(48., 10., cx))
}

fn visitors(figures: &ReadyFigures, cx: &App) -> impl IntoElement + use<> {
    v_flex()
        .flex_none()
        .child(
            Label::new(figures.visitors.clone())
                .display_text(VISITORS_SIZE)
                .line_height(px(VISITORS_SIZE)),
        )
        .child(
            Label::new(figures.noun)
                .small_text()
                .text_color(rgb(Palette::of(cx).text_muted)),
        )
}

fn curve(figures: &ReadyFigures, cx: &App) -> impl IntoElement + use<> {
    let color = rgb(Palette::of(cx).chart_visitors);
    div()
        .flex_1()
        .min_w_0()
        .h(px(CURVE_HEIGHT))
        .child(Sparkline::new(figures.curve.clone(), color))
}

/// Muted rather than red: the Website still opens.
fn unavailable(cx: &App) -> impl IntoElement + use<> {
    let color = rgb(Palette::of(cx).text_muted);
    h_flex()
        .gap(px(6.))
        .child(
            Icon::new(IconName::TriangleAlert)
                .flex_none()
                .size(px(ICON_SIZE))
                .text_color(color),
        )
        .child(
            Label::new("Figures unavailable")
                .small_text()
                .text_color(color),
        )
}
