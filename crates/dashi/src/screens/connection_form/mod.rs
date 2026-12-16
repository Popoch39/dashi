//! The first screen: the URL of a Server and an API key, checked before moving on.

mod failure;
mod view;

use std::sync::Arc;

use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Context, Entity, EventEmitter, Focusable as _,
    StyleRefinement, Styled as _, Subscription, Task, Window,
    component::input::{InputEvent, InputState},
};
use umami::{Client, ServerUrl, Website};

use crate::services::runtime_bridge::RuntimeBridge;
use failure::Failure;

/// The Connection works: what the form leads to.
pub struct Connected {
    pub client: Arc<Client>,
    pub websites: Vec<Website>,
}

/// What the user fills in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    ServerUrl,
    ApiKey,
}

pub struct ConnectionForm {
    /// Its window, to move the keyboard focus to what has to be corrected.
    window: AnyWindowHandle,
    server_url: Entity<InputState>,
    api_key: Entity<InputState>,
    /// The check in progress.
    check: Option<Task<()>>,
    /// The fields left empty at the last attempt.
    empty_fields: Vec<Field>,
    failure: Option<Failure>,
    /// Whether the API key would cross a network unencrypted.
    is_exposed: bool,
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
        let subscriptions = [
            cx.subscribe(&server_url, |form, _, event, cx| {
                form.on_input(Field::ServerUrl, event, cx);
            }),
            cx.subscribe(&api_key, |form, _, event, cx| {
                form.on_input(Field::ApiKey, event, cx);
            }),
        ];
        server_url.read(cx).focus_handle(cx).focus(window, cx);
        Self {
            window: window.window_handle(),
            server_url,
            api_key,
            check: None,
            empty_fields: Vec::new(),
            failure: None,
            is_exposed: false,
            _subscriptions: subscriptions,
        }
    }

    /// The whole window: the form is a cached view, since its controls animate.
    pub fn layout() -> StyleRefinement {
        StyleRefinement::default().size_full()
    }

    fn input(&self, field: Field) -> &Entity<InputState> {
        match field {
            Field::ServerUrl => &self.server_url,
            Field::ApiKey => &self.api_key,
        }
    }

    fn focus(&self, field: Field, cx: &mut Context<Self>) {
        let window = self.window;
        let focus_handle = self.input(field).read(cx).focus_handle(cx);
        // Later, as the window may be in the middle of an update.
        cx.defer(move |cx| {
            // A window closed in the meantime has no focus to move.
            window
                .update(cx, |_, window, cx| focus_handle.focus(window, cx))
                .ok();
        });
    }

    fn on_input(&mut self, field: Field, event: &InputEvent, cx: &mut Context<Self>) {
        match event {
            InputEvent::PressEnter { .. } => self.submit(cx),
            InputEvent::Change => {
                self.forget_messages(field, cx);
                self.update_exposure(cx);
            }
            _ => {}
        }
    }

    /// A message about what was typed before would mislead once `field` changes.
    fn forget_messages(&mut self, field: Field, cx: &mut Context<Self>) {
        let was_empty = self.empty_fields.contains(&field);
        self.empty_fields.retain(|empty| *empty != field);
        if self.failure.take().is_some() || was_empty {
            cx.notify();
        }
    }

    fn update_exposure(&mut self, cx: &mut Context<Self>) {
        let is_exposed = self
            .typed_server(cx)
            .is_ok_and(|server| server.is_exposed());
        if self.is_exposed != is_exposed {
            self.is_exposed = is_exposed;
            cx.notify();
        }
    }

    /// Whether `field` has to be corrected.
    fn is_at_fault(&self, field: Field) -> bool {
        let failed = self.failure.as_ref().and_then(|failure| failure.field);
        self.empty_fields.contains(&field) || failed == Some(field)
    }

    fn is_checking(&self) -> bool {
        self.check.is_some()
    }

    /// Checks the Connection by asking for its Websites, unless a check already runs.
    fn submit(&mut self, cx: &mut Context<Self>) {
        if self.is_checking() {
            return;
        }
        self.failure = None;
        self.empty_fields = self.find_empty_fields(cx);
        if let Some(first) = self.empty_fields.first() {
            self.focus(*first, cx);
        } else {
            match self.client(cx) {
                Ok(client) => self.check = Some(Self::check(Arc::new(client), cx)),
                Err(error) => self.fail(error, cx),
            }
        }
        cx.notify();
    }

    fn find_empty_fields(&self, cx: &App) -> Vec<Field> {
        [Field::ServerUrl, Field::ApiKey]
            .into_iter()
            .filter(|field| self.input(*field).read(cx).value().trim().is_empty())
            .collect()
    }

    /// Shows what to correct, and takes the user there.
    fn fail(&mut self, error: umami::Error, cx: &mut Context<Self>) {
        let failure = Failure::from(error);
        if let Some(field) = failure.field {
            self.focus(field, cx);
        }
        self.failure = Some(failure);
    }

    fn typed_server(&self, cx: &App) -> Result<ServerUrl, umami::Error> {
        ServerUrl::parse(&self.server_url.read(cx).value())
    }

    fn client(&self, cx: &App) -> Result<Client, umami::Error> {
        Client::new(self.typed_server(cx)?, &self.api_key.read(cx).value())
    }

    fn check(client: Arc<Client>, cx: &mut Context<Self>) -> Task<()> {
        let request = client.clone();
        RuntimeBridge::load(
            async move { request.websites().await },
            |form: &mut Self, answer, cx| {
                form.check = None;
                match answer {
                    Ok(websites) => cx.emit(Connected { client, websites }),
                    Err(error) => form.fail(error, cx),
                }
                cx.notify();
            },
            cx,
        )
    }
}
