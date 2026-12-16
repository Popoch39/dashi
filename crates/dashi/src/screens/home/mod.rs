//! Home: every Website the user can consult, with its last 7 days.

mod card;
mod header;
mod keyring_notice;
mod loading;
mod menu;
mod view;

use std::{collections::HashMap, rc::Rc, sync::Arc, time::Duration};

use gpui_kit::{
    AppContext as _, Context, Entity, EventEmitter, Focusable as _, ScrollStrategy, SharedString,
    Subscription, UniformListScrollHandle, Window,
};
use umami::{Client, Website};

use crate::refresh::{Refresh, RefreshRequested};
use card::{CardEvent, WebsiteCard};
use header::Header;
use loading::Loading;

pub use header::title;
pub use view::{HEADER_GAP, loading_cards};

/// The cards come in one after the other, this far apart, up to this many.
const CARD_STAGGER: Duration = Duration::from_millis(30);
const STAGGERED_CARDS: usize = 8;

/// What Home leads to.
pub enum HomeEvent {
    OpenWebsite(Website),
}

pub struct Home {
    header: Header,
    client: Arc<Client>,
    /// The Server, as its users know it.
    server: SharedString,
    cards: Rc<[Entity<WebsiteCard>]>,
    scroll: UniformListScrollHandle,
    refresh: Entity<Refresh>,
    loading: Loading,
    _refresh_requests: Subscription,
}

impl EventEmitter<HomeEvent> for Home {}

impl Home {
    pub fn new(
        client: Arc<Client>,
        websites: Vec<Website>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let cards = websites
            .into_iter()
            .enumerate()
            .map(|(position, website)| Self::card(position, website, window, cx))
            .collect();
        let refresh = Refresh::new(window, cx);
        let mut home = Self {
            header: Header::new(&refresh, cx),
            server: client.server().host().into(),
            client,
            cards,
            scroll: UniformListScrollHandle::new(),
            _refresh_requests: cx
                .subscribe(&refresh, |home, _, _: &RefreshRequested, cx| home.load(cx)),
            refresh,
            loading: Loading::new(window.window_handle()),
        };
        home.load_figures(cx);
        home
    }

    /// When Home refreshes.
    pub fn refresh(&self) -> &Entity<Refresh> {
        &self.refresh
    }

    /// Follows the list of the `websites`. A Website that was there keeps its card, with its
    /// figures and the keyboard focus.
    fn show_websites(
        &mut self,
        websites: Vec<Website>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut known: HashMap<_, _> = self
            .cards
            .iter()
            .map(|card| (card.read(cx).website().id.clone(), card.clone()))
            .collect();
        let cards: Rc<[_]> = websites
            .into_iter()
            .map(|website| match known.remove(&website.id) {
                Some(card) => {
                    card.update(cx, |card, cx| card.follow(website, cx));
                    card
                }
                None => Self::card(0, website, window, cx),
            })
            .collect();
        if self.cards != cards {
            self.cards = cards;
            cx.notify();
        }
    }

    /// The card of `website`, which comes in after `position` others.
    fn card(
        position: usize,
        website: Website,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<WebsiteCard> {
        let delay = CARD_STAGGER * position.min(STAGGERED_CARDS) as u32;
        let card = cx.new(|cx| WebsiteCard::new(website, delay, window, cx));
        cx.subscribe_in(&card, window, |home, card, event, window, cx| match event {
            CardEvent::Activated => {
                let website = card.read(cx).website().clone();
                cx.emit(HomeEvent::OpenWebsite(website));
            }
            CardEvent::Reached => home.bring_into_view(card, window, cx),
        })
        .detach();
        card
    }

    /// Scrolls to the row of `card`, in the middle: the rows around it are then drawn too, and the
    /// keyboard can move on to them.
    fn bring_into_view(&self, card: &Entity<WebsiteCard>, window: &Window, cx: &mut Context<Self>) {
        if let Some(position) = self.cards.iter().position(|other| other == card) {
            let row = position / view::columns(window);
            self.scroll
                .scroll_to_item_strict(row, ScrollStrategy::Center);
            cx.notify();
        }
    }

    /// Gives the keyboard focus back to the card of the Website `id`, which the user opened. The
    /// window may have been resized since: only a card on screen can keep the focus.
    pub fn return_to(&self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let mut cards = self.cards.iter();
        let Some(position) = cards.position(|card| card.read(cx).website().id == id) else {
            return;
        };
        let row = position / view::columns(window);
        self.scroll.scroll_to_item(row, ScrollStrategy::Center);
        self.cards[position].focus_handle(cx).focus(window, cx);
        cx.notify();
    }
}
