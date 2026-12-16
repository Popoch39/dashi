//! Tells what the system keyring did not do with the API key.

use gpui_kit::{
    App, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, SharedString,
    StyleRefinement, Styled as _, Subscription, WeakEntity, Window,
    assets::IconName,
    component::{Icon, h_flex, label::Label},
    div, px, rgb,
};

use crate::{
    components::{IconButton, reveal},
    connections::Connections,
    theme::{
        metrics::{PAGE_PADDING, RADIUS_BUTTON},
        palette::Palette,
        typography::{Typography as _, small_text_height},
    },
};

const CLOSE_SIZE: f32 = 28.;
const ICON_SIZE: f32 = 16.;
/// Above the notice, inside its place, so that nothing is left once it closes.
const GAP: f32 = 12.;
const PADDING_Y: f32 = 8.;
const PADDING_LEFT: f32 = 14.;
const PADDING_RIGHT: f32 = 8.;
/// Between the icon, the text and the button.
const INNER_GAP: f32 = 8.;

/// What a notice is about.
#[derive(Clone, Copy)]
pub enum Subject {
    /// The keyring does not keep the API key.
    KeyNotKept,
    /// The keyring may still hold the API key of a Server the user left for another.
    KeyLeft,
}

impl Subject {
    pub const ALL: [Self; 2] = [Self::KeyNotKept, Self::KeyLeft];

    /// What there is to tell, if anything.
    fn message(self, connections: &Connections) -> Option<SharedString> {
        match self {
            Self::KeyNotKept => (!connections.is_keyring_available()).then(|| {
                "Your system keyring isn’t available, so Dashi will ask for your API key again \
                 the next time it opens."
                    .into()
            }),
            Self::KeyLeft => connections.left_with_key().map(|server| {
                format!(
                    "Dashi couldn’t erase your API key for {} from the system keyring. If it is \
                     still there, you can remove it yourself.",
                    server.host()
                )
                .into()
            }),
        }
    }
}

/// Not a cached view, as its place opens and closes: only its [`Banner`] is one.
pub struct KeyringNotice {
    subject: Subject,
    connections: Entity<Connections>,
    is_shown: bool,
    is_dismissed: bool,
    banner: Entity<Banner>,
    _keyring_changes: Subscription,
}

impl KeyringNotice {
    pub fn new(subject: Subject, cx: &mut Context<Self>) -> Self {
        let connections = Connections::global(cx);
        let notice = cx.weak_entity();
        let mut notice = Self {
            subject,
            _keyring_changes: cx.observe(&connections, |notice, _, cx| notice.follow(cx)),
            connections,
            is_shown: false,
            is_dismissed: false,
            banner: cx.new(|_| Banner {
                message: SharedString::default(),
                notice,
            }),
        };
        notice.follow(cx);
        notice
    }

    /// Comes or goes with what there is to tell. The banner keeps its message while it goes.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let message = self.subject.message(self.connections.read(cx));
        let is_shown = message.is_some() && !self.is_dismissed;
        if let Some(message) = message {
            self.banner
                .update(cx, |banner, cx| banner.set_message(message, cx));
        }
        if self.is_shown != is_shown {
            self.is_shown = is_shown;
            cx.notify();
        }
    }

    fn dismiss(&mut self, cx: &mut Context<Self>) {
        match self.subject {
            // It stays true: Home tells it again after the next Connection.
            Subject::KeyNotKept => self.is_dismissed = true,
            Subject::KeyLeft => self
                .connections
                .update(cx, Connections::acknowledge_key_left),
        }
        self.follow(cx);
    }
}

impl Render for KeyringNotice {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let layout = self.banner.read(cx).layout(window);
        let banner = self.banner.clone().cached(layout);
        let draw = |(), _: &mut App| div().pt(px(GAP)).child(banner);
        div().w_full().children(reveal(
            "notice",
            self.is_shown.then_some(()),
            draw,
            window,
            cx,
        ))
    }
}

/// A cached view: its button answers the pointer.
struct Banner {
    message: SharedString,
    notice: WeakEntity<KeyringNotice>,
}

impl Banner {
    fn set_message(&mut self, message: SharedString, cx: &mut Context<Self>) {
        if self.message != message {
            self.message = message;
            cx.notify();
        }
    }

    /// The width of the page, and as high as its text then is.
    fn layout(&self, window: &Window) -> StyleRefinement {
        let around_text =
            PADDING_LEFT + ICON_SIZE + INNER_GAP + INNER_GAP + CLOSE_SIZE + PADDING_RIGHT;
        let width = window.viewport_size().width - px(2. * PAGE_PADDING + around_text);
        let text = small_text_height(&self.message, width, window);
        StyleRefinement::default()
            .w_full()
            .h(text.max(px(CLOSE_SIZE)) + px(2. * PADDING_Y))
    }
}

impl Render for Banner {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let color = rgb(palette.warning);
        let notice = self.notice.clone();
        let close = IconButton::new("dismiss", "Dismiss", IconName::Close, CLOSE_SIZE).on_click(
            move |_, _, cx| {
                notice.update(cx, KeyringNotice::dismiss).ok();
            },
        );
        h_flex()
            .size_full()
            .gap(px(INNER_GAP))
            .pl(px(PADDING_LEFT))
            .pr(px(PADDING_RIGHT))
            .rounded(px(RADIUS_BUTTON))
            .bg(rgb(palette.warning_tint))
            .child(
                Icon::new(IconName::TriangleAlert)
                    .flex_none()
                    .size(px(ICON_SIZE))
                    .text_color(color),
            )
            .child(
                Label::new(self.message.clone())
                    .flex_1()
                    .min_w_0()
                    .small_text()
                    .text_color(color),
            )
            .child(close)
    }
}
