//! How the Connection form looks.

use gpui_kit::{
    AnyElement, App, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, SharedString, StatefulInteractiveElement as _, Styled as _, Window,
    component::{h_flex, input::InputContentType, label::Label, v_flex},
    div, px, rgb,
};

use super::{ConnectionForm, Field};
use crate::{
    components::{Button, ErrorMessage, Note, TextField, reveal},
    connections::Connections,
    theme::{
        metrics::{PAGE_PADDING, RADIUS_CONTROL, RADIUS_PANEL, resting_shadow},
        palette::Palette,
        typography::Typography as _,
    },
};

const PANEL_WIDTH: f32 = 420.;
const PANEL_PADDING: f32 = 28.;
const PANEL_GAP: f32 = 20.;
const MARK_SIZE: f32 = 32.;
const MARK_TEXT_SIZE: f32 = 17.;
const APP_NAME_SIZE: f32 = 15.;
const TITLE_SIZE: f32 = 24.;

impl Render for ConnectionForm {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Centred where there is room, scrolled where there is not.
        v_flex()
            .id("connection")
            .size_full()
            .overflow_y_scroll()
            .items_center()
            .p(px(PAGE_PADDING))
            .child(self.panel(window, cx))
    }
}

impl ConnectionForm {
    fn panel(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let palette = Palette::of(cx);
        v_flex()
            .my_auto()
            .flex_none()
            .w_full()
            .max_w(px(PANEL_WIDTH))
            .gap(px(PANEL_GAP))
            .p(px(PANEL_PADDING))
            .rounded(px(RADIUS_PANEL))
            .border_1()
            .border_color(rgb(palette.border))
            .bg(rgb(palette.surface))
            .shadow(resting_shadow(cx))
            .child(app_mark(cx))
            .child(title(cx))
            .child(self.server_url_field())
            .child(self.api_key_field(cx))
            .child(
                v_flex()
                    .w_full()
                    .children(self.failure_message(window, cx))
                    .child(self.connect_button(cx)),
            )
    }

    fn server_url_field(&self) -> TextField {
        let warning = self
            .is_exposed
            .then(|| Note::Warning("Over http, your API key travels unencrypted.".into()));
        let empty = self.empty_note(Field::ServerUrl, "Enter your server’s URL.");
        TextField::new(
            "server-url",
            "Server URL",
            InputContentType::Url,
            &self.server_url,
        )
        .invalid(self.is_at_fault(Field::ServerUrl))
        .note(empty.or(warning))
        .readonly(self.is_checking())
    }

    fn api_key_field(&self, cx: &App) -> TextField {
        let is_kept = Connections::global(cx).read(cx).is_keyring_available();
        let how_long = (!is_kept).then_some(
            "Your system keyring isn’t available, so Dashi keeps the key only until you close it.",
        );
        let hints = ["Create one in Umami under Settings › API keys."];
        TextField::new(
            "api-key",
            "API key",
            InputContentType::Password,
            &self.api_key,
        )
        .invalid(self.is_at_fault(Field::ApiKey))
        .note(self.empty_note(Field::ApiKey, "Enter your API key."))
        .hints(hints.into_iter().chain(how_long))
        .readonly(self.is_checking())
    }

    /// Asks for `field` when it was left empty.
    fn empty_note(&self, field: Field, message: &'static str) -> Option<Note> {
        self.empty_fields
            .contains(&field)
            .then(|| Note::Error(message.into()))
    }

    fn failure_message(&self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        let message = self.failure.as_ref().map(|failure| failure.message.clone());
        let draw = |message: SharedString, _: &mut App| {
            div().pb(px(PANEL_GAP)).child(ErrorMessage::new(message))
        };
        reveal("failure", message, draw, window, cx)
    }

    fn connect_button(&self, cx: &mut Context<Self>) -> Button {
        let label = if self.is_checking() {
            "Connecting…"
        } else {
            "Connect"
        };
        Button::accent("connect", label, cx)
            .loading(self.is_checking())
            .on_click(cx.listener(|form, _, _, cx| form.submit(cx)))
    }
}

/// The mark and the name of the app.
fn app_mark(cx: &App) -> impl IntoElement + use<> {
    let palette = Palette::of(cx);
    h_flex()
        .gap(px(10.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(MARK_SIZE))
                .rounded(px(RADIUS_CONTROL))
                .bg(rgb(palette.primary))
                .text_color(rgb(palette.on_primary))
                .display_text(MARK_TEXT_SIZE)
                .font_weight(FontWeight::BOLD)
                .child("D"),
        )
        .child(Label::new("Dashi").display_text(APP_NAME_SIZE))
}

fn title(cx: &App) -> impl IntoElement + use<> {
    v_flex()
        .gap(px(6.))
        .child(Label::new("Connect to Umami").display_text(TITLE_SIZE))
        .child(
            Label::new("Dashi only reads: it never changes anything on your server.")
                .body_text()
                .text_color(rgb(Palette::of(cx).text_muted)),
        )
}
