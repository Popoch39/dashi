//! The content of the window: one screen at a time.

use std::sync::Arc;

use gpui_kit::{
    App, AppContext as _, Context, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Styled as _, Subscription, Window, component::WindowExt as _, div,
    prelude::FluentBuilder as _, rgb,
};
use umami::{Client, ServerUrl, Website};

use crate::{
    appearance,
    components::Veil,
    connections::{ConnectionEvent, Connections},
    preferences::Preferences,
    refresh::{Refresh, RefreshNow},
    screens::{
        connection_form::{Connected, ConnectionForm},
        home::{Home, HomeEvent},
        opening::{Opening, OpeningEvent},
        website::{self, GoBack, WebsitePage},
    },
    theme::palette::Palette,
};

enum Screen {
    Opening {
        opening: Entity<Opening>,
        _events: Subscription,
    },
    ConnectionForm {
        form: Entity<ConnectionForm>,
        _connected: Subscription,
    },
    Home {
        client: Arc<Client>,
        home: Entity<Home>,
        _events: Subscription,
        /// The page open over Home, which stays as it was for the return.
        website: Option<OpenWebsite>,
    },
}

struct OpenWebsite {
    id: String,
    page: Entity<WebsitePage>,
}

pub struct RootView {
    screen: Screen,
    /// Over the screen, which comes in as it clears.
    veil: Entity<Veil>,
    /// Holds the keyboard focus when nothing in the screen does, so that shortcuts still work.
    focus_handle: FocusHandle,
    _appearance: Subscription,
    _focus_lost: Subscription,
    _connection_events: Subscription,
}

