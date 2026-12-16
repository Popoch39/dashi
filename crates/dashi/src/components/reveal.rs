//! Content that comes and goes: its place opens and closes, so that what is around slides instead
//! of jumping.

use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    Styled as _, Window,
    base::{MotionReveal, Presence, PresencePhase},
    div,
};

use crate::theme::motion::entrance;

/// Draws `content` in a place that opens when it comes and closes when it goes, still showing what
/// it was. Nothing is left once closed, so the space around the content belongs inside `draw`.
///
/// It animates, so call it in a cached view.
pub fn reveal<T, E>(
    id: impl Into<ElementId>,
    content: Option<T>,
    draw: impl FnOnce(T, &mut App) -> E,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement>
where
    T: Clone + 'static,
    E: IntoElement,
{
    let id = id.into();
    let presence = Presence::new((id.clone(), "presence"), content.is_some())
        .transition(entrance())
        .sample(window, cx);
    let latest = window.use_keyed_state((id.clone(), "latest"), cx, |_, _| None);
    if content.is_some() {
        latest.update(cx, |latest, _| *latest = content);
    }
    if !presence.should_render() {
        return None;
    }
    let latest = latest.read(cx).clone()?;
    let place = div()
        .w_full()
        .opacity(presence.progress)
        .child(draw(latest, cx));
    Some(if presence.phase == PresencePhase::Present {
        // As high as its content, whatever happens to it. Under the same id as while it moves, so
        // that the content keeps its state.
        div().id(id).w_full().child(place).into_any_element()
    } else {
        MotionReveal::new(id, presence.progress, place.into_any_element()).into_any_element()
    })
}
