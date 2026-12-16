//! How the interface moves: how long a change takes and how it eases, so that every screen moves
//! alike. gpui ends each of these at once when the system asks for reduced motion.

use std::time::{Duration, Instant};

use gpui_kit::{
    Animation, AnimationElement, AnimationExt as _, App, Context, ElementId, IntoElement, Styled,
    Task, Window,
    base::{Easing, Interpolate, Transition, TransitionId, transition},
    component::Theme,
    ease_in_out, px,
};

/// The curve of every change, CSS `cubic-bezier(.2, .8, .2, 1)`: a quick start that settles
/// softly.
pub const EASE: Easing = Easing::CubicBezier {
    x1: 0.2,
    y1: 0.8,
    x2: 0.2,
    y2: 1.,
};
/// The quickest change, for gpui-kit's own small motions.
pub const QUICK: Duration = Duration::from_millis(140);
/// A control answering the pointer or the keyboard.
pub const CONTROL: Duration = Duration::from_millis(160);
/// Something that appears: a screen, a message.
const ENTRANCE: Duration = Duration::from_millis(200);
/// The slowest change: a part of a screen that comes in, and gpui-kit's larger motions.
pub const SLOW: Duration = Duration::from_millis(260);

/// How opaque content is while its successor is awaited.
const DIMMED: f32 = 0.5;
/// How long a successor takes before its wait shows: most come sooner.
const DIM_DELAY: Duration = Duration::from_millis(150);

/// One breath of what stands for something that loads.
const PULSE: Duration = Duration::from_millis(1400);
/// 30 a second: the opacity moves too little for anyone to see more.
const PULSE_STEPS: usize = 42;
/// How much of its opacity it loses half-way.
const PULSE_DEPTH: f32 = 0.4;

/// How far below its place something starts as it rises in, in logical pixels.
pub const RISE: f32 = 8.;

/// Something that comes in once, at a time of its own. Unlike [`rise_in`], it does not play again
/// when its element leaves the screen and comes back, as the rows of a long list do.
#[derive(Clone, Copy)]
pub struct Entrance {
    start: Instant,
    duration: Duration,
}

impl Entrance {
    /// Content that takes the place of its placeholder, now.
    pub fn of_content(cx: &App) -> Self {
        Self {
            start: cx.background_executor().now(),
            duration: ENTRANCE,
        }
    }

    /// A part of a screen that comes in `delay` from now.
    pub fn of_part(delay: Duration, cx: &App) -> Self {
        Self {
            start: cx.background_executor().now() + delay,
            duration: SLOW,
        }
    }

    /// Whether it is still to start.
    pub fn is_awaited(&self, cx: &App) -> bool {
        !cx.reduce_motion() && cx.background_executor().now() < self.start
    }

    /// Notifies the view once this starts, if that is later: until then nothing moves, so
    /// [`progress`](Self::progress) asks for no frame. Keep the task for as long as the view.
    pub fn wake<T: 'static>(&self, cx: &mut Context<T>) -> Option<Task<()>> {
        if !self.is_awaited(cx) {
            return None;
        }
        let executor = cx.background_executor();
        let wait = self.start.saturating_duration_since(executor.now());
        // Never too early, which some systems are by less than this.
        let timer = executor.timer(wait + Duration::from_millis(1));
        Some(cx.spawn(async move |view, cx| {
            timer.await;
            view.update(cx, |_, cx| cx.notify()).ok();
        }))
    }

    /// How far in it is, from 0 to 1. It notifies the current view on every frame from the start
    /// until it is in, so call it in a cached view.
    pub fn progress(&self, window: &Window, cx: &App) -> f32 {
        if cx.reduce_motion() {
            return 1.;
        }
        let now = cx.background_executor().now();
        let Some(elapsed) = now.checked_duration_since(self.start) else {
            return 0.;
        };
        if elapsed >= self.duration {
            return 1.;
        }
        window.request_animation_frame();
        EASE.sample(elapsed.div_duration_f32(self.duration))
    }
}

