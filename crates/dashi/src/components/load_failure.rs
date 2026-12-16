//! What a panel shows in place of what it could not load: what failed, why, and a way to ask
//! again.

use gpui_kit::{
    App, FontWeight, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _,
    Window,
    assets::IconName,
    component::{Icon, label::Label, v_flex},
    div, px, rgb,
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
    action: Option<Button>,
}

impl LoadFailure {
    pub fn new(title: impl Into<SharedString>, reason: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            reason: reason.into(),
            action: None,
        }
    }

    /// The button that may help.
    pub fn action(mut self, action: Button) -> Self {
        self.action = Some(action);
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
            .children(
                self.action
                    .map(|action| div().flex_none().mt(px(BUTTON_GAP)).child(action)),
            );
        fade_in(content, "load-failure")
    }
}
