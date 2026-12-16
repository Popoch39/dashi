//! The page of a Website.

mod back_button;
pub mod failure;
mod figure;
mod figure_cell;
mod key_figures_panel;
mod panel_state;
mod period_choice;
mod period_switch;
mod traffic_panel;

use std::sync::Arc;

use gpui_kit::{
    App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, KeyBinding,
    ParentElement as _, Render, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    component::{h_flex, label::Label, v_flex},
    prelude::FluentBuilder as _,
    px, rgb,
};
use umami::{Client, Website};

use crate::{
    refresh::{Refresh, RefreshButton, UpdatedLabel},
    theme::{metrics::PAGE_PADDING, palette::Palette, typography::Typography as _},
};
use back_button::BackButton;
use key_figures_panel::KeyFiguresPanel;
use period_choice::PeriodChoice;
use period_switch::PeriodSwitch;
use traffic_panel::TrafficPanel;

gpui_kit::actions!(website, [GoBack]);

/// The key context of the page: the one its shortcuts work in.
pub const KEY_CONTEXT: &str = "WebsitePage";

const SECTION_GAP: f32 = 16.;
const PANEL_GAP: f32 = 12.;
/// Between the controls of the bar.
const BAR_GAP: f32 = 8.;
const NAME_SIZE: f32 = 28.;
/// What the title keeps beside the switch of the Period, which goes under it otherwise.
const TITLE_MINIMUM_WIDTH: f32 = 180.;

/// Binds the shortcuts of the page.
pub fn bind_keys(cx: &mut App) {
    let keys: &[&str] = if cfg!(target_os = "macos") {
        &["escape", "alt-left", "cmd-["]
    } else {
        &["escape", "alt-left"]
    };
    cx.bind_keys(
        keys.iter()
            .map(|key| KeyBinding::new(key, GoBack, Some(KEY_CONTEXT))),
    );
}

pub struct WebsitePage {
    name: SharedString,
    domain: Option<SharedString>,
    refresh: Entity<Refresh>,
    back_button: Entity<BackButton>,
    updated_label: Entity<UpdatedLabel>,
    refresh_button: Entity<RefreshButton>,
    period_switch: Entity<PeriodSwitch>,
    key_figures: Entity<KeyFiguresPanel>,
    traffic: Entity<TrafficPanel>,
}

impl WebsitePage {
    pub fn new(
        client: Arc<Client>,
        website: Website,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let chosen = cx.new(|_| PeriodChoice::default());
        let refresh = Refresh::new(window, cx);
        Self {
            key_figures: cx.new(|cx| {
                let (client, id) = (client.clone(), website.id.clone());
                KeyFiguresPanel::new(client, id, chosen.clone(), refresh.clone(), cx)
            }),
            traffic: cx.new(|cx| {
                TrafficPanel::new(client, website.id, chosen.clone(), refresh.clone(), cx)
            }),
            updated_label: cx.new(|cx| UpdatedLabel::new(&refresh, cx)),
            refresh_button: cx.new(|cx| RefreshButton::new(refresh.clone(), cx)),
            refresh,
            name: website.name.into(),
            domain: website.domain.map(SharedString::from),
            back_button: cx.new(|_| BackButton),
            period_switch: cx.new(|cx| PeriodSwitch::new(chosen, cx)),
        }
    }

    /// When the page refreshes.
    pub fn refresh(&self) -> &Entity<Refresh> {
        &self.refresh
    }

    /// The way back to Home, then how fresh the page is.
    fn bar(&self) -> impl IntoElement + use<> {
        let updated_label = UpdatedLabel::layout().flex_1().min_w_0();
        h_flex()
            .flex_none()
            .gap(px(BAR_GAP))
            .child(self.back_button.clone().cached(BackButton::layout()))
            .child(self.updated_label.clone().cached(updated_label))
            .child(self.refresh_button.clone().cached(RefreshButton::layout()))
    }

    /// The title, with the switch of the Period beside it, or under it in a narrow window.
    fn header(&self, palette: &Palette) -> impl IntoElement + use<> {
        h_flex()
            .flex_none()
            .flex_wrap()
            .items_end()
            .gap(px(SECTION_GAP))
            .child(self.title(palette))
            .child(self.period_switch.clone().cached(PeriodSwitch::layout()))
    }

    fn title(&self, palette: &Palette) -> impl IntoElement + use<> {
        v_flex()
            .flex_1()
            .min_w(px(TITLE_MINIMUM_WIDTH))
            .child(
                Label::new(self.name.clone())
                    .truncate()
                    .display_text(NAME_SIZE),
            )
            .when_some(self.domain.clone(), |title, domain| {
                title.child(
                    Label::new(domain)
                        .truncate()
                        .small_text()
                        .text_color(rgb(palette.text_muted)),
                )
            })
    }
}

impl Render for WebsitePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .id("website")
            .size_full()
            .overflow_y_scroll()
            .p(px(PAGE_PADDING))
            .gap(px(SECTION_GAP))
            .child(self.bar())
            .child(self.header(Palette::of(cx)))
            .child(
                v_flex()
                    .flex_none()
                    .gap(px(PANEL_GAP))
                    .child(
                        self.key_figures
                            .clone()
                            .cached(KeyFiguresPanel::layout(window)),
                    )
                    .child(self.traffic.clone().cached(TrafficPanel::layout())),
            )
    }
}
