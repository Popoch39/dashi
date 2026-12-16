//! The page of a Website.

pub mod failure;
mod figure;
mod figure_cell;
mod key_figures_panel;
mod period_choice;
mod period_switch;
mod top_bar;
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

use crate::theme::{metrics::PAGE_PADDING, palette::Palette, typography::Typography as _};
use key_figures_panel::KeyFiguresPanel;
use period_choice::PeriodChoice;
use period_switch::PeriodSwitch;
use top_bar::TopBar;
use traffic_panel::TrafficPanel;

gpui_kit::actions!(website, [GoBack]);

/// The key context of the page: the one its shortcuts work in.
pub const KEY_CONTEXT: &str = "WebsitePage";

const SECTION_GAP: f32 = 16.;
const PANEL_GAP: f32 = 12.;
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
    top_bar: Entity<TopBar>,
    period_switch: Entity<PeriodSwitch>,
    key_figures: Entity<KeyFiguresPanel>,
    traffic: Entity<TrafficPanel>,
}

impl WebsitePage {
    pub fn new(client: Arc<Client>, website: Website, cx: &mut Context<Self>) -> Self {
        let chosen = cx.new(|_| PeriodChoice::default());
        Self {
            key_figures: cx.new(|cx| {
                KeyFiguresPanel::new(client.clone(), website.id.clone(), chosen.clone(), cx)
            }),
            traffic: cx.new(|cx| TrafficPanel::new(client, website.id, chosen.clone(), cx)),
            name: website.name.into(),
            domain: website.domain.map(SharedString::from),
            top_bar: cx.new(|_| TopBar),
            period_switch: cx.new(|cx| PeriodSwitch::new(chosen, cx)),
        }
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
            .child(self.top_bar.clone().cached(TopBar::layout()))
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
