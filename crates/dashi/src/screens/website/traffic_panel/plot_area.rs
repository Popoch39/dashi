//! The place of the curves, over the frame of the chart: the one part that follows the pointer.

use gpui_kit::{
    Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _, Render, Role,
    StatefulInteractiveElement as _, StyleRefinement, Styled as _, Subscription,
    TestSupportExt as _, Window, div, px,
};

use super::{
    super::panel_state::PanelState, HEADER_GAP, HEADER_HEIGHT, TIME_AXIS_HEIGHT, TrafficLoader,
    VALUE_AXIS_WIDTH, plot::TrafficPlot,
};
use crate::{
    components::{PANEL_INSET_X, PANEL_INSET_Y},
    theme::motion::successive,
};

/// A cached view beside the frame rather than inside it: redrawing a view redraws every view
/// around it, and the pointer moves a lot. Empty until the chart is there.
pub struct PlotArea {
    loader: Entity<TrafficLoader>,
    _changes: Subscription,
}

impl PlotArea {
    pub fn new(loader: Entity<TrafficLoader>, cx: &mut Context<Self>) -> Self {
        Self {
            _changes: cx.observe(&loader, |_, _, cx| cx.notify()),
            loader,
        }
    }

    /// Between the axes of the panel.
    pub fn layout() -> StyleRefinement {
        StyleRefinement::default()
            .absolute()
            .top(px(PANEL_INSET_Y + HEADER_HEIGHT + HEADER_GAP))
            .bottom(px(PANEL_INSET_Y + TIME_AXIS_HEIGHT))
            .left(px(PANEL_INSET_X + VALUE_AXIS_WIDTH))
            .right(px(PANEL_INSET_X))
    }
}

impl Render for PlotArea {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let loader = self.loader.read(cx);
        let plot = match loader.state() {
            PanelState::Loaded(choice, chart) => {
                let plot = div()
                    .id("chart")
                    .role(Role::Image)
                    .aria_label(chart.description)
                    .test_support()
                    .size_full()
                    .child(TrafficPlot::new(chart.clone()));
                let id = ("plot", *choice as usize);
                Some(successive(plot, id, loader.is_outdated(*choice, cx)))
            }
            PanelState::Loading | PanelState::Failed(_) => None,
        };
        div().size_full().children(plot)
    }
}
