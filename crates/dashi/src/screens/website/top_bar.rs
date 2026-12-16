//! The bar above the page of a Website: the way back to Home.

use gpui_kit::{
    Context, IntoElement, ParentElement as _, Render, StyleRefinement, Styled as _, Window,
    assets::IconName, component::h_flex, px,
};

use super::GoBack;
use crate::components::Button;

const HEIGHT: f32 = 36.;

/// A cached view, since its controls animate.
pub struct TopBar;

impl TopBar {
    pub fn layout() -> StyleRefinement {
        StyleRefinement::default()
            .flex_none()
            .w_full()
            .h(px(HEIGHT))
    }
}

impl Render for TopBar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex().size_full().child(
            Button::outline("back", "Websites", cx)
                .icon(IconName::ChevronLeft)
                .height(HEIGHT)
                .on_click(|_, window, cx| window.dispatch_action(Box::new(GoBack), cx)),
        )
    }
}
