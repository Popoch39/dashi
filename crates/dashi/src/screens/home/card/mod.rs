//! The card of a Website: its Visitors over the last 7 days.

mod view;

pub use view::loading_card;

use std::{rc::Rc, time::Duration};

use gpui_kit::{
    App, Context, EventEmitter, FocusHandle, Focusable, SharedString, StyleRefinement, Styled as _,
    Subscription, Window, px,
};
use umami::{VisitorTrend, Website};

use crate::{format, theme::motion::Entrance};

/// What the user does with a card.
pub enum CardEvent {
    /// Opens its Website.
    Activated,
    /// Moves the keyboard focus to it.
    Reached,
}

/// What a card knows of its Website.
enum Figures {
    Loading,
    Ready(ReadyFigures),
    Unavailable,
}

/// The figures as they are drawn, since a card is drawn again on every frame of a scroll.
struct ReadyFigures {
    visitors: SharedString,
    noun: &'static str,
    curve: Rc<[f32]>,
    entrance: Entrance,
}

/// It animates and answers the pointer, so it is placed as a cached view.
pub struct WebsiteCard {
    website: Website,
    name: SharedString,
    domain: Option<SharedString>,
    figures: Figures,
    /// The figures in words.
    description: SharedString,
    focus_handle: FocusHandle,
    entrance: Entrance,
    _focused: Subscription,
}

impl EventEmitter<CardEvent> for WebsiteCard {}

impl Focusable for WebsiteCard {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl WebsiteCard {
    pub const HEIGHT: f32 = 144.;

    /// A card without its figures yet, which comes in after `delay`.
    pub fn new(
        website: Website,
        delay: Duration,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus_handle = cx.focus_handle().tab_stop(true);
        let focused = cx.on_focus(&focus_handle, window, |_, window, cx| {
            // A click focuses the card too, where it already is in view.
            if window.last_input_was_keyboard() {
                cx.emit(CardEvent::Reached);
            }
        });
        Self {
            name: website.name.clone().into(),
            domain: website.domain.clone().map(SharedString::from),
            website,
            figures: Figures::Loading,
            description: "Loading the figures".into(),
            focus_handle,
            entrance: Entrance::of_part(delay, cx),
            _focused: focused,
        }
    }

    /// The width of its column.
    pub fn layout() -> StyleRefinement {
        StyleRefinement::default().w_full().h(px(Self::HEIGHT))
    }

    pub fn website(&self) -> &Website {
        &self.website
    }

    /// Shows the figures of the Website, or that there are none to show.
    pub fn show_figures(&mut self, trend: Option<&VisitorTrend>, cx: &mut Context<Self>) {
        let (figures, description) = match trend {
            Some(trend) => {
                let noun = if trend.visitors == 1 {
                    "visitor"
                } else {
                    "visitors"
                };
                let count = format::full_number(trend.visitors);
                let figures = ReadyFigures {
                    visitors: format::number(trend.visitors),
                    noun,
                    curve: trend.half_days.iter().map(|count| *count as f32).collect(),
                    entrance: Entrance::of_content(cx),
                };
                let description = format!("{count} {noun} in the last 7 days");
                (Figures::Ready(figures), description.into())
            }
            None => (Figures::Unavailable, "Figures unavailable".into()),
        };
        self.figures = figures;
        self.description = description;
        cx.notify();
    }
}
