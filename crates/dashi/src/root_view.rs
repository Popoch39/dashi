//! The content of the window: one screen at a time.

use gpui_kit::{
    AppContext as _, Context, Entity, FocusHandle, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Styled as _, Subscription, Window, div, rgb,
};

use crate::{
    screens::{
        connection_form::{Connected, ConnectionForm},
        home::Home,
    },
    theme::{motion::rise_in, palette::Palette},
};

enum Screen {
    ConnectionForm {
        form: Entity<ConnectionForm>,
        _connected: Subscription,
    },
    Home(Entity<Home>),
}

pub struct RootView {
    screen: Screen,
    /// Holds the keyboard focus when nothing in the screen does, so that shortcuts still work.
    focus_handle: FocusHandle,
}

impl RootView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            screen: Self::connection_form(window, cx),
            focus_handle: cx.focus_handle(),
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
        let home = cx.new(|cx| {
            let client = connected.client.clone();
            Home::new(client, connected.websites.clone(), window, cx)
        });
        self.screen = Screen::Home(home);
        self.focus_handle.focus(window, cx);
        cx.notify();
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
            Screen::Home(home) => rise_in(screen.child(home.clone()), "home"),
        };
        div()
            .id("root")
            .track_focus(&self.focus_handle)
            .size_full()
            .bg(rgb(palette.window))
            .text_color(rgb(palette.text))
            .child(screen)
    }
}
