//! How the opening screen looks: Home before its Websites are there.

use gpui_kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    Role, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    component::v_flex, div, px,
};

use super::{Opening, OpeningEvent, State};
use crate::{
    components::Button,
    screens::{
        home::{HEADER_GAP, loading_cards, title},
        website::failure::Failure,
    },
    theme::metrics::PAGE_PADDING,
};

impl Render for Opening {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .p(px(PAGE_PADDING))
            .gap(px(HEADER_GAP))
            .child(title(self.host.clone(), cx))
            .child(match &self.state {
                State::Loading => loading(window, cx),
                State::Failed(failure) => Self::failed(failure, cx),
            })
    }
}

impl Opening {
    fn failed(failure: &Failure, cx: &mut Context<Self>) -> AnyElement {
        let change = Button::outline("change", "Change the connection", cx)
            .on_click(cx.listener(|_, _, _, cx| cx.emit(OpeningEvent::FormNeeded)));
        let try_again = cx.listener(|opening, _, _, cx| opening.try_again(cx));
        let message = failure.message(try_again, cx).action(change);
        div().flex_1().min_h_0().child(message).into_any_element()
    }
}

fn loading(window: &Window, cx: &App) -> AnyElement {
    div()
        .id("loading")
        .role(Role::ProgressIndicator)
        .aria_label("Loading your websites")
        .test_support()
        .flex_1()
        .min_h_0()
        .overflow_hidden()
        .child(loading_cards(window, cx))
        .into_any_element()
}
