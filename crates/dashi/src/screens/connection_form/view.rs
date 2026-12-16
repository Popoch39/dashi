//! How the Connection form looks.

use gpui_kit::{
    App, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, Window,
    component::{h_flex, input::InputContentType, label::Label, v_flex},
    div, px, rgb,
};

use super::ConnectionForm;
use crate::{
    components::{Button, ErrorMessage, TextField},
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

const FAILURE: &str = "Dashi couldn’t connect. Check the URL and the API key, then try again.";

impl Render for ConnectionForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Centred where there is room, scrolled where there is not.
        v_flex()
            .id("connection")
            .size_full()
            .overflow_y_scroll()
            .items_center()
            .p(px(PAGE_PADDING))
            .child(self.panel(cx))
    }
}

impl ConnectionForm {
    fn panel(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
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
            .child(self.api_key_field())
            .children(self.failed.then(|| ErrorMessage::new(FAILURE)))
            .child(self.connect_button(cx))
    }

    fn server_url_field(&self) -> TextField {
        TextField::new(
            "server-url",
            "Server URL",
            InputContentType::Url,
            &self.server_url,
        )
        .readonly(self.is_checking())
    }

    fn api_key_field(&self) -> TextField {
        TextField::new(
            "api-key",
            "API key",
            InputContentType::Password,
            &self.api_key,
        )
        .hint("Create one in Umami under Settings › API keys.")
        .readonly(self.is_checking())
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
