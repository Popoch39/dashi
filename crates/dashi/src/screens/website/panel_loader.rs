//! How a panel of the page comes by what it shows, whatever that is.

use std::sync::Arc;

use gpui_kit::{AnyElement, App, Context, Entity, IntoElement as _, Subscription, Task};
use umami::{Client, Error, Period};

use super::{super::failure::Failure, panel_state::PanelState, period_choice::PeriodChoice};
use crate::{
    connections::ask_server,
    environment::Environment,
    refresh::{Part, Refresh, RefreshRequested},
};

/// What a panel can load and show.
pub trait PanelContent: PartialEq + Send + Sized + 'static {
    /// What the panel is called in the refreshes of the page.
    const PART: Part;
    /// Says that it could not be loaded.
    const FAILURE: &'static str;

    /// Asks for the content of the Website `website_id` over `period`, which is the one `choice`
    /// means now.
    fn ask(
        client: Arc<Client>,
        website_id: String,
        choice: PeriodChoice,
        period: Period,
    ) -> impl Future<Output = Result<Self, Error>> + Send + 'static;
}

/// What every panel of a page loads from, and when.
#[derive(Clone)]
pub struct PanelSource {
    pub client: Arc<Client>,
    pub website_id: String,
    /// The Period to show, at any time.
    pub chosen: Entity<PeriodChoice>,
    pub refresh: Entity<Refresh>,
}

/// Loads the content of a panel over the Period chosen, and again with each refresh. It notifies
/// when there is something else to show.
pub struct PanelLoader<C> {
    source: PanelSource,
    state: PanelState<C>,
    /// The last request. A new one takes its place and cancels it.
    request: Option<Task<()>>,
    _changes: [Subscription; 2],
}

impl<C: PanelContent> PanelLoader<C> {
    pub fn new(source: PanelSource, cx: &mut Context<Self>) -> Self {
        let mut loader = Self {
            _changes: [
                cx.observe(&source.chosen, |loader, _, cx| loader.load(cx)),
                cx.subscribe(&source.refresh, |loader, _, _: &RefreshRequested, cx| {
                    loader.ask(cx);
                }),
            ],
            source,
            state: PanelState::Loading,
            request: None,
        };
        loader.load(cx);
        loader
    }

    pub fn state(&self) -> &PanelState<C> {
        &self.state
    }

    /// Whether what is shown, of the Period `shown`, waits to be replaced by another one.
    pub fn is_outdated(&self, shown: PeriodChoice, cx: &App) -> bool {
        shown != *self.source.chosen.read(cx)
    }

    /// Loads what the user just asked to see.
    fn load(&mut self, cx: &mut Context<Self>) {
        self.state.expect_answer();
        self.ask(cx);
        cx.notify();
    }

    /// Loads again after a failure, with the rest of the page unless it still loads.
    fn try_again(&mut self, cx: &mut Context<Self>) {
        if self.source.refresh.read(cx).is_loading() {
            self.load(cx);
            return;
        }
        self.state.expect_answer();
        self.source.refresh.update(cx, Refresh::request);
        cx.notify();
    }

    /// Asks for the content over the Period chosen, up to now.
    fn ask(&mut self, cx: &mut Context<Self>) {
        let choice = *self.source.chosen.read(cx);
        let period = choice.ending(&Environment::now(cx));
        self.source
            .refresh
            .update(cx, |refresh, cx| refresh.begin(C::PART, cx));
        let (client, website_id) = (self.source.client.clone(), self.source.website_id.clone());
        self.request = Some(ask_server(
            C::ask(client, website_id, choice, period),
            move |loader: &mut Self, answer, cx| {
                let outcome = loader.state.receive(answer, choice, C::FAILURE, cx);
                loader
                    .source
                    .refresh
                    .update(cx, |refresh, cx| refresh.settle(C::PART, outcome, cx));
            },
            cx,
        ));
    }

    /// Says `failure` in the panel that shows `loader`, with a button that asks again.
    pub fn failed(loader: &Entity<Self>, failure: &Failure, cx: &App) -> AnyElement {
        let loader = loader.clone();
        let try_again = move |_: &_, _: &mut _, cx: &mut App| loader.update(cx, Self::try_again);
        failure.message(try_again, cx).into_any_element()
    }
}
