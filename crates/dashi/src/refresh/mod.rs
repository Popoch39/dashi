//! Keeping the screen shown up to date. [`Refresh`] owns the timing, so that Home and the page of a
//! Website only have to load their data when it asks for it, and to say how that went.

mod button;
mod updated_label;

pub use button::RefreshButton;
pub use updated_label::UpdatedLabel;

use std::time::Duration;

use gpui_kit::{
    App, AppContext as _, Context, Entity, EventEmitter, KeyBinding, Subscription, Task, Window,
};
use jiff::ZonedDateTime;

use crate::environment::Environment;

gpui_kit::actions!(refresh, [RefreshNow]);

/// How old the data on screen gets before it is asked for again.
const INTERVAL: Duration = Duration::from_secs(60);

/// Binds the keys that refresh the screen shown.
pub fn bind_keys(cx: &mut App) {
    let reload = if cfg!(target_os = "macos") {
        "cmd-r"
    } else {
        "ctrl-r"
    };
    cx.bind_keys(["f5", reload].map(|key| KeyBinding::new(key, RefreshNow, None)));
}

/// The screen has to ask for all its data again.
pub struct RefreshRequested;

/// The name of a part of a screen that loads on its own.
pub type Part = &'static str;

/// What a part shows once its answer came.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// What the Server just gave.
    Fresh,
    /// What it gave before: this time it failed.
    Outdated,
    /// That there is nothing to show, and why.
    Failure,
    /// Not all that was asked for: it stopped when the window went inactive.
    Interrupted,
}

/// When one screen refreshes: every minute while it is shown in an active window, at once when it
/// is back there with older data, and on request. A refresh that already began sends nothing more
/// once the window is inactive: it starts over when the user is back.
///
/// It notifies when its parts start to load, and when they are all done.
pub struct Refresh {
    /// Each part of the screen, with its last outcome, or none while it loads.
    parts: Vec<(Part, Option<Outcome>)>,
    /// When everything on screen was last up to date.
    updated_at: Option<ZonedDateTime>,
    has_failed: bool,
    is_screen_shown: bool,
    is_window_active: bool,
    /// Waits for the next refresh.
    timer: Option<Task<()>>,
    _activation: Subscription,
}

impl EventEmitter<RefreshRequested> for Refresh {}

impl Refresh {
    /// For a screen that is shown from now on.
    pub fn new(window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self {
            parts: Vec::new(),
            updated_at: None,
            has_failed: false,
            is_screen_shown: true,
            is_window_active: window.is_window_active(),
            timer: None,
            _activation: cx.observe_window_activation(window, |refresh: &mut Self, window, cx| {
                let is_active = window.is_window_active();
                if refresh.is_window_active != is_active {
                    refresh.is_window_active = is_active;
                    refresh.follow_attention(cx);
                }
            }),
        })
    }

    /// Says whether the screen is the one shown.
    pub fn set_screen_shown(&mut self, is_shown: bool, cx: &mut Context<Self>) {
        if self.is_screen_shown != is_shown {
            self.is_screen_shown = is_shown;
            self.follow_attention(cx);
        }
    }

    /// Asks the screen for a refresh, unless it already loads.
    pub fn request(&mut self, cx: &mut Context<Self>) {
        if !self.is_loading() {
            cx.emit(RefreshRequested);
        }
    }

    /// Says that `part` asked for its data, in place of what it was waiting for if anything.
    pub fn begin(&mut self, part: Part, cx: &mut Context<Self>) {
        let was_loading = self.is_loading();
        match self.parts.iter_mut().find(|(name, _)| *name == part) {
            Some((_, outcome)) => *outcome = None,
            None => self.parts.push((part, None)),
        }
        self.timer = None;
        if !was_loading {
            cx.notify();
        }
    }

    /// Says what `part` shows now that its answer came.
    pub fn settle(&mut self, part: Part, outcome: Outcome, cx: &mut Context<Self>) {
        for (name, settled) in &mut self.parts {
            if *name == part {
                *settled = Some(outcome);
            }
        }
        if self.is_loading() {
            return;
        }
        if self.is_interrupted() {
            // The user may be back already.
            self.follow_attention(cx);
        } else {
            self.conclude(cx);
            if self.has_attention() {
                self.schedule(INTERVAL, cx);
            }
        }
        cx.notify();
    }

    /// Whether a part that loads may send one more request. The ones sent already may end, as
    /// their answers still count.
    pub fn can_go_on(&self) -> bool {
        self.is_window_active
    }

    /// Whether a part of the screen waits for its data.
    pub fn is_loading(&self) -> bool {
        self.parts.iter().any(|(_, outcome)| outcome.is_none())
    }

    fn is_interrupted(&self) -> bool {
        self.has(Outcome::Interrupted)
    }

    /// Whether `outcome` is the one of a part.
    fn has(&self, outcome: Outcome) -> bool {
        self.parts
            .iter()
            .any(|(_, settled)| *settled == Some(outcome))
    }

    /// When everything on screen was last up to date, if it ever was.
    pub fn updated_at(&self) -> Option<&ZonedDateTime> {
        self.updated_at.as_ref()
    }

    /// Whether what is on screen is older than the last refresh, which failed.
    pub fn has_failed(&self) -> bool {
        self.has_failed
    }

    /// Draws the conclusions of the outcomes of every part. A part with nothing to show says so
    /// itself, so it takes nothing from the others.
    fn conclude(&mut self, cx: &App) {
        self.has_failed = self.has(Outcome::Outdated);
        if !self.has_failed {
            self.updated_at = self.has(Outcome::Fresh).then(|| Environment::now(cx));
        }
    }

    fn has_attention(&self) -> bool {
        self.is_screen_shown && self.is_window_active
    }

    /// The user comes to the screen, or leaves it.
    fn follow_attention(&mut self, cx: &mut Context<Self>) {
        self.timer = None;
        if !self.has_attention() || self.is_loading() {
            return;
        }
        match self.time_left(cx) {
            Duration::ZERO => self.request(cx),
            time_left => self.schedule(time_left, cx),
        }
    }

    /// How long until the data is too old. By the time of day, which goes on while the computer
    /// sleeps.
    fn time_left(&self, cx: &App) -> Duration {
        let Some(updated_at) = self.updated_at.as_ref().filter(|_| !self.is_interrupted()) else {
            return Duration::ZERO;
        };
        let age = Environment::now(cx).duration_since(updated_at);
        // Negative when the clock was set back meanwhile.
        let age = Duration::try_from(age).unwrap_or_default();
        INTERVAL.saturating_sub(age)
    }

    fn schedule(&mut self, wait: Duration, cx: &mut Context<Self>) {
        let timer = cx.background_executor().timer(wait);
        self.timer = Some(cx.spawn(async move |refresh, cx| {
            timer.await;
            refresh.update(cx, Self::request).ok();
        }));
    }
}
