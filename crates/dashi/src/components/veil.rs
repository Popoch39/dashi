//! What a new screen comes out of.

use gpui_kit::{
    App, Context, IntoElement, Render, StyleRefinement, Styled as _, Window, div,
    prelude::FluentBuilder as _, rgb,
};

use crate::theme::{motion::Entrance, palette::Palette};

/// Covers the whole window with its ground, then clears. Fading the screen itself would draw all
/// its cached views again on every frame: this is the only view that does. The pointer goes through
/// it.
pub struct Veil {
    entrance: Entrance,
}

impl Veil {
    /// Over a screen that shows up now.
    pub fn new(cx: &App) -> Self {
        Self {
            entrance: Entrance::of_content(cx),
        }
    }

    /// Covers the screen that takes the place of another, and clears again.
    pub fn replay(&mut self, cx: &mut Context<Self>) {
        self.entrance = Entrance::of_content(cx);
        cx.notify();
    }

    pub fn layout() -> StyleRefinement {
        StyleRefinement::default()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
    }
}

impl Render for Veil {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let cleared = self.entrance.progress(window, cx);
        div().size_full().when(cleared < 1., |veil| {
            veil.bg(rgb(Palette::of(cx).window)).opacity(1. - cleared)
        })
    }
}
