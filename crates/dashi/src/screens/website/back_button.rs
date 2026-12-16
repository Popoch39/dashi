//! The way back from the page of a Website to Home.

use gpui_kit::{
    Context, IntoElement, ParentElement as _, Render, StyleRefinement, Styled as _, Window,
    assets::IconName, component::h_flex, px,
};

use super::GoBack;
use crate::components::Button;

const HEIGHT: f32 = 36.;
/// Wide enough for the button, which fits its content.
const WIDTH: f32 = 112.;

/// A cached view, since the button animates.
pub struct BackButton;

impl BackButton {
    pub fn layout() -> StyleRefinement {
        StyleRefinement::default()
            .flex_none()
            .w(px(WIDTH))
            .h(px(HEIGHT))
    }
}

impl Render for BackButton {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex().size_full().child(
            Button::outline("back", "Websites", cx)
                .icon(IconName::ChevronLeft)
                .height(HEIGHT)
                .on_click(|_, window, cx| window.dispatch_action(Box::new(GoBack), cx)),
        )
    }
}
