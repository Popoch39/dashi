//! The first screen: the URL of a Server and an API key, checked before moving on.

mod view;

use std::sync::Arc;

use gpui_kit::{
    AppContext as _, Context, Entity, EventEmitter, Focusable as _, StyleRefinement, Styled as _,
    Subscription, Task, Window,
    component::input::{InputEvent, InputState},
};
use umami::{Client, ServerUrl, Website};

use crate::services::runtime_bridge::RuntimeBridge;

/// The Connection works: what the form leads to.
pub struct Connected {
    pub client: Arc<Client>,
    pub websites: Vec<Website>,
}

pub struct ConnectionForm {
    server_url: Entity<InputState>,
    api_key: Entity<InputState>,
    /// The check in progress.
    check: Option<Task<()>>,
    failed: bool,
    _subscriptions: [Subscription; 2],
}

impl EventEmitter<Connected> for ConnectionForm {}

impl ConnectionForm {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let server_url =
            cx.new(|cx| InputState::new(window, cx).placeholder("https://analytics.example.com"));
        let api_key = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder("Paste your key")
        });
        let subscriptions = [&server_url, &api_key]
            .map(|input| cx.subscribe(input, |form, _, event, cx| form.on_input(event, cx)));
        server_url.read(cx).focus_handle(cx).focus(window, cx);
        Self {
            server_url,
            api_key,
            check: None,
            failed: false,
            _subscriptions: subscriptions,
        }
    }

    /// The whole window: the form is a cached view, since its controls animate.
    pub fn layout() -> StyleRefinement {
        StyleRefinement::default().size_full()
    }

    fn on_input(&mut self, event: &InputEvent, cx: &mut Context<Self>) {
        match event {
            InputEvent::PressEnter { .. } => self.submit(cx),
            InputEvent::Change => self.forget_failure(cx),
            _ => {}
        }
    }

    /// A message about what was typed before would mislead.
    fn forget_failure(&mut self, cx: &mut Context<Self>) {
        if self.failed {
            self.failed = false;
            cx.notify();
        }
    }

    fn is_checking(&self) -> bool {
        self.check.is_some()
    }

    /// Checks the Connection by asking for its Websites, unless a check already runs.
    fn submit(&mut self, cx: &mut Context<Self>) {
        if self.is_checking() {
            return;
        }
        self.failed = false;
        match self.client(cx) {
            Ok(client) => self.check = Some(Self::check(Arc::new(client), cx)),
            Err(_) => self.failed = true,
        }
        cx.notify();
    }

    fn client(&self, cx: &Context<Self>) -> Result<Client, umami::Error> {
        let server = ServerUrl::parse(&self.server_url.read(cx).value())?;
        Client::new(server, &self.api_key.read(cx).value())
    }

    fn check(client: Arc<Client>, cx: &mut Context<Self>) -> Task<()> {
        let request = client.clone();
        RuntimeBridge::load(
            async move { request.websites().await },
            |form: &mut Self, answer, cx| {
                form.check = None;
                match answer {
                    Ok(websites) => cx.emit(Connected { client, websites }),
                    Err(_) => form.failed = true,
                }
                cx.notify();
            },
            cx,
        )
    }
}
