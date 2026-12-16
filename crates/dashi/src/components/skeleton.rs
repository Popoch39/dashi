//! A block that pulses in the place of something that loads.

use std::{f32::consts::TAU, time::Duration};

use gpui_kit::{
    Animation, AnimationExt as _, App, IntoElement, RenderOnce, Styled as _, Window, div, px, rgb,
};

use crate::theme::palette::Palette;

const PULSE: Duration = Duration::from_millis(1400);
/// How many times the pulse redraws. 30 a second: its opacity moves too little to tell it from
/// the rate of the screen.
const STEPS: usize = 42;
const RADIUS: f32 = 6.;
/// How faint the block gets.
const FAINTEST: f32 = 0.5;

/// A block of the size of what it stands for. It redraws the view it is in while it shows, so it
/// belongs in a cached one. All of them pulse together: the view wakes once for all its blocks.
#[derive(IntoElement)]
pub struct Skeleton {
    /// All the width there is when none.
    width: Option<f32>,
    height: f32,
}

impl Skeleton {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            width: Some(width),
            height,
        }
    }

    /// Takes the width its row leaves.
    pub fn wide(height: f32) -> Self {
        Self {
            width: None,
            height,
        }
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let block = match self.width {
            Some(width) => div().flex_none().w(px(width)),
            None => div().flex_1().min_w_0(),
        };
        block
            .h(px(self.height))
            .rounded(px(RADIUS))
            .bg(rgb(Palette::of(cx).skeleton))
            .with_animation(
                "skeleton",
                Animation::new(PULSE).repeat_synced().with_steps(STEPS),
                |block, progress| block.opacity(opacity(progress)),
            )
    }
}

/// How opaque a block is `progress` of the way through a pulse, which starts and ends opaque.
fn opacity(progress: f32) -> f32 {
    let fade = (1. - (progress * TAU).cos()) / 2.;
    1. - (1. - FAINTEST) * fade
}
