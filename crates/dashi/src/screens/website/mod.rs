//! The page of a Website.

pub mod failure;
mod figure;
mod figure_cell;
mod key_figures_panel;
mod top_bar;
mod traffic_panel;

use std::sync::Arc;

use gpui_kit::{
    App, AppContext as _, Context, Entity, InteractiveElement as _, IntoElement, KeyBinding,
    ParentElement as _, Render, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    component::{label::Label, v_flex},
    prelude::FluentBuilder as _,
    px, rgb,
};
use umami::{Client, Website};

use crate::theme::{metrics::PAGE_PADDING, palette::Palette, typography::Typography as _};
use key_figures_panel::KeyFiguresPanel;
use top_bar::TopBar;
use traffic_panel::TrafficPanel;

gpui_kit::actions!(website, [GoBack]);

/// The key context of the page: the one its shortcuts work in.
pub const KEY_CONTEXT: &str = "WebsitePage";

const SECTION_GAP: f32 = 16.;
const PANEL_GAP: f32 = 12.;
const NAME_SIZE: f32 = 28.;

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
    key_figures: Entity<KeyFiguresPanel>,
    traffic: Entity<TrafficPanel>,
}

impl WebsitePage {
    pub fn new(client: Arc<Client>, website: Website, cx: &mut Context<Self>) -> Self {
        Self {
            key_figures: cx.new(|cx| KeyFiguresPanel::new(client.clone(), website.id.clone(), cx)),
            traffic: cx.new(|cx| TrafficPanel::new(client, website.id, cx)),
            name: website.name.into(),
            domain: website.domain.map(SharedString::from),
            top_bar: cx.new(|_| TopBar),
        }
    }

    fn title(&self, palette: &Palette) -> impl IntoElement + use<> {
        v_flex()
            .flex_none()
            .min_w_0()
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
            .child(self.title(Palette::of(cx)))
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
