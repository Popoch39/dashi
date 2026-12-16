//! When the data on screen was last up to date, with a warning when it could not be refreshed since.

use gpui_kit::{
    AnyElement, App, Context, Entity, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Render, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled as _, Subscription, TestSupportExt as _, Window,
    assets::IconName,
    component::{Icon, h_flex, label::Label},
    prelude::FluentBuilder as _,
    px, rgb,
};
use jiff::ZonedDateTime;

use super::Refresh;
use crate::{
    environment::Environment,
    theme::{motion::fade_in, palette::Palette, typography::Typography as _},
};

const HEIGHT: f32 = 28.;
const ICON_SIZE: f32 = 14.;
/// Below this width of the window, the warning is shortened.
const NARROW_WINDOW: Pixels = px(480.);

/// A cached view: it redraws when what it says changes, and only then. It says nothing before the
/// first success.
pub struct UpdatedLabel {
    content: Option<Content>,
    _changes: Subscription,
}

#[derive(PartialEq)]
struct Content {
    /// When the data was last up to date.
    time: String,
    has_failed: bool,
}

impl UpdatedLabel {
    pub fn new(refresh: &Entity<Refresh>, cx: &mut Context<Self>) -> Self {
        Self {
            content: Content::of(refresh.read(cx), cx),
            _changes: cx.observe(refresh, |label, refresh, cx| {
                let content = Content::of(refresh.read(cx), cx);
                if label.content != content {
                    label.content = content;
                    cx.notify();
                }
            }),
        }
    }

    /// As tall as the warning. The parent gives its width, and the label is at the end of it.
    pub fn layout() -> StyleRefinement {
        StyleRefinement::default().h(px(HEIGHT))
    }
}

impl Content {
    fn of(refresh: &Refresh, cx: &App) -> Option<Self> {
        let updated_at = refresh.updated_at()?;
        Some(Self {
            time: time(updated_at, &Environment::now(cx)),
            has_failed: refresh.has_failed(),
        })
    }

    fn text(&self, is_shortened: bool) -> SharedString {
        let time = &self.time;
        match (self.has_failed, is_shortened) {
            (false, _) => format!("Updated {time}"),
            (true, false) => format!("Couldn’t refresh · updated {time}"),
            (true, true) => format!("Couldn’t refresh · {time}"),
        }
        .into()
    }
}

/// `14:32`, with the date when it is not the one of `now`: `Dec 15, 23:59`.
fn time(time: &ZonedDateTime, now: &ZonedDateTime) -> String {
    let format = if time.date() == now.date() {
        "%H:%M"
    } else {
        "%b %-d, %H:%M"
    };
    time.strftime(format).to_string()
}

impl Render for UpdatedLabel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_narrow = window.viewport_size().width < NARROW_WINDOW;
        h_flex()
            .size_full()
            .justify_end()
            .when_some(self.content.as_ref(), |label, content| {
                let text = content.text(is_narrow);
                label.child(if content.has_failed {
                    warning(text, content.text(false), cx)
                } else {
                    updated(text, cx)
                })
            })
    }
}

fn updated(text: SharedString, cx: &App) -> AnyElement {
    let label = Label::new(text)
        .truncate()
        .small_text()
        .text_color(rgb(Palette::of(cx).text_muted));
    fade_in(h_flex().min_w_0().child(label), "updated").into_any_element()
}

/// `text` in a chip that stands out, read aloud as `description`.
fn warning(text: SharedString, description: SharedString, cx: &App) -> AnyElement {
    let palette = Palette::of(cx);
    let color = rgb(palette.warning);
    let chip = h_flex()
        .id("warning")
        .role(Role::Status)
        .aria_label(description)
        .test_support()
        .min_w_0()
        .h(px(HEIGHT))
        .pl(px(8.))
        .pr(px(12.))
        .gap(px(6.))
        .rounded_full()
        .bg(rgb(palette.warning_tint))
        .child(
            Icon::new(IconName::TriangleAlert)
                .flex_none()
                .size(px(ICON_SIZE))
                .text_color(color),
        )
        .child(
            Label::new(text)
                .truncate()
                .small_text()
                .font_weight(FontWeight::MEDIUM)
                .text_color(color),
        );
    fade_in(chip, "outdated").into_any_element()
}
