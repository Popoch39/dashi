//! What Home asks the Server: the list of the Websites, then the figures of each, some at a time.

use std::collections::{HashMap, VecDeque};

use gpui_kit::{AnyWindowHandle, Context, Entity, Task};
use umami::{Client, Error, Period, VisitorTrend, Website};

use super::{Home, card::WebsiteCard};
use crate::{
    connections::ask_server,
    environment::Environment,
    refresh::{Outcome, Part},
};

/// What Home is called in its own refreshes: it is all one part.
const PART: Part = "websites";
/// How many requests for figures run at the same time, to spare the Server.
const REQUESTS_AT_ONCE: usize = 4;

/// The cards whose figures are asked for together.
type Batch = Vec<Entity<WebsiteCard>>;
type Trends = Result<HashMap<String, VisitorTrend>, Error>;

/// What Home waits for.
pub struct Loading {
    /// The window the cards belong to.
    window: AnyWindowHandle,
    list: Option<Task<()>>,
    /// The cards whose figures are still to ask for, from the top of the screen.
    waiting: VecDeque<Batch>,
    figures: [Option<Task<()>>; REQUESTS_AT_ONCE],
    /// What the cards show of the figures asked for since the last refresh began.
    outcome: Outcome,
}

impl Loading {
    pub fn new(window: AnyWindowHandle) -> Self {
        Self {
            window,
            list: None,
            waiting: VecDeque::new(),
            figures: [const { None }; REQUESTS_AT_ONCE],
            outcome: Outcome::Fresh,
        }
    }

    /// Counts cards whose figures could not be loaded. Older figures have to be told as such,
    /// while a card without any says so itself.
    fn add_failure(&mut self, failure: Outcome) {
        if self.outcome != Outcome::Outdated {
            self.outcome = failure;
        }
    }
}

impl Home {
    /// Asks for the Websites again, then for all their figures.
    pub(super) fn load(&mut self, cx: &mut Context<Self>) {
        self.refresh
            .update(cx, |refresh, cx| refresh.begin(PART, cx));
        let client = self.client.clone();
        self.loading.list = Some(ask_server(
            async move { client.websites().await },
            |home: &mut Self, websites, cx| match websites {
                Ok(websites) => home.receive_websites(websites, cx),
                Err(_) => home.settle(Outcome::Outdated, cx),
            },
            cx,
        ));
    }

    /// Follows the list with the cards. A new one needs the window, which an answer comes without.
    fn receive_websites(&self, websites: Vec<Website>, cx: &mut Context<Self>) {
        let (home, window) = (cx.weak_entity(), self.loading.window);
        cx.defer(move |cx| {
            window
                .update(cx, |_, window, cx| {
                    home.update(cx, |home, cx| {
                        home.show_websites(websites, window, cx);
                        home.load_figures(cx);
                    })
                })
                .ok();
        });
    }

    /// Asks for the figures of every card.
    pub(super) fn load_figures(&mut self, cx: &mut Context<Self>) {
        self.refresh
            .update(cx, |refresh, cx| refresh.begin(PART, cx));
        self.loading.outcome = Outcome::Fresh;
        self.loading.waiting = self
            .cards
            .chunks(Client::TRENDS_PER_CALL)
            .map(<[_]>::to_vec)
            .collect();
        for slot in 0..REQUESTS_AT_ONCE {
            self.load_next_batch(slot, cx);
        }
        self.settle_once_done(cx);
    }

    /// Asks for the figures of the next cards that wait for them, then goes on in the same `slot`
    /// until none is left, or the user leaves the window.
    fn load_next_batch(&mut self, slot: usize, cx: &mut Context<Self>) {
        let batch = if self.refresh.read(cx).can_go_on() {
            self.loading.waiting.pop_front()
        } else {
            None
        };
        self.loading.figures[slot] = batch.map(|batch| {
            let client = self.client.clone();
            let ids: Vec<_> = batch
                .iter()
                .map(|card| card.read(cx).website().id.clone())
                .collect();
            let period = Period::last_7_days(&Environment::now(cx));
            ask_server(
                async move { client.visitor_trends(&ids, &period).await },
                move |home: &mut Self, trends, cx| {
                    if let Some(failure) = show_figures(&batch, &trends, cx) {
                        home.loading.add_failure(failure);
                    }
                    home.load_next_batch(slot, cx);
                    home.settle_once_done(cx);
                },
                cx,
            )
        });
    }

    fn settle_once_done(&mut self, cx: &mut Context<Self>) {
        if self.loading.figures.iter().any(Option::is_some) {
            return;
        }
        let outcome = if self.loading.waiting.is_empty() {
            self.loading.outcome
        } else {
            Outcome::Interrupted
        };
        self.settle(outcome, cx);
    }

    fn settle(&mut self, outcome: Outcome, cx: &mut Context<Self>) {
        self.refresh
            .update(cx, |refresh, cx| refresh.settle(PART, outcome, cx));
    }
}

/// Hands each card its figures. One whose Website the Server leaves out, as the user can no longer
/// see it, has none to show. A failure leaves the cards as they are: returns what they show then.
fn show_figures(batch: &Batch, trends: &Trends, cx: &mut Context<Home>) -> Option<Outcome> {
    let mut failure = trends.is_err().then_some(Outcome::Failure);
    for card in batch {
        card.update(cx, |card, cx| match trends {
            Ok(trends) => card.show_figures(trends.get(&card.website().id), cx),
            Err(_) if card.has_figures() => failure = Some(Outcome::Outdated),
            Err(_) => card.show_figures(None, cx),
        });
    }
    failure
}
