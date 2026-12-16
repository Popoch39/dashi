//! The content of the window: one screen at a time.

use std::sync::Arc;

use gpui_kit::{
    AppContext as _, Context, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Styled as _, Subscription, Window, div,
    prelude::FluentBuilder as _, rgb,
};
use umami::{Client, Website};

use crate::{
    screens::{
        connection_form::{Connected, ConnectionForm},
        home::{Home, HomeEvent},
        website::{self, GoBack, WebsitePage},
    },
    theme::{motion::rise_in, palette::Palette},
};

enum Screen {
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
    page: Entity<WebsitePage>,
    /// What held the keyboard focus on Home.
    return_focus: Option<FocusHandle>,
}

pub struct RootView {
    screen: Screen,
    /// Holds the keyboard focus when nothing in the screen does, so that shortcuts still work.
    focus_handle: FocusHandle,
    _focus_lost: Subscription,
}

impl RootView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            screen: Self::connection_form(window, cx),
            focus_handle: cx.focus_handle(),
            // A control can go away while it has the focus, such as the button of a failure.
            _focus_lost: cx.on_focus_lost(window, |root, window, cx| {
                root.focus_handle.focus(window, cx);
            }),
        }
    }

    fn connection_form(window: &mut Window, cx: &mut Context<Self>) -> Screen {
        let form = cx.new(|cx| ConnectionForm::new(window, cx));
        let connected = cx.subscribe_in(&form, window, |root, _, event: &Connected, window, cx| {
            root.show_home(event, window, cx);
        });
        Screen::ConnectionForm {
            form,
            _connected: connected,
        }
    }

    fn show_home(&mut self, connected: &Connected, window: &mut Window, cx: &mut Context<Self>) {
        let home = cx.new(|cx| Home::new(&connected.client, connected.websites.clone(), cx));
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
        cx.notify();
    }

    fn open_website(&mut self, website: &Website, window: &mut Window, cx: &mut Context<Self>) {
        let Screen::Home {
            client,
            website: open,
            ..
        } = &mut self.screen
        else {
            return;
        };
        let client = client.clone();
        *open = Some(OpenWebsite {
            page: cx.new(|cx| WebsitePage::new(client, website.clone(), cx)),
            return_focus: window.focused(cx),
        });
        self.focus_handle.focus(window, cx);
        cx.notify();
    }

    fn go_back(&mut self, _: &GoBack, window: &mut Window, cx: &mut Context<Self>) {
        let Screen::Home { website, .. } = &mut self.screen else {
            return;
        };
        let Some(closed) = website.take() else {
            return;
        };
        let focus_handle = closed.return_focus.as_ref().unwrap_or(&self.focus_handle);
        focus_handle.focus(window, cx);
        cx.notify();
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
        let screen = div().size_full();
        // Each screen rises in when it replaces another.
        let screen = match &self.screen {
            Screen::ConnectionForm { form, .. } => rise_in(
                screen.child(form.clone().cached(ConnectionForm::layout())),
                "connection-form",
            ),
            Screen::Home {
                website: Some(OpenWebsite { page, .. }),
                ..
            } => rise_in(screen.child(page.clone()), "website"),
            Screen::Home { home, .. } => rise_in(screen.child(home.clone()), "home"),
        };
        div()
            .id("root")
            .track_focus(&self.focus_handle)
            .when(self.shows_website(), |root| {
                root.key_context(website::KEY_CONTEXT)
                    .on_action(cx.listener(Self::go_back))
            })
            .size_full()
            .bg(rgb(palette.window))
            .text_color(rgb(palette.text))
            .child(screen)
    }
}
