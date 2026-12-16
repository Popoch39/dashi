//! The panel of the Key figures. It asks for them, and has its own loading and failure states.

use std::sync::Arc;

use gpui_kit::{
    AnyElement, App, Context, Div, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Render, Role, StatefulInteractiveElement as _, StyleRefinement,
    Styled as _, Subscription, Task, TestSupportExt as _, Window,
    component::{label::Label, v_flex},
    div, px, rgb,
};
use umami::{Client, ComparedKeyFigures, Error};

use super::{
    super::failure::Failure,
    figure::Figure,
    figure_cell::{self, figure_cell, loading_cell},
    panel_state::PanelState,
    period_choice::PeriodChoice,
};
use crate::{
    components::{PANEL_FRAME_HEIGHT, panel},
    connections::ask_server,
    environment::Environment,
    refresh::{Part, Refresh, RefreshRequested},
    theme::{
        motion::{pulse, successive},
        palette::Palette,
        typography::Typography as _,
    },
};

/// How many Key figures there are.
const COUNT: u16 = 5;
/// Below these widths of the window, the Key figures wrap.
const WIDE_WINDOW: Pixels = px(720.);
const NARROW_WINDOW: Pixels = px(480.);

const COLUMN_GAP: f32 = 16.;
const ROW_GAP: f32 = 20.;
const CAPTION_GAP: f32 = 14.;
const CAPTION_HEIGHT: f32 = 17.;

/// What the panel is called in the refreshes of the page.
const PART: Part = "key figures";

type State = PanelState<Box<[Figure; COUNT as usize]>>;

/// A cached view: it redraws when its figures change, and only then.
pub struct KeyFiguresPanel {
    client: Arc<Client>,
    website_id: String,
    chosen: Entity<PeriodChoice>,
    refresh: Entity<Refresh>,
    state: State,
    /// The last request. A new one takes its place and cancels it.
    request: Option<Task<()>>,
    _changes: [Subscription; 2],
}

impl KeyFiguresPanel {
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

    /// As tall as its rows, which depend on the width of the window.
    pub fn layout(window: &Window) -> StyleRefinement {
        let rows = f32::from(COUNT.div_ceil(columns(window)));
        let figures = rows * figure_cell::HEIGHT + (rows - 1.) * ROW_GAP;
        let height = PANEL_FRAME_HEIGHT + figures + CAPTION_GAP + CAPTION_HEIGHT;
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

    /// Asks for the figures of the Period chosen, up to now.
    fn ask(&mut self, cx: &mut Context<Self>) {
        let (client, website_id) = (self.client.clone(), self.website_id.clone());
        let choice = *self.chosen.read(cx);
        let period = choice.ending(&Environment::now(cx));
        self.refresh
            .update(cx, |refresh, cx| refresh.begin(PART, cx));
        self.request = Some(ask_server(
            async move { client.key_figures(&website_id, &period).await },
            move |panel: &mut Self, answer, cx| panel.receive(answer, choice, cx),
            cx,
        ));
    }

    fn receive(
        &mut self,
        answer: Result<ComparedKeyFigures, Error>,
        choice: PeriodChoice,
        cx: &mut Context<Self>,
    ) {
        let figures = answer.map(|figures| Box::new(Figure::all(&figures)));
        let failure = "Couldn’t load the key figures";
        let outcome = self.state.receive(figures, choice, failure, cx);
        self.refresh
            .update(cx, |refresh, cx| refresh.settle(PART, outcome, cx));
    }

    fn failed(failure: &Failure, cx: &mut Context<Self>) -> AnyElement {
        let try_again = cx.listener(|panel, _, _, cx| panel.try_again(cx));
        failure.message(try_again, cx).into_any_element()
    }
}

impl Render for KeyFiguresPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let columns = columns(window);
        panel(cx).child(match &self.state {
            State::Loading => loading(columns, cx),
            State::Loaded(choice, figures) => {
                let is_outdated = choice != self.chosen.read(cx);
                let content = loaded(figures.as_slice(), *choice, columns, cx);
                successive(content, ("figures", *choice as usize), is_outdated).into_any_element()
            }
            State::Failed(failure) => Self::failed(failure, cx),
        })
    }
}

fn loading(columns: u16, cx: &App) -> AnyElement {
    let cells = (0..COUNT).map(|_| loading_cell(cx));
    let cells = div()
        .id("loading")
        .role(Role::ProgressIndicator)
        .aria_label("Loading the key figures")
        .test_support()
        .child(grid(columns).children(cells));
    pulse(div().child(cells), "pulse").into_any_element()
}

fn loaded(figures: &[Figure], choice: PeriodChoice, columns: u16, cx: &App) -> Div {
    let cells = grid(columns).children(figures.iter().map(|figure| figure_cell(figure, cx)));
    let caption = Label::new(format!("Compared with the previous {}", choice.label()))
        .truncate()
        .small_text()
        .text_color(rgb(Palette::of(cx).text_muted));
    v_flex().gap(px(CAPTION_GAP)).child(cells).child(caption)
}

fn grid(columns: u16) -> Div {
    div()
        .grid()
        .grid_cols(columns)
        .gap_x(px(COLUMN_GAP))
        .gap_y(px(ROW_GAP))
}

/// How many Key figures fit side by side.
fn columns(window: &Window) -> u16 {
    match window.viewport_size().width {
        width if width >= WIDE_WINDOW => COUNT,
        width if width >= NARROW_WINDOW => 3,
        _ => 2,
    }
}
