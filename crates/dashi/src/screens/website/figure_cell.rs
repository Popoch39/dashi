//! A Key figure in its panel: the label, the value, and a chip for the change. An arrow gives the
//! direction of the change, so that it reads without its colour.

use gpui_kit::{
    App, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, Role,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _,
    assets::IconName,
    component::{Icon, h_flex, label::Label, v_flex},
    px, relative, rgb,
};

use super::figure::{Change, Comparison, Direction, Figure, Verdict};
use crate::{
    components::placeholder,
    theme::{palette::Palette, typography::Typography as _},
};

/// The height of a cell, whatever it holds.
pub const HEIGHT: f32 = 81.;
const GAP: f32 = 8.;
const VALUE_SIZE: f32 = 28.;
const CHIP_HEIGHT: f32 = 20.;
const CHIP_ICON_SIZE: f32 = 12.;

pub fn figure_cell(figure: &Figure, cx: &App) -> impl IntoElement + use<> {
    let palette = Palette::of(cx);
    v_flex()
        .id(figure.label)
        .role(Role::Group)
        .aria_label(figure.description.clone())
        .test_support()
        .h(px(HEIGHT))
        .min_w_0()
        .items_start()
        .gap(px(GAP))
        .child(
            Label::new(figure.label)
                .small_text()
                .text_color(rgb(palette.text_muted)),
        )
        .child(
            Label::new(figure.value.clone())
                .display_text(VALUE_SIZE)
                .line_height(relative(1.)),
        )
        .children(figure.comparison.as_ref().map(|comparison| {
            match comparison {
                Comparison::Change(change) => change_chip(change, palette).into_any_element(),
                Comparison::Note(note) => Label::new(note.clone())
                    .small_text()
                    .text_color(rgb(palette.text_muted))
                    .into_any_element(),
            }
        }))
}

fn change_chip(change: &Change, palette: &Palette) -> impl IntoElement + use<> {
    let (color, tint) = match change.verdict {
        Verdict::Good => (palette.good, palette.good_tint),
        Verdict::Bad => (palette.bad, palette.bad_tint),
        Verdict::Neutral => (palette.neutral, palette.neutral_tint),
    };
    let icon = match change.direction {
        Direction::Up => IconName::ArrowUp,
        Direction::Down => IconName::ArrowDown,
        Direction::Flat => IconName::Minus,
    };
    h_flex()
        .h(px(CHIP_HEIGHT))
        .pl(px(6.))
        .pr(px(8.))
        .gap(px(4.))
        .rounded_full()
        .bg(rgb(tint))
        .child(
            Icon::new(icon)
                .size(px(CHIP_ICON_SIZE))
                .text_color(rgb(color)),
        )
        .child(
            Label::new(change.amount.clone())
                .small_text()
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(color)),
        )
}

/// What holds the place of a cell while its Key figure loads.
pub fn loading_cell(cx: &App) -> impl IntoElement + use<> {
    v_flex()
        .h(px(HEIGHT))
        .gap(px(GAP))
        .child(placeholder(64., 10., cx).my(px(3.)))
        .child(placeholder(84., 26., cx).my(px(1.)))
        .child(placeholder(56., CHIP_HEIGHT, cx).rounded_full())
}
