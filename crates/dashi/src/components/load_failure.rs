//! What a panel shows in place of what it could not load: what failed, why, and a way to ask
//! again.

use gpui_kit::{
    App, FontWeight, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _,
    Window,
    assets::IconName,
    component::{Icon, h_flex, label::Label, v_flex},
    prelude::FluentBuilder as _,
    px, rgb,
};

use super::Button;
use crate::theme::{motion::fade_in, palette::Palette, typography::Typography as _};

const ICON_SIZE: f32 = 20.;
const GAP: f32 = 2.;
const BUTTON_GAP: f32 = 8.;

/// Fills the panel, its content in the middle.
#[derive(IntoElement)]
pub struct LoadFailure {
    title: SharedString,
    reason: SharedString,
    actions: Vec<Button>,
}

impl LoadFailure {
    pub fn new(title: impl Into<SharedString>, reason: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            reason: reason.into(),
            actions: Vec::new(),
        }
    }

    /// A button that may help, after the ones before it.
    pub fn action(mut self, action: Button) -> Self {
        self.actions.push(action);
        self
    }
}

impl RenderOnce for LoadFailure {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = Palette::of(cx);
        let content = v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .text_center()
            .gap(px(GAP))
            .child(
                Icon::new(IconName::TriangleAlert)
                    .flex_none()
                    .size(px(ICON_SIZE))
                    .text_color(rgb(palette.error)),
            )
            .child(
                Label::new(self.title)
                    .body_text()
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(
                Label::new(self.reason)
                    .small_text()
                    .text_color(rgb(palette.text_muted)),
            )
            .when(!self.actions.is_empty(), |content| {
                let actions = h_flex()
                    .flex_none()
                    .flex_wrap()
                    .justify_center()
                    .gap(px(BUTTON_GAP))
                    .mt(px(BUTTON_GAP))
                    .children(self.actions);
                content.child(actions)
            });
        fade_in(content, "load-failure")
    }
}
