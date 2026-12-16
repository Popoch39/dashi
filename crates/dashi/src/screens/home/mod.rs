//! Home: every Website the user can consult, with its last 7 days.

mod card;
mod header;
mod keyring_notice;
mod menu;
mod view;

use std::{
    collections::{HashMap, VecDeque},
    rc::Rc,
    sync::Arc,
    time::Duration,
};

use gpui_kit::{
    AppContext as _, Context, Entity, EventEmitter, Focusable as _, ScrollStrategy, SharedString,
    Task, UniformListScrollHandle, Window,
};
use umami::{Client, Period, VisitorTrend, Website};

use crate::{connections::ask_server, environment::Environment};
use card::{CardEvent, WebsiteCard};
use header::Header;

pub use header::title;
pub use view::{HEADER_GAP, loading_cards};

/// How many requests for figures run at the same time, to spare the Server.
const REQUESTS_AT_ONCE: usize = 4;
/// The cards come in one after the other, this far apart, up to this many.
const CARD_STAGGER: Duration = Duration::from_millis(30);
const STAGGERED_CARDS: usize = 8;

/// What Home leads to.
pub enum HomeEvent {
    OpenWebsite(Website),
}

/// The cards whose figures are asked for together.
type Batch = Vec<Entity<WebsiteCard>>;
type Trends = Result<HashMap<String, VisitorTrend>, umami::Error>;

pub struct Home {
    header: Header,
    client: Arc<Client>,
    /// The Server, as its users know it.
    server: SharedString,
    cards: Rc<[Entity<WebsiteCard>]>,
    scroll: UniformListScrollHandle,
    /// The cards whose figures are still to ask for, from the top of the screen.
    waiting: VecDeque<Batch>,
    requests: [Option<Task<()>>; REQUESTS_AT_ONCE],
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
        let mut home = Self {
            header: Header::new(cx),
            server: client.server().host().into(),
            client,
            cards,
            scroll: UniformListScrollHandle::new(),
            waiting: VecDeque::new(),
            requests: [const { None }; REQUESTS_AT_ONCE],
        };
        home.load_figures(cx);
        home
    }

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

    /// Asks for the figures of every card, some at a time.
    fn load_figures(&mut self, cx: &mut Context<Self>) {
        self.waiting = self
            .cards
            .chunks(Client::TRENDS_PER_CALL)
            .map(<[_]>::to_vec)
            .collect();
        for slot in 0..REQUESTS_AT_ONCE {
            self.load_next_batch(slot, cx);
        }
    }

    /// Asks for the figures of the next cards that wait for them, then goes on in the same `slot`
    /// until none is left.
    fn load_next_batch(&mut self, slot: usize, cx: &mut Context<Self>) {
        self.requests[slot] = self.waiting.pop_front().map(|batch| {
            let client = self.client.clone();
            let ids: Vec<_> = batch
                .iter()
                .map(|card| card.read(cx).website().id.clone())
                .collect();
            let period = Period::last_7_days(&Environment::now(cx));
            ask_server(
                async move { client.visitor_trends(&ids, &period).await },
                move |home: &mut Self, trends, cx| {
                    show_figures(&batch, &trends, cx);
                    home.load_next_batch(slot, cx);
                },
                cx,
            )
        });
    }
}

/// Hands each card its figures. A card can be left without any by a failure, or by a Server that
/// no longer lets the user see its Website.
fn show_figures(batch: &Batch, trends: &Trends, cx: &mut Context<Home>) {
    for card in batch {
        card.update(cx, |card, cx| {
            let trend = trends
                .as_ref()
                .ok()
                .and_then(|trends| trends.get(&card.website().id));
            card.show_figures(trend, cx);
        });
    }
}
