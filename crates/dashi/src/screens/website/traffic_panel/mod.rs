//! The panel of the chart: the Visitors and Views of the Website over the Period. It asks for
//! them, and has its own loading and failure states.

mod chart;
mod plot;
mod series;
mod tooltip;

use std::{rc::Rc, sync::Arc};

use gpui_kit::{
    AnyElement, App, Context, Div, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled as _, Subscription, Task, TestSupportExt as _, Window,
    component::{h_flex, label::Label},
    div, px, relative, rgb,
};
use umami::{Client, Error, TrafficPoint, Unit};

use super::{super::failure::Failure, panel_state::PanelState, period_choice::PeriodChoice};
use crate::{
    components::{PANEL_FRAME_HEIGHT, panel, placeholder},
    connections::ask_server,
    environment::Environment,
    format,
    refresh::{Part, Refresh, RefreshRequested},
    theme::{
        motion::{pulse, successive},
        palette::Palette,
        typography::Typography as _,
    },
};
use chart::Chart;
use plot::TrafficPlot;
use series::legend;

const HEADER_HEIGHT: f32 = 20.;
const HEADER_GAP: f32 = 16.;
const TITLE_SIZE: f32 = 15.;
/// The plot with its axes.
const CHART_HEIGHT: f32 = 256.;
/// The places of the axes, beside the plot and under it.
const VALUE_AXIS_WIDTH: f32 = 44.;
const TIME_AXIS_HEIGHT: f32 = 26.;
/// Between the values and the plot.
const VALUE_GAP: f32 = 8.;
const TICK_HEIGHT: f32 = 16.;
/// Wide enough for any tick of the time axis.
const TICK_WIDTH: f32 = 56.;

/// What the panel is called in the refreshes of the page.
const PART: Part = "traffic";

type State = PanelState<Rc<Chart>>;

/// A cached view: the pointer moving over the chart redraws nothing else.
pub struct TrafficPanel {
    client: Arc<Client>,
    website_id: String,
    chosen: Entity<PeriodChoice>,
    refresh: Entity<Refresh>,
    state: State,
    /// The last request. A new one takes its place and cancels it.
    request: Option<Task<()>>,
    _changes: [Subscription; 2],
}

impl TrafficPanel {
    /// The panel of the Website `website_id`, over the Period `chosen` at any time. It asks again
    /// with each `refresh`.
    pub fn new(
        client: Arc<Client>,
        website_id: String,
        chosen: Entity<PeriodChoice>,
        refresh: Entity<Refresh>,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut panel = Self {
            client,
            website_id,
            _changes: [
                cx.observe(&chosen, |panel, _, cx| panel.load(cx)),
                cx.subscribe(&refresh, |panel, _, _: &RefreshRequested, cx| panel.ask(cx)),
            ],
            chosen,
            refresh,
            state: State::Loading,
            request: None,
        };
        panel.load(cx);
        panel
    }

    pub fn layout() -> StyleRefinement {
        let height = PANEL_FRAME_HEIGHT + HEADER_HEIGHT + HEADER_GAP + CHART_HEIGHT;
        StyleRefinement::default()
            .flex_none()
            .w_full()
            .h(px(height))
    }

    /// Loads what the user just asked to see.
    fn load(&mut self, cx: &mut Context<Self>) {
        self.state.expect_answer();
        self.ask(cx);
        cx.notify();
    }

    /// Loads again after a failure, with the rest of the page unless it still loads.
    fn try_again(&mut self, cx: &mut Context<Self>) {
        if self.refresh.read(cx).is_loading() {
            self.load(cx);
            return;
        }
        self.state.expect_answer();
        self.refresh.update(cx, Refresh::request);
        cx.notify();
    }

    /// Asks for the traffic over the Period chosen, up to now.
    fn ask(&mut self, cx: &mut Context<Self>) {
        let (client, website_id) = (self.client.clone(), self.website_id.clone());
        let choice = *self.chosen.read(cx);
        let period = choice.ending(&Environment::now(cx));
        let unit = period.unit();
        self.refresh
            .update(cx, |refresh, cx| refresh.begin(PART, cx));
        self.request = Some(ask_server(
            async move { client.traffic(&website_id, &period).await },
            move |panel: &mut Self, answer, cx| panel.receive(answer, choice, unit, cx),
            cx,
        ));
    }