/// Eases a value of a control, such as its fill, towards `target`. Keyed by `id`. It notifies the
/// current view on every frame of the change, so call it in a cached view.
///
/// A change of theme is no change of the control: everything takes its new colours at once, in a
/// single frame, rather than each control on its own.
pub fn ease_control<T>(
    id: impl Into<TransitionId>,
    target: T,
    window: &mut Window,
    cx: &mut App,
) -> T
where
    T: Interpolate + PartialEq + 'static,
{
    let id = (id.into(), Theme::global(cx).mode.name());
    let policy = Transition::new(CONTROL).easing(EASE);
    transition(id, target, policy, window, cx)
}

/// Slides a part of a control to `place`, in logical pixels. The same as [`ease_control`], but
/// slower, as it goes further.
pub fn ease_slide(
    id: impl Into<TransitionId>,
    place: f32,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let policy = Transition::new(SLOW).easing(EASE);
    transition(id, place, policy, window, cx)
}

/// Fades `element` in, when it takes the place of something else. Keyed by `id` as [`rise_in`].
pub fn fade_in<E>(element: E, id: impl Into<ElementId>) -> AnimationElement<E>
where
    E: IntoElement + Styled + 'static,
{
    element.with_animation(
        id,
        Animation::new(ENTRANCE).with_easing(|progress| EASE.sample(progress)),
        |element, delta| element.opacity(delta),
    )
}

/// Shows content that is replaced from time to time: whole, or dimmed while it is `outdated` and
/// its successor is awaited. The successor, under an `id` of its own, comes in from there, so that
/// the place is never empty.
pub fn successive<E>(element: E, id: impl Into<ElementId>, is_outdated: bool) -> AnimationElement<E>
where
    E: IntoElement + Styled + 'static,
{
    let id = id.into();
    let ease = |duration| Animation::new(duration).with_easing(|progress| EASE.sample(progress));
    if is_outdated {
        // A single step, so that nothing is drawn again while it waits.
        let wait = Animation::new(DIM_DELAY).with_steps(1);
        let stages = vec![wait, ease(CONTROL)];
        element.with_animations((id, "outdated"), stages, |element, stage, delta| {
            let dimmed = if stage == 0 { 0. } else { delta };
            element.opacity(1. - (1. - DIMMED) * dimmed)
        })
    } else {
        element.with_animation(id, ease(ENTRANCE), |element, delta| {
            element.opacity(DIMMED + (1. - DIMMED) * delta)
        })
    }
}

/// Makes `element` breathe while what it stands for loads. It redraws the current view until it
/// goes away, so use it in a cached view.
pub fn pulse<E>(element: E, id: impl Into<ElementId>) -> AnimationElement<E>
where
    E: IntoElement + Styled + 'static,
{
    element.with_animation(
        id,
        Animation::new(PULSE)
            .repeat_synced()
            .with_steps(PULSE_STEPS)
            .with_easing(ease_in_out),
        |element, delta| element.opacity(1. - PULSE_DEPTH * (1. - (2. * delta - 1.).abs())),
    )
}

/// How something that comes and goes does so.
pub fn entrance() -> Transition {
    Transition::new(ENTRANCE).easing(EASE)
}

/// Fades `element` in while it rises the last few pixels to its place, when it first appears.
/// Give each state its own `id`: a new one plays again, the same one stays put. The offset is
/// relative, so nothing around moves.
pub fn rise_in<E>(element: E, id: impl Into<ElementId>) -> AnimationElement<E>
where
    E: IntoElement + Styled + 'static,
{
    element.with_animation(
        id,
        Animation::new(ENTRANCE).with_easing(|progress| EASE.sample(progress)),
        |element, delta| {
            element
                .relative()
                .top(px(RISE * (1. - delta)))
                .opacity(delta)
        },
    )
}
