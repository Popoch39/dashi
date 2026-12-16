//! The switch between the Periods.

use gpui_kit::{
    Context, Entity, IntoElement, Render, StyleRefinement, Styled as _, Subscription, Window, px,
};

use super::period_choice::PeriodChoice;
use crate::components::Segmented;

/// Wide enough for any Period.
const OPTION_WIDTH: f32 = 76.;

/// A cached view, since the switch animates.
pub struct PeriodSwitch {
    chosen: Entity<PeriodChoice>,
    _changes: Subscription,
}

impl PeriodSwitch {
    pub fn new(chosen: Entity<PeriodChoice>, cx: &mut Context<Self>) -> Self {
        Self {
            _changes: cx.observe(&chosen, |_, _, cx| cx.notify()),
            chosen,
        }
    }

    pub fn layout() -> StyleRefinement {
        let width = Segmented::width(PeriodChoice::ALL.len(), OPTION_WIDTH);
        StyleRefinement::default()
            .flex_none()
            .w(px(width))
            .h(px(Segmented::HEIGHT))
    }
}

impl Render for PeriodSwitch {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let current = *self.chosen.read(cx);
        let number = PeriodChoice::ALL.iter().position(|one| *one == current);
        let chosen = self.chosen.clone();
        Segmented::new(
            "period",
            "Period",
            PeriodChoice::ALL.map(PeriodChoice::label),
            number.unwrap_or_default(),
            OPTION_WIDTH,
            move |number, _, cx| PeriodChoice::ALL[number].choose(&chosen, cx),
        )
    }
}
