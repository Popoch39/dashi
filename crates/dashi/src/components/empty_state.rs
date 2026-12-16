//! What a place shows when it has nothing to show: why, and what to do about it.

use gpui_kit::{
    App, IntoElement, ParentElement as _, RenderOnce, SharedString, Styled as _, Window,
    assets::IconName,
    component::{Icon, label::Label, v_flex},
    div, px, rgb,
};

use crate::theme::{
    metrics::{RADIUS_PANEL, resting_shadow},
    palette::Palette,
    typography::Typography as _,
};

const MAX_WIDTH: f32 = 320.;
const ICON_BOX_SIZE: f32 = 48.;
const ICON_SIZE: f32 = 22.;
const TITLE_SIZE: f32 = 20.;

/// Centred in the space it is given.
#[derive(IntoElement)]
pub struct EmptyState {
    icon: IconName,
    title: SharedString,
    hint: SharedString,
}

impl EmptyState {
    pub fn new(
        icon: IconName,
        title: impl Into<SharedString>,
        hint: impl Into<SharedString>,
    ) -> Self {
        Self {
            icon,
            title: title.into(),
            hint: hint.into(),
        }
    }
}

impl RenderOnce for EmptyState {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        v_flex().size_full().items_center().justify_center().child(
            v_flex()
                .max_w(px(MAX_WIDTH))
                .items_center()
                .text_center()
                .gap(px(8.))
                .child(icon_box(self.icon, cx))
                .child(Label::new(self.title).mt(px(6.)).display_text(TITLE_SIZE))
                .child(
                    Label::new(self.hint)
                        .body_text()
                        .text_color(rgb(Palette::of(cx).text_muted)),
                ),
        )
    }
}

/// The icon, on a small surface of its own.
fn icon_box(icon: IconName, cx: &App) -> impl IntoElement + use<> {
    let palette = Palette::of(cx);
    div()
        .flex()
        .items_center()
        .justify_center()
        .size(px(ICON_BOX_SIZE))
        .rounded(px(RADIUS_PANEL))
        .border_1()
        .border_color(rgb(palette.border))
        .bg(rgb(palette.surface))
        .shadow(resting_shadow(cx))
        .text_color(rgb(palette.text_secondary))
        .child(Icon::new(icon).size(px(ICON_SIZE)))
}
