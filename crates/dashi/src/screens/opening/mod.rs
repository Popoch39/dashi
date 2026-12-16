//! The first screen when a Connection is remembered: it takes the API key from the keyring and asks
//! for the Websites, then gives way to Home.

mod view;

use std::sync::Arc;

use gpui_kit::{
    Context, Entity, EventEmitter, SharedString, StyleRefinement, Styled as _, Subscription, Task,
    Window,
};
use umami::{Client, Error, ServerUrl};

use super::{connection_form::Connected, failure::Failure};
use crate::{
    connections::{Connections, ask_server, report_refused_key},
    refresh::{Outcome, Part, Refresh, RefreshRequested},
};

/// What the screen is called in its own refreshes: it is all one part.
const PART: Part = "websites";

/// What the screen leads to.
pub enum OpeningEvent {
    Connected(Connected),
    /// The Connection cannot be used as it is: the user has to fill in the form.
    FormNeeded,
}

enum State {
    Loading,
    Failed(Failure),
}

/// A cached view: its controls and what stands for the Websites animate.
pub struct Opening {
    server: ServerUrl,
    host: SharedString,
    /// Once the keyring gave the key.
    client: Option<Arc<Client>>,
    state: State,
    /// When it asks again after a failure.
    refresh: Entity<Refresh>,
    /// What the screen waits for.
    work: Option<Task<()>>,
    _refresh_requests: Subscription,
}

impl EventEmitter<OpeningEvent> for Opening {}

impl Opening {
    pub fn new(server: ServerUrl, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let refresh = Refresh::new(window, cx);
        let mut opening = Self {
            host: server.host().into(),
            server,
            client: None,
            state: State::Loading,
            _refresh_requests: cx.subscribe(&refresh, |opening, _, _: &RefreshRequested, cx| {
                opening.load(cx);
            }),
            refresh,
            work: None,
        };
        opening.load(cx);
        opening
    }

    /// When the screen asks again.
    pub fn refresh(&self) -> &Entity<Refresh> {
        &self.refresh
    }

    /// The whole window.
    pub fn layout() -> StyleRefinement {
        StyleRefinement::default().size_full()
    }

    /// Asks for what is missing. A failure stays on screen meanwhile.
    fn load(&mut self, cx: &mut Context<Self>) {
        self.refresh
            .update(cx, |refresh, cx| refresh.begin(PART, cx));
        match self.client.clone() {
            Some(client) => self.load_websites(client, cx),
            None => self.load_api_key(cx),
        }
    }

    fn load_api_key(&mut self, cx: &mut Context<Self>) {
        let api_key = Connections::global(cx)
            .update(cx, |connections, cx| connections.api_key(&self.server, cx));
        self.work = Some(cx.spawn(async move |opening, cx| {
            let api_key = api_key.await;
            opening
                .update(cx, |opening, cx| match api_key {
                    Some(api_key) => opening.connect(&api_key, cx),
                    None => cx.emit(OpeningEvent::FormNeeded),
                })
                .ok();
        }));
    }

    fn connect(&mut self, api_key: &str, cx: &mut Context<Self>) {
        match Client::new(self.server.clone(), api_key) {
            Ok(client) => self.load_websites(Arc::new(client), cx),
            Err(Error::Unauthorized) => report_refused_key(cx),
            Err(error) => self.fail(&error, cx),
        }
    }

    fn load_websites(&mut self, client: Arc<Client>, cx: &mut Context<Self>) {
        self.client = Some(client.clone());
        let request = client.clone();
        self.work = Some(ask_server(
            async move { request.websites().await },
            |opening: &mut Self, answer, cx| match answer {
                Ok(websites) => {
                    cx.emit(OpeningEvent::Connected(Connected { client, websites }));
                }
                Err(error) => opening.fail(&error, cx),
            },
            cx,
        ));
    }

    fn fail(&mut self, error: &Error, cx: &mut Context<Self>) {
        self.state = State::Failed(Failure::new("Couldn’t load your websites", error));
        self.refresh
            .update(cx, |refresh, cx| refresh.settle(PART, Outcome::Failure, cx));
        cx.notify();
    }

    /// Asks again at the request of the user, unless it already does.
    fn try_again(&mut self, cx: &mut Context<Self>) {
        self.state = State::Loading;
        self.refresh.update(cx, Refresh::request);
        cx.notify();
    }
}
