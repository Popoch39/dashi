//! How the interface moves: how long a change takes and how it eases, so that every screen moves
//! alike. gpui ends each of these at once when the system asks for reduced motion.

use std::time::Duration;

use gpui_kit::{
    Animation, AnimationElement, AnimationExt as _, App, ElementId, IntoElement, Styled, Window,
    base::{Easing, Interpolate, Transition, TransitionId, transition},
    px,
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
/// The slowest change, for gpui-kit's larger motions.
pub const SLOW: Duration = Duration::from_millis(260);

/// How far below its place something starts as it rises in, in logical pixels.
const RISE: f32 = 8.;

/// Eases a value of a control, such as its fill, towards `target`. Keyed by `id`. It notifies the
/// current view on every frame of the change, so call it in a cached view.
pub fn ease_control<T>(
    id: impl Into<TransitionId>,
    target: T,
    window: &mut Window,
    cx: &mut App,
) -> T
where
    T: Interpolate + PartialEq + 'static,
{
    let policy = Transition::new(CONTROL).easing(EASE);
    transition(id, target, policy, window, cx)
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
