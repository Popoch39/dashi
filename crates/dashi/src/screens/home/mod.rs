//! Home: every Website the user can consult.

mod website_row;

use std::sync::Arc;

use gpui_kit::{
    Context, EventEmitter, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    component::{label::Label, v_flex},
    prelude::FluentBuilder as _,
    px, rgb,
};
use umami::{Client, Website};

use crate::theme::{
    metrics::{PAGE_PADDING, RADIUS_PANEL, resting_shadow},
    palette::Palette,
    typography::Typography as _,
};
use website_row::WebsiteRow;

const TITLE_SIZE: f32 = 32.;
const HEADER_GAP: f32 = 16.;

/// What the user asks for on Home.
pub enum HomeEvent {
    OpenWebsite(Website),
}

pub struct Home {
    /// The Server, as its users know it.
    server: SharedString,
    /// Each with the focus of its row, which outlives the screen.
    websites: Vec<(Website, FocusHandle)>,
}

impl EventEmitter<HomeEvent> for Home {}

impl Home {
    pub fn new(client: &Arc<Client>, websites: Vec<Website>, cx: &mut Context<Self>) -> Self {
        Self {
            server: client.server().host().into(),
            websites: websites
                .into_iter()
                .map(|website| (website, cx.focus_handle()))
                .collect(),
        }
    }

    fn row(&self, position: usize, cx: &mut Context<Self>) -> WebsiteRow {
        let (website, focus_handle) = &self.websites[position];
        WebsiteRow::new(website, focus_handle)
            .first(position == 0)
            .on_open(cx.listener(move |home, _, _, cx| {
                let (website, _) = &home.websites[position];
                cx.emit(HomeEvent::OpenWebsite(website.clone()));
            }))
    }

    fn header(&self, palette: &Palette) -> impl IntoElement + use<> {
        v_flex()
            .flex_none()
            .child(
                Label::new(self.server.clone())
                    .small_text()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(palette.text_muted)),
            )
            .child(Label::new("Websites").display_text(TITLE_SIZE))
    }
}

impl Render for Home {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let rows: Vec<_> = (0..self.websites.len())
            .map(|position| self.row(position, cx))
            .collect();
        v_flex()
            .id("home")
            .size_full()
            .overflow_y_scroll()
            .p(px(PAGE_PADDING))
            .gap(px(HEADER_GAP))
            .child(self.header(palette))
            .when(!self.websites.is_empty(), |home| {
                home.child(
                    v_flex()
                        .flex_none()
                        .rounded(px(RADIUS_PANEL))
                        .border_1()
                        .border_color(rgb(palette.border))
                        .bg(rgb(palette.surface))
                        .shadow(resting_shadow(cx))
                        .children(rows),
                )
            })
    }
}
