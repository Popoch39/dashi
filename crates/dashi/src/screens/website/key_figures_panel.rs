//! The panel of the Key figures. It loads them, and has its own loading and failure states.

use std::sync::Arc;

use gpui_kit::{
    AnyElement, App, AppContext as _, Context, Div, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, Render, Role, StatefulInteractiveElement as _, StyleRefinement,
    Styled as _, Subscription, TestSupportExt as _, Window,
    component::{label::Label, v_flex},
    div, px, rgb,
};
use umami::{Client, Error, Period};

use super::{
    figure::Figure,
    figure_cell::{self, figure_cell, loading_cell},
    panel_loader::{PanelContent, PanelLoader, PanelSource},
    panel_state::PanelState,
    period_choice::PeriodChoice,
};
use crate::{
    components::{PANEL_FRAME_HEIGHT, panel},
    refresh::Part,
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

type KeyFigures = Box<[Figure; COUNT as usize]>;

impl PanelContent for KeyFigures {
    const PART: Part = "key figures";
    const FAILURE: &'static str = "Couldn’t load the key figures";

    async fn ask(
        client: Arc<Client>,
        website_id: String,
        _: PeriodChoice,
        period: Period,
    ) -> Result<Self, Error> {
        let figures = client.key_figures(&website_id, &period).await?;
        Ok(Box::new(Figure::all(&figures)))
    }
}

/// A cached view: it redraws when its figures change, and only then.
pub struct KeyFiguresPanel {
    loader: Entity<PanelLoader<KeyFigures>>,
    _changes: Subscription,
}

impl KeyFiguresPanel {
    pub fn new(source: PanelSource, cx: &mut Context<Self>) -> Self {
        let loader = cx.new(|cx| PanelLoader::new(source, cx));
        Self {
            _changes: cx.observe(&loader, |_, _, cx| cx.notify()),
            loader,
        }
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
}

impl Render for KeyFiguresPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let columns = columns(window);
        let loader = self.loader.read(cx);
        panel(cx).child(match loader.state() {
            PanelState::Loading => loading(columns, cx),
            PanelState::Loaded(choice, figures) => {
                let content = loaded(figures.as_slice(), *choice, columns, cx);
                let id = ("figures", *choice as usize);
                successive(content, id, loader.is_outdated(*choice, cx)).into_any_element()
            }
            PanelState::Failed(failure) => PanelLoader::failed(&self.loader, failure, cx),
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
