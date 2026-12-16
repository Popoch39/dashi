//! What surrounds the curves of the chart: the panel, its header and the axes. It stands for the
//! chart while that loads or when it fails.

use gpui_kit::{
    AnyElement, App, Context, Div, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, Role, SharedString, StatefulInteractiveElement as _, Styled as _,
    Subscription, TestSupportExt as _, Window,
    component::{h_flex, label::Label},
    div, px, relative, rgb,
};

use super::{
    super::{panel_loader::PanelLoader, panel_state::PanelState},
    CHART_HEIGHT, HEADER_GAP, HEADER_HEIGHT, TIME_AXIS_HEIGHT, TrafficLoader, VALUE_AXIS_WIDTH,
    chart::Chart,
    plot,
    series::legend,
};
use crate::{
    components::{panel, placeholder},
    format,
    theme::{
        motion::{pulse, successive},
        palette::Palette,
        typography::Typography as _,
    },
};

const TITLE_SIZE: f32 = 15.;
/// Between the values and the plot.
const VALUE_GAP: f32 = 8.;
const TICK_HEIGHT: f32 = 16.;
/// Wide enough for any tick of the time axis.
const TICK_WIDTH: f32 = 56.;

/// A cached view: it redraws when the chart changes, not when the pointer moves over it.
pub struct TrafficFrame {
    loader: Entity<TrafficLoader>,
    _changes: Subscription,
}

impl TrafficFrame {
    pub fn new(loader: Entity<TrafficLoader>, cx: &mut Context<Self>) -> Self {
        Self {
            _changes: cx.observe(&loader, |_, _, cx| cx.notify()),
            loader,
        }
    }
}

impl Render for TrafficFrame {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let loader = self.loader.read(cx);
        let content = match loader.state() {
            PanelState::Loading => loading(cx),
            PanelState::Loaded(choice, chart) => {
                let id = ("axes", *choice as usize);
                successive(axes(chart, cx), id, loader.is_outdated(*choice, cx)).into_any_element()
            }
            PanelState::Failed(failure) => PanelLoader::failed(&self.loader, failure, cx),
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

fn axes(chart: &Chart, cx: &App) -> Div {
    div()
        .relative()
        .size_full()
        .child(value_axis(chart, cx))
        .child(time_axis(chart, cx))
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