impl RootView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let connections = Connections::global(cx);
        let focus_handle = cx.focus_handle();
        // The form, if it comes first, moves the focus to its field.
        focus_handle.focus(window, cx);
        Self {
            _appearance: appearance::follow(window, cx),
            screen: Self::first_screen(window, cx),
            veil: cx.new(|cx| Veil::new(cx)),
            focus_handle,
            // A control can go away while it has the focus, such as the button of a failure.
            _focus_lost: cx.on_focus_lost(window, |root, window, cx| {
                root.focus_handle.focus(window, cx);
            }),
            _connection_events: cx.subscribe_in(
                &connections,
                window,
                |root, _, event, window, cx| root.on_connection_event(event, window, cx),
            ),
        }
    }

    /// The Websites when a Connection is remembered, else the form to make one.
    fn first_screen(window: &mut Window, cx: &mut Context<Self>) -> Screen {
        let Some(server) = Preferences::server(cx) else {
            let form = cx.new(|cx| ConnectionForm::new(None, window, cx));
            return Self::connection_form(form, window, cx);
        };
        let opening = cx.new(|cx| Opening::new(server, window, cx));
        let events = cx.subscribe_in(&opening, window, |root, _, event, window, cx| match event {
            OpeningEvent::Connected(connected) => root.show_home(connected, window, cx),
            OpeningEvent::FormNeeded => root.show_connection_form(ConnectionForm::new, window, cx),
        });
        Screen::Opening {
            opening,
            _events: events,
        }
    }

    fn on_connection_event(
        &mut self,
        event: &ConnectionEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            // Several requests can be refused at once: the first one led to the form.
            ConnectionEvent::KeyRefused
                if !matches!(self.screen, Screen::ConnectionForm { .. }) =>
            {
                self.show_connection_form(ConnectionForm::after_refusal, window, cx);
            }
            ConnectionEvent::Forgotten => {
                self.show_connection_form(ConnectionForm::new, window, cx);
            }
            // The form tells the rest.
            ConnectionEvent::KeyRefused | ConnectionEvent::KeyNotErased => {}
        }
    }

    /// Shows the form that `create` makes, filled in with the Server of the saved Connection.
    fn show_connection_form(
        &mut self,
        create: fn(Option<&ServerUrl>, &mut Window, &mut Context<ConnectionForm>) -> ConnectionForm,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A dialog about the screen that goes away. It would also take the focus back.
        window.close_all_dialogs(cx);
        let server = Preferences::server(cx);
        let form = cx.new(|cx| create(server.as_ref(), window, cx));
        self.screen = Self::connection_form(form, window, cx);
        self.reveal_screen(cx);
    }

    fn connection_form(
        form: Entity<ConnectionForm>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Screen {
        let connected = cx.subscribe_in(&form, window, |root, _, event: &Connected, window, cx| {
            root.show_home(event, window, cx);
        });
        Screen::ConnectionForm {
            form,
            _connected: connected,
        }
    }

    fn show_home(&mut self, connected: &Connected, window: &mut Window, cx: &mut Context<Self>) {
        let home = cx.new(|cx| {
            let client = connected.client.clone();
            Home::new(client, connected.websites.clone(), window, cx)
        });
        let events = cx.subscribe_in(&home, window, |root, _, event, window, cx| match event {
            HomeEvent::OpenWebsite(website) => root.open_website(website, window, cx),
        });
        self.screen = Screen::Home {
            client: connected.client.clone(),
            home,
            _events: events,
            website: None,
        };
        self.focus_handle.focus(window, cx);
        self.reveal_screen(cx);
    }

    fn open_website(&mut self, website: &Website, window: &mut Window, cx: &mut Context<Self>) {
        let Screen::Home {
            client,
            home,
            website: open,
            ..
        } = &mut self.screen
        else {
            return;
        };
        let client = client.clone();
        *open = Some(OpenWebsite {
            id: website.id.clone(),
            page: cx.new(|cx| WebsitePage::new(client, website.clone(), window, cx)),
        });
        let refresh = home.read(cx).refresh().clone();
        refresh.update(cx, |refresh, cx| refresh.set_screen_shown(false, cx));
        self.focus_handle.focus(window, cx);
        self.reveal_screen(cx);
    }

    fn go_back(&mut self, _: &GoBack, window: &mut Window, cx: &mut Context<Self>) {
        let Screen::Home { home, website, .. } = &mut self.screen else {
            return;
        };
        let Some(closed) = website.take() else {
            return;
        };
        home.update(cx, |home, cx| home.return_to(&closed.id, window, cx));
        let refresh = home.read(cx).refresh().clone();
        refresh.update(cx, |refresh, cx| refresh.set_screen_shown(true, cx));
        self.reveal_screen(cx);
    }

    /// Shows the screen that just took the place of another.
    fn reveal_screen(&self, cx: &mut Context<Self>) {
        self.veil.update(cx, Veil::replay);
        cx.notify();
    }

    fn refresh_now(&mut self, _: &RefreshNow, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(refresh) = self.refresh_of_screen(cx) {
            refresh.update(cx, Refresh::request);
        }
    }

    /// When the screen shown refreshes, if it does.
    fn refresh_of_screen(&self, cx: &App) -> Option<Entity<Refresh>> {
        let refresh = match &self.screen {
            Screen::Opening { opening, .. } => opening.read(cx).refresh(),
            Screen::ConnectionForm { .. } => return None,
            Screen::Home {
                website: Some(OpenWebsite { page, .. }),
                ..
            } => page.read(cx).refresh(),
            Screen::Home { home, .. } => home.read(cx).refresh(),
        };
        Some(refresh.clone())
    }

    fn shows_website(&self) -> bool {
        matches!(
            self.screen,
            Screen::Home {
                website: Some(_),
                ..
            }
        )
    }
}

impl Render for RootView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let screen = match &self.screen {
            Screen::Opening { opening, .. } => {
                opening.clone().cached(Opening::layout()).into_any_element()
            }
            Screen::ConnectionForm { form, .. } => form.clone().into_any_element(),
            Screen::Home {
                website: Some(OpenWebsite { page, .. }),
                ..
            } => page.clone().into_any_element(),
            Screen::Home { home, .. } => home.clone().into_any_element(),
        };
        div()
            .id("root")
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::refresh_now))
            .when(self.shows_website(), |root| {
                root.key_context(website::KEY_CONTEXT)
                    .on_action(cx.listener(Self::go_back))
            })
            .relative()
            .size_full()
            .bg(rgb(palette.window))
            .text_color(rgb(palette.text))
            .child(screen)
            .child(self.veil.clone().cached(Veil::layout()))
    }
}
