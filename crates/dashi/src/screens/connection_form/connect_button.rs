//! The button that submits the form.

use gpui_kit::{
    Context, IntoElement, Render, StyleRefinement, Styled as _, WeakEntity, Window, px,
};

use super::ConnectionForm;
use crate::components::Button;

/// A cached view, as its spinner turns for as long as the check runs.
pub struct ConnectButton {
    form: WeakEntity<ConnectionForm>,
    is_checking: bool,
}

impl ConnectButton {
    pub fn new(form: WeakEntity<ConnectionForm>) -> Self {
        Self {
            form,
            is_checking: false,
        }
    }

    pub fn set_checking(&mut self, is_checking: bool, cx: &mut Context<Self>) {
        if self.is_checking != is_checking {
            self.is_checking = is_checking;
            cx.notify();
        }
    }

    pub fn layout() -> StyleRefinement {
        StyleRefinement::default()
            .flex_none()
            .w_full()
            .h(px(Button::ACCENT_HEIGHT))
    }
}

impl Render for ConnectButton {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let label = if self.is_checking {
            "Connecting…"
        } else {
            "Connect"
        };
        let form = self.form.clone();
        Button::accent("connect", label, cx)
            .loading(self.is_checking)
            .on_click(move |_, _, cx| {
                form.update(cx, ConnectionForm::submit).ok();
            })
    }
}
