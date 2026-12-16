//! The panel of the Key figures. It asks for them, and has its own loading state.

use std::sync::Arc;

use gpui_kit::{
    AnyElement, App, Context, Div, InteractiveElement as _, IntoElement, ParentElement as _,
    Pixels, Render, Role, StatefulInteractiveElement as _, StyleRefinement, Styled as _, Task,
    TestSupportExt as _, Window,
    component::{label::Label, v_flex},
    div, px, rgb,
};
use umami::{Client, ComparedKeyFigures, Error, Period};

use super::{
    figure::Figure,
    figure_cell::{self, figure_cell, loading_cell},
};
use crate::{
    environment::Environment,
    services::runtime_bridge::RuntimeBridge,
    theme::{
        metrics::{RADIUS_PANEL, resting_shadow},
        motion::{fade_in, pulse},
        palette::Palette,
        typography::Typography as _,
    },
};

/// How many Key figures there are.
const COUNT: u16 = 5;
/// Below these widths of the window, the Key figures wrap.
const WIDE_WINDOW: Pixels = px(720.);
const NARROW_WINDOW: Pixels = px(480.);

const PADDING_X: f32 = 20.;
const PADDING_Y: f32 = 18.;
const BORDER: f32 = 1.;
const COLUMN_GAP: f32 = 16.;
const ROW_GAP: f32 = 20.;
const CAPTION_GAP: f32 = 14.;
const CAPTION_HEIGHT: f32 = 17.;

enum State {
    Loading,
    Loaded([Figure; COUNT as usize]),
}

/// A cached view: it redraws when its figures change, and only then.
pub struct KeyFiguresPanel {
    client: Arc<Client>,
    website_id: String,
    state: State,
    /// The last request. A new one takes its place and cancels it.
    _request: Task<()>,
}

impl KeyFiguresPanel {
    pub fn new(client: Arc<Client>, website_id: String, cx: &mut Context<Self>) -> Self {
        let request = Self::request(client.clone(), website_id.clone(), cx);
        Self {
            client,
            website_id,
            state: State::Loading,
            _request: request,
        }
    }

    /// As tall as its rows, which depend on the width of the window.
    pub fn layout(window: &Window) -> StyleRefinement {
        let rows = f32::from(COUNT.div_ceil(columns(window)));
        let figures = rows * figure_cell::HEIGHT + (rows - 1.) * ROW_GAP;
        let height = 2. * (BORDER + PADDING_Y) + figures + CAPTION_GAP + CAPTION_HEIGHT;
        StyleRefinement::default()
            .flex_none()
            .w_full()
            .h(px(height))
    }

    fn request(client: Arc<Client>, website_id: String, cx: &mut Context<Self>) -> Task<()> {
        let period = Period::last_7_days(&Environment::now(cx));
        RuntimeBridge::load(
            async move { client.key_figures(&website_id, &period).await },
            Self::receive,
            cx,
        )
    }

    fn receive(&mut self, answer: Result<ComparedKeyFigures, Error>, cx: &mut Context<Self>) {
        if let Ok(figures) = answer {
            self.state = State::Loaded(Figure::all(&figures));
            cx.notify();
        }
    }
}

impl Render for KeyFiguresPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let columns = columns(window);
        v_flex()
            .size_full()
            .px(px(PADDING_X))
            .py(px(PADDING_Y))
            .rounded(px(RADIUS_PANEL))
            .border(px(BORDER))
            .border_color(rgb(palette.border))
            .bg(rgb(palette.surface))
            .shadow(resting_shadow(cx))
            .child(match &self.state {
                State::Loading => loading(columns, cx),
                State::Loaded(figures) => loaded(figures, columns, cx),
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

fn loaded(figures: &[Figure], columns: u16, cx: &App) -> AnyElement {
    let cells = grid(columns).children(figures.iter().map(|figure| figure_cell(figure, cx)));
    let caption = Label::new("Compared with the previous 7 days")
        .truncate()
        .small_text()
        .text_color(rgb(Palette::of(cx).text_muted));
    let content = v_flex().gap(px(CAPTION_GAP)).child(cells).child(caption);
    fade_in(content, "figures").into_any_element()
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
