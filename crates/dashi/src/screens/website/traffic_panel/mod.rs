//! The panel of the chart: the Traffic of the Website. It loads it, and has its own loading and
//! failure states.

mod chart;
mod frame;
mod plot;
mod plot_area;
mod series;
mod tooltip;

use std::sync::Arc;

use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, StyleRefinement,
    Styled as _, Window, div, px,
};
use umami::{Client, Error, Period};

use super::{
    panel_loader::{PanelContent, PanelLoader, PanelSource},
    period_choice::PeriodChoice,
};
use crate::{components::PANEL_FRAME_HEIGHT, refresh::Part};
use chart::Chart;
use frame::TrafficFrame;
use plot_area::PlotArea;

const HEADER_HEIGHT: f32 = 20.;
const HEADER_GAP: f32 = 16.;
/// The plot with its axes.
const CHART_HEIGHT: f32 = 256.;
/// The places of the axes, beside the plot and under it.
const VALUE_AXIS_WIDTH: f32 = 44.;
const TIME_AXIS_HEIGHT: f32 = 26.;
const HEIGHT: f32 = PANEL_FRAME_HEIGHT + HEADER_HEIGHT + HEADER_GAP + CHART_HEIGHT;

type TrafficLoader = PanelLoader<Arc<Chart>>;

impl PanelContent for Arc<Chart> {
    const PART: Part = "traffic";
    const FAILURE: &'static str = "Couldn’t load the chart";

    async fn ask(
        client: Arc<Client>,
        website_id: String,
        choice: PeriodChoice,
        period: Period,
    ) -> Result<Self, Error> {
        let points = client.traffic(&website_id, &period).await?;
        Ok(Arc::new(Chart::new(&points, choice, period.unit())))
    }
}

/// Not a cached view, but two that are, one over the other.
pub struct TrafficPanel {
    frame: Entity<TrafficFrame>,
    plot: Entity<PlotArea>,
}

impl TrafficPanel {
    pub fn new(source: PanelSource, cx: &mut Context<Self>) -> Self {
        let loader = cx.new(|cx| PanelLoader::new(source, cx));
        Self {
            frame: cx.new(|cx| TrafficFrame::new(loader.clone(), cx)),
            plot: cx.new(|cx| PlotArea::new(loader, cx)),
        }
    }
}

impl Render for TrafficPanel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let frame = StyleRefinement::default().size_full();
        div()
            .relative()
            .flex_none()
            .w_full()
            .h(px(HEIGHT))
            .child(self.frame.clone().cached(frame))
            .child(self.plot.clone().cached(PlotArea::layout()))
    }
}
