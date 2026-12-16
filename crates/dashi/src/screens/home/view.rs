//! How Home looks: a header over a grid of cards.

use gpui_kit::{
    App, Context, Div, IntoElement, ParentElement as _, Render, SharedString, Styled as _, Window,
    assets::IconName, component::v_flex, div, prelude::FluentBuilder as _, px, uniform_list,
};

use super::{
    Home,
    card::{WebsiteCard, loading_card},
};
use crate::{
    components::EmptyState,
    theme::{metrics::PAGE_PADDING, motion::pulse},
};

/// Between the header and the cards.
pub const HEADER_GAP: f32 = 16.;
/// Between two cards.
const CARD_GAP: f32 = 12.;
/// A column is at least this wide, unless the window itself is narrower.
const MINIMUM_CARD_WIDTH: f32 = 260.;
/// How many rows of cards are expected, before the Websites are known.
const LOADING_ROWS: usize = 2;

impl Render for Home {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_empty = self.cards.is_empty();
        v_flex()
            .size_full()
            .child(self.header(window, cx))
            .when(is_empty, |home| home.child(no_website()))
            .when(!is_empty, |home| home.child(self.grid(window)))
    }
}

impl Home {
    fn header(&self, window: &Window, cx: &App) -> impl IntoElement + use<> {
        let context = if self.cards.is_empty() {
            self.server.clone()
        } else {
            SharedString::from(format!("{} · last 7 days", self.server))
        };
        div()
            .flex_none()
            .pt(px(PAGE_PADDING))
            .px(px(PAGE_PADDING))
            .child(self.header.draw(context, window, cx))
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
                    .map(|row| {
                        let cards = row.iter().map(|card| {
                            let card = card.clone();
                            card.cached(WebsiteCard::layout())
                        });
                        grid_row(cards, columns)
                    })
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
fn grid_row(cards: impl Iterator<Item = impl IntoElement>, columns: usize) -> Div {
    div()
        .w_full()
        .grid()
        .grid_cols(columns as u16)
        .gap(px(CARD_GAP))
        .pb(px(CARD_GAP))
        .children(cards)
}

/// What holds the place of the cards before the Websites are known. It belongs in a cached view,
/// as it moves until it goes away.
pub fn loading_cards(window: &Window, cx: &App) -> impl IntoElement + use<> {
    let columns = columns(window);
    let cards = (0..LOADING_ROWS * columns).map(|_| loading_card(cx));
    pulse(div().child(grid_row(cards, columns)), "pulse")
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
