//! The first screen: the URL of a Server and an API key, checked before moving on.

mod connect_button;
mod failure;
mod view;

use std::sync::Arc;

use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Context, Entity, EventEmitter, Focusable as _,
    Subscription, Task, Window,
    component::input::{InputContentType, InputEvent, InputState},
};
use umami::{Client, ServerUrl, Website};

use crate::{
    components::FieldFrame,
    connections::{ConnectionEvent, Connections},
    services::runtime_bridge::RuntimeBridge,
};
use connect_button::ConnectButton;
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

impl Field {
    const ALL: [Self; 2] = [Self::ServerUrl, Self::ApiKey];
}

/// Not a cached view, but what moves in it is: the frames of the fields and the button.
pub struct ConnectionForm {
    /// Its window, to move the keyboard focus to what has to be corrected.
    window: AnyWindowHandle,
    server_url: Entity<InputState>,
    api_key: Entity<InputState>,
    server_url_frame: Entity<FieldFrame>,
    api_key_frame: Entity<FieldFrame>,
    connect_button: Entity<ConnectButton>,
    /// The check in progress.
    check: Option<Task<()>>,
    /// The fields left empty at the last attempt.
    empty_fields: Vec<Field>,
    failure: Option<Failure>,
    /// Whether the API key would cross a network unencrypted.
    is_exposed: bool,
    _subscriptions: [Subscription; 5],
}

impl EventEmitter<Connected> for ConnectionForm {}

impl ConnectionForm {
    /// The form to connect, to `server` when one is known already.
    pub fn new(server: Option<&ServerUrl>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let connections = Connections::global(cx);
        let typed = server.map(ServerUrl::to_string).unwrap_or_default();
        let server_url = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("https://analytics.example.com")
                .default_value(typed)
        });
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
            cx.subscribe(&connections, Self::on_connection_event),
            // The form tells how long the key is kept.
            cx.observe(&connections, |_, _, cx| cx.notify()),
            cx.observe_self(Self::update_controls),
        ];
        let first_empty = if server.is_some() {
            &api_key
        } else {
            &server_url
        };
        first_empty.read(cx).focus_handle(cx).focus(window, cx);
        let form = cx.weak_entity();
        let mut form = Self {
            window: window.window_handle(),
            server_url_frame: cx.new(|_| {
                let (kind, state) = (InputContentType::Url, server_url.clone());
                FieldFrame::new("server-url", "Server URL", kind, state)
            }),
            api_key_frame: cx.new(|_| {
                let (kind, state) = (InputContentType::Password, api_key.clone());
                FieldFrame::new("api-key", "API key", kind, state)
            }),
            connect_button: cx.new(|_| ConnectButton::new(form)),
            server_url,
            api_key,
            check: None,
            empty_fields: Vec::new(),
            failure: None,
            is_exposed: false,
            _subscriptions: subscriptions,
        };
        form.update_exposure(cx);
        form
    }

    /// The same, after the Server refused the key that worked until now.
    pub fn after_refusal(
        server: Option<&ServerUrl>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut form = Self::new(server, window, cx);
        form.failure = Some(Failure::key_refused());
        form.update_controls(cx);
        form
    }

    fn input(&self, field: Field) -> &Entity<InputState> {
        match field {
            Field::ServerUrl => &self.server_url,
            Field::ApiKey => &self.api_key,
        }
    }

    fn frame(&self, field: Field) -> &Entity<FieldFrame> {
        match field {
            Field::ServerUrl => &self.server_url_frame,
            Field::ApiKey => &self.api_key_frame,
        }
    }

    /// Brings the views of the controls in step with the form.
    fn update_controls(&mut self, cx: &mut Context<Self>) {
        let is_checking = self.is_checking();
        for field in Field::ALL {
            let is_at_fault = self.is_at_fault(field);
            self.frame(field).update(cx, |frame, cx| {
                frame.set_invalid(is_at_fault, cx);
                frame.set_readonly(is_checking, cx);
            });
        }
        self.connect_button
            .update(cx, |button, cx| button.set_checking(is_checking, cx));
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

    fn on_connection_event(
        &mut self,
        _: Entity<Connections>,
        event: &ConnectionEvent,
        cx: &mut Context<Self>,
    ) {
        if matches!(event, ConnectionEvent::KeyNotErased) {
            self.failure = Some(Failure::key_not_erased());
            cx.notify();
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
        Field::ALL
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

    /// Keeps what was typed, which just worked, for the next launches.
    fn remember(&self, server: &ServerUrl, cx: &mut Context<Self>) {
        let api_key = self.api_key.read(cx).value();
        Connections::global(cx).update(cx, |connections, cx| {
            connections.remember(server, &api_key, cx);
        });
    }

    fn check(client: Arc<Client>, cx: &mut Context<Self>) -> Task<()> {
        let request = client.clone();
        RuntimeBridge::load(
            async move { request.websites().await },
            |form: &mut Self, answer, cx| {
                form.check = None;
                match answer {
                    Ok(websites) => {
                        form.remember(client.server(), cx);
                        cx.emit(Connected { client, websites });
                    }
                    Err(error) => form.fail(error, cx),
                }
                cx.notify();
            },
            cx,
        )
    }
}
