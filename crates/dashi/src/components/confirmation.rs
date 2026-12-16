//! Asks before doing what cannot be undone.

use std::rc::Rc;

use gpui_kit::{
    App, AppContext as _, Context, InteractiveElement as _, IntoElement, KeyBinding, NoAction,
    ParentElement as _, Render, SharedString, StyleRefinement, Styled as _, Window,
    component::{WindowExt as _, h_flex},
    px, rgb,
};

use super::Button;
use crate::theme::palette::Palette;

const WIDTH: f32 = 420.;
const CHOICE_HEIGHT: f32 = 34.;
const CHOICE_GAP: f32 = 8.;
const KEY_CONTEXT: &str = "Confirmation";

/// Gives Enter back to the choice that has the keyboard focus: a gpui-kit dialog takes it for
/// itself and goes ahead, even from Cancel.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("enter", NoAction {}, Some(KEY_CONTEXT))]);
}

/// Opens a dialog that asks `question` and tells the `consequence`, then calls `confirm` if the
/// user chooses `action`. It starts on Cancel.
pub fn ask_to_confirm(
    question: impl Into<SharedString>,
    consequence: impl Into<SharedString>,
    action: impl Into<SharedString>,
    confirm: impl Fn(&mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let (question, consequence) = (question.into(), consequence.into());
    let choices = cx.new(|_| Choices {
        action: action.into(),
        confirm: Rc::new(confirm),
    });
    window.open_alert_dialog(cx, move |dialog, _, cx| {
        dialog
            .title(question.clone())
            .description(consequence.clone())
            .footer(choices.clone().cached(Choices::layout()))
            .centered()
            .width(px(WIDTH))
            .bg(rgb(Palette::of(cx).surface))
    });
}

/// The buttons of the dialog. A cached view, since they animate.
struct Choices {
    action: SharedString,
    confirm: Rc<dyn Fn(&mut App)>,
}

impl Choices {
    fn layout() -> StyleRefinement {
        StyleRefinement::default().w_full().h(px(CHOICE_HEIGHT))
    }
}

impl Render for Choices {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let confirm = self.confirm.clone();
        h_flex()
            .key_context(KEY_CONTEXT)
            .size_full()
            .justify_end()
            .gap(px(CHOICE_GAP))
            .child(
                Button::outline("cancel", "Cancel", cx)
                    .on_click(|_, window, cx| window.close_dialog(cx)),
            )
            .child(
                Button::destructive("confirm", self.action.clone(), cx).on_click(
                    move |_, window, cx| {
                        window.close_dialog(cx);
                        confirm(cx);
                    },
                ),
            )
    }
}
