//! How Home looks: a header over a grid of cards.

use gpui_kit::{
    App, Context, Entity, FontWeight, IntoElement, ParentElement as _, Render, SharedString,
    Styled as _, Window,
    assets::IconName,
    component::{label::Label, v_flex},
    div,
    prelude::FluentBuilder as _,
    px, rgb, uniform_list,
};

use super::{Home, card::WebsiteCard};
use crate::{
    components::EmptyState,
    theme::{metrics::PAGE_PADDING, palette::Palette, typography::Typography as _},
};

const TITLE_SIZE: f32 = 32.;
const HEADER_GAP: f32 = 16.;
/// Between two cards.
const CARD_GAP: f32 = 12.;
/// A column is at least this wide, unless the window itself is narrower.
const MINIMUM_CARD_WIDTH: f32 = 260.;

impl Render for Home {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_empty = self.cards.is_empty();
        v_flex()
            .size_full()
            .child(self.header(cx))
            .when(is_empty, |home| home.child(no_website()))
            .when(!is_empty, |home| home.child(self.grid(window)))
    }
}

impl Home {
    fn header(&self, cx: &App) -> impl IntoElement + use<> {
        let context = if self.cards.is_empty() {
            self.server.clone()
        } else {
            SharedString::from(format!("{} · last 7 days", self.server))
        };
        v_flex()
            .flex_none()
            .pt(px(PAGE_PADDING))
            .px(px(PAGE_PADDING))
            .child(
                Label::new(context)
                    .small_text()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(Palette::of(cx).text_muted)),
            )
            .child(Label::new("Websites").display_text(TITLE_SIZE))
    }

    /// The cards, of which only the rows on screen are drawn. The padding is inside the part that
    /// scrolls, to leave room for the shadows and the focus ring.
    fn grid(&self, window: &Window) -> impl IntoElement + use<> {
        let columns = columns(window);
        let cards = self.cards.clone();
        uniform_list(
            "websites",
            cards.len().div_ceil(columns),
            move |rows, _, _| {
                cards
                    .chunks(columns)
                    .skip(rows.start)
                    .take(rows.len())
                    .map(|row| grid_row(row, columns))
                    .collect()
            },
        )
        .track_scroll(&self.scroll)
        .flex_1()
        .min_h_0()
        .pt(px(HEADER_GAP))
        .px(px(PAGE_PADDING))
    }
}

/// How many cards go side by side in `window`.
pub fn columns(window: &Window) -> usize {
    let width = window.viewport_size().width.as_f32() - 2. * PAGE_PADDING;
    let fitting = (width + CARD_GAP) / (MINIMUM_CARD_WIDTH + CARD_GAP);
    (fitting as usize).max(1)
}

/// A row of the grid and the gap under it. `columns` share its width, even in the last row.
fn grid_row(cards: &[Entity<WebsiteCard>], columns: usize) -> impl IntoElement + use<> {
    div()
        .w_full()
        .grid()
        .grid_cols(columns as u16)
        .gap(px(CARD_GAP))
        .pb(px(CARD_GAP))
        .children(
            cards
                .iter()
                .map(|card| card.clone().cached(WebsiteCard::layout())),
        )
}

fn no_website() -> impl IntoElement {
    div()
        .flex_1()
        .min_h_0()
        .p(px(PAGE_PADDING))
        .child(EmptyState::new(
            IconName::Globe,
            "No websites yet",
            "Websites are added in Umami. Once you add one, it shows up here.",
        ))
}
