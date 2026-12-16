//! The header of Home: where the Websites come from and how fresh they are, the menu, and what has to
//! be known about the Connection.

use gpui_kit::{
    App, AppContext as _, Entity, FontWeight, IntoElement, ParentElement as _, Pixels,
    SharedString, StyleRefinement, Styled as _, Window,
    component::{h_flex, label::Label, v_flex},
    prelude::FluentBuilder as _,
    px, rgb,
};

use super::{
    keyring_notice::{KeyringNotice, Subject},
    menu::HomeMenu,
};
use crate::{
    refresh::{Refresh, RefreshButton, UpdatedLabel},
    theme::{palette::Palette, typography::Typography as _},
};

const TITLE_SIZE: f32 = 32.;
const GAP: f32 = 12.;
/// Between two controls.
const CONTROL_GAP: f32 = 8.;
/// What the longest text of the label of the last update takes.
const UPDATED_LABEL_WIDTH: f32 = 290.;
/// Below this width of the window, that label goes under the title.
const NARROW_WINDOW: Pixels = px(640.);

pub struct Header {
    updated_label: Entity<UpdatedLabel>,
    refresh_button: Entity<RefreshButton>,
    menu: Entity<HomeMenu>,
    keyring_notices: [Entity<KeyringNotice>; Subject::ALL.len()],
}

impl Header {
    pub fn new(refresh: &Entity<Refresh>, cx: &mut App) -> Self {
        Self {
            updated_label: cx.new(|cx| UpdatedLabel::new(refresh, cx)),
            refresh_button: cx.new(|cx| RefreshButton::new(refresh.clone(), cx)),
            menu: cx.new(|_| HomeMenu),
            keyring_notices: Subject::ALL
                .map(|subject| cx.new(|cx| KeyringNotice::new(subject, cx))),
        }
    }

    /// The header, with `context` over its title.
    pub fn draw(
        &self,
        context: SharedString,
        window: &Window,
        cx: &App,
    ) -> impl IntoElement + use<> {
        let is_narrow = window.viewport_size().width < NARROW_WINDOW;
        v_flex()
            .flex_none()
            .child(
                h_flex()
                    .gap(px(GAP))
                    .child(title(context, cx).flex_1().min_w_0())
                    .child(self.controls(!is_narrow)),
            )
            .when(is_narrow, |header| {
                header.child(self.updated_label(UpdatedLabel::layout().w_full()))
            })
            .children(self.keyring_notices.clone())
    }

    fn controls(&self, has_updated_label: bool) -> impl IntoElement + use<> {
        let updated_label = UpdatedLabel::layout()
            .flex_none()
            .w(px(UPDATED_LABEL_WIDTH));
        h_flex()
            .flex_none()
            .gap(px(CONTROL_GAP))
            .when(has_updated_label, |controls| {
                controls.child(self.updated_label(updated_label))
            })
            .child(self.refresh_button.clone().cached(RefreshButton::layout()))
            .child(self.menu.clone().cached(HomeMenu::layout()))
    }

    fn updated_label(&self, layout: StyleRefinement) -> impl IntoElement + use<> {
        self.updated_label.clone().cached(layout)
    }
}

/// The title of Home, under `context`.
pub fn title(context: SharedString, cx: &App) -> gpui_kit::Div {
    v_flex()
        .flex_none()
        .child(
            Label::new(context)
                .truncate()
                .small_text()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(Palette::of(cx).text_muted)),
        )
        .child(Label::new("Websites").display_text(TITLE_SIZE))
}
