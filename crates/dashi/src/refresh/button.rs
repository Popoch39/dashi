//! The button that refreshes the screen. Its icon turns while the screen loads.

use std::time::{Duration, Instant};

use gpui_kit::{
    App, Context, Entity, IntoElement, Render, StyleRefinement, Styled as _, Subscription, Window,
    assets::IconName, px,
};

use super::Refresh;
use crate::components::IconButton;

const SIZE: f32 = 36.;
/// How long the icon takes to turn once.
const TURN: Duration = Duration::from_millis(800);

/// A cached view, since it animates.
pub struct RefreshButton {
    refresh: Entity<Refresh>,
    turning: Option<Turning>,
    _changes: Subscription,
}

/// The icon turns from `start` until `end`, once known: always whole turns, so that it stops where
/// it was.
#[derive(Clone, Copy)]
struct Turning {
    start: Instant,
    end: Option<Instant>,
}

impl RefreshButton {
    pub fn new(refresh: Entity<Refresh>, cx: &mut Context<Self>) -> Self {
        let mut button = Self {
            _changes: cx.observe(&refresh, |button, _, cx| button.follow(cx)),
            refresh,
            turning: None,
        };
        button.follow(cx);
        button
    }

    pub fn layout() -> StyleRefinement {
        StyleRefinement::default().flex_none().size(px(SIZE))
    }

    /// Starts or stops the icon with the loading of the screen.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let is_loading = self.refresh.read(cx).is_loading();
        let turning = self.turning.filter(|turning| turning.is_on(now));
        self.turning = match (turning, is_loading) {
            (None, true) => {
                cx.notify();
                Some(Turning {
                    start: now,
                    end: None,
                })
            }
            // Still turning: it only has to go on, or to know where to stop.
            (Some(Turning { start, .. }), true) => Some(Turning { start, end: None }),
            (Some(turning), false) => Some(turning.stopping(now)),
            (None, false) => None,
        };
    }

    /// How far the icon is, as a share of a turn. It notifies this view on every frame until the
    /// icon stops.
    fn turn(&self, window: &Window, cx: &App) -> f32 {
        let now = cx.background_executor().now();
        match self.turning {
            Some(turning) if turning.is_on(now) && !cx.reduce_motion() => {
                window.request_animation_frame();
                turning.turns(now).fract()
            }
            _ => 0.,
        }
    }
}

impl Turning {
    fn is_on(self, now: Instant) -> bool {
        self.end.is_none_or(|end| now < end)
    }

    fn turns(self, now: Instant) -> f32 {
        now.saturating_duration_since(self.start)
            .div_duration_f32(TURN)
    }

    /// The same, until the end of the turn it is in.
    fn stopping(self, now: Instant) -> Self {
        let turns = self.turns(now).ceil().max(1.);
        Self {
            end: self.end.or(Some(self.start + TURN.mul_f32(turns))),
            ..self
        }
    }
}

impl Render for RefreshButton {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let refresh = self.refresh.clone();
        IconButton::new("refresh", "Refresh", IconName::RefreshCw, SIZE)
            .turned(self.turn(window, cx))
            .on_click(move |_, _, cx| refresh.update(cx, Refresh::request))
    }
}