    fn receive(
        &mut self,
        answer: Result<Vec<TrafficPoint>, Error>,
        choice: PeriodChoice,
        unit: Unit,
        cx: &mut Context<Self>,
    ) {
        let chart = answer.map(|points| Rc::new(Chart::new(&points, choice, unit)));
        let failure = "Couldn’t load the chart";
        let outcome = self.state.receive(chart, choice, failure, cx);
        self.refresh
            .update(cx, |refresh, cx| refresh.settle(PART, outcome, cx));
    }

    fn failed(failure: &Failure, cx: &mut Context<Self>) -> AnyElement {
        let try_again = cx.listener(|panel, _, _, cx| panel.try_again(cx));
        failure.message(try_again, cx).into_any_element()
    }
}

impl Render for TrafficPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = match &self.state {
            State::Loading => loading(cx),
            State::Loaded(choice, chart) => {
                let is_outdated = choice != self.chosen.read(cx);
                let id = ("chart", *choice as usize);
                successive(loaded(chart, cx), id, is_outdated).into_any_element()
            }
            State::Failed(failure) => Self::failed(failure, cx),
        };
        panel(cx)
            .gap(px(HEADER_GAP))
            .child(header(cx))
            .child(div().flex_none().h(px(CHART_HEIGHT)).child(content))
    }
}

fn header(cx: &App) -> impl IntoElement + use<> {
    h_flex()
        .flex_none()
        .h(px(HEADER_HEIGHT))
        .justify_between()
        .child(Label::new("Traffic").display_text(TITLE_SIZE))
        .child(legend(cx))
}

fn loading(cx: &App) -> AnyElement {
    let chart = div()
        .id("loading")
        .role(Role::ProgressIndicator)
        .aria_label("Loading the chart")
        .test_support()
        .child(placeholder(0., CHART_HEIGHT, cx).w_full());
    pulse(div().child(chart), "pulse").into_any_element()
}

fn loaded(chart: &Rc<Chart>, cx: &App) -> Div {
    let plot = div()
        .id("chart")
        .role(Role::Image)
        .aria_label(chart.description)
        .test_support()
        .absolute()
        .top_0()
        .bottom(px(TIME_AXIS_HEIGHT))
        .left(px(VALUE_AXIS_WIDTH))
        .right_0()
        .child(TrafficPlot::new(chart.clone()));
    div()
        .relative()
        .size_full()
        .child(value_axis(chart, cx))
        .child(time_axis(chart, cx))
        .child(plot)
}

/// The value of each line of the grid, beside it.
fn value_axis(chart: &Chart, cx: &App) -> impl IntoElement + use<> {
    let ticks = chart.levels().map(|level| {
        tick(format::number(level), cx)
            .right_0()
            .top(relative(1. - chart.height_of(level)))
            .mt(px(-TICK_HEIGHT / 2.))
    });
    div()
        .absolute()
        .top_0()
        .bottom(px(TIME_AXIS_HEIGHT))
        .left_0()
        .w(px(VALUE_AXIS_WIDTH - VALUE_GAP))
        .children(ticks)
}

/// The dates and times, each under its point.
fn time_axis(chart: &Chart, cx: &App) -> impl IntoElement + use<> {
    let ticks = chart.ticks.iter().map(|(index, text)| {
        tick(text.clone(), cx)
            .left(relative(chart.position_of(*index)))
            .ml(px(-TICK_WIDTH / 2.))
            .w(px(TICK_WIDTH))
            .text_center()
    });
    div()
        .absolute()
        .bottom_0()
        .h(px(TICK_HEIGHT))
        .left(px(VALUE_AXIS_WIDTH + plot::INSET))
        .right(px(plot::INSET))
        .children(ticks)
}

/// A text of an axis, to be placed along it.
fn tick(text: SharedString, cx: &App) -> Div {
    div().absolute().child(
        Label::new(text.clone())
            .id(text)
            .whitespace_nowrap()
            .axis_text()
            .text_color(rgb(Palette::of(cx).text_muted)),
    )
}
