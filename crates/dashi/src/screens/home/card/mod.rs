//! The card of a Website: its Visitors over the last 7 days.

mod view;

pub use view::loading_card;

use std::time::Duration;

use gpui_kit::{
    App, Context, EventEmitter, FocusHandle, Focusable, SharedString, StyleRefinement, Styled as _,
    Subscription, Task, Window, px,
};
use umami::{VisitorTrend, Website};

use crate::{components::Curve, format, theme::motion::Entrance};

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
    /// What they were made from.
    trend: VisitorTrend,
    visitors: SharedString,
    noun: &'static str,
    curve: Curve,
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
    /// Until the card comes in.
    _waiting: Option<Task<()>>,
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
        let entrance = Entrance::of_part(delay, cx);
        Self {
            name: website.name.clone().into(),
            domain: website.domain.clone().map(SharedString::from),
            website,
            figures: Figures::Loading,
            description: "Loading the figures".into(),
            focus_handle,
            _waiting: entrance.wake(cx),
            entrance,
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

    /// Follows what became of its Website in Umami, such as a new name.
    pub fn follow(&mut self, website: Website, cx: &mut Context<Self>) {
        if self.website != website {
            self.name = website.name.clone().into();
            self.domain = website.domain.clone().map(SharedString::from);
            self.website = website;
            cx.notify();
        }
    }

    pub fn has_figures(&self) -> bool {
        matches!(self.figures, Figures::Ready(_))
    }

    /// Shows the figures of the Website, or that there are none to show.
    pub fn show_figures(&mut self, trend: Option<&VisitorTrend>, cx: &mut Context<Self>) {
        let is_shown = match (&self.figures, trend) {
            (Figures::Ready(shown), Some(trend)) => shown.trend == *trend,
            (Figures::Unavailable, None) => true,
            _ => false,
        };
        if is_shown {
            return;
        }
        let (figures, description) = match trend {
            Some(trend) => {
                let noun = if trend.visitors == 1 {
                    "visitor"
                } else {
                    "visitors"
                };
                let count = format::full_number(trend.visitors);
                // New figures take the place of the former ones as they are, without coming in.
                let entrance = match &self.figures {
                    Figures::Ready(former) => former.entrance,
                    // With the card, which is still to come in.
                    _ if self.entrance.is_awaited(cx) => self.entrance,
                    Figures::Loading | Figures::Unavailable => Entrance::of_content(cx),
                };
                let figures = ReadyFigures {
                    visitors: format::number(trend.visitors),
                    noun,
                    curve: Curve::new(&trend.half_days),
                    entrance,
                    trend: trend.clone(),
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
