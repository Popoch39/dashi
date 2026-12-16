//! The two series of the chart: what each is called and looks like.

use gpui_kit::{
    App, Hsla, IntoElement, ParentElement as _, Styled as _,
    component::{h_flex, label::Label},
    div, px, rgb,
};

use super::chart::Point;
use crate::theme::{palette::Palette, typography::Typography as _};

const SWATCH_SIZE: f32 = 10.;
const SWATCH_RADIUS: f32 = 3.;
const SWATCH_GAP: f32 = 6.;
const LEGEND_GAP: f32 = 16.;

#[derive(Clone, Copy)]
pub enum Series {
    Visitors,
    Views,
}

impl Series {
    /// In the order they are read. The chart draws the first one in front.
    pub const ALL: [Self; 2] = [Self::Visitors, Self::Views];

    pub fn label(self) -> &'static str {
        match self {
            Self::Visitors => "Visitors",
            Self::Views => "Views",
        }
    }

    pub fn value(self, point: &Point) -> u64 {
        match self {
            Self::Visitors => point.visitors,
            Self::Views => point.views,
        }
    }

    pub fn color(self, cx: &App) -> Hsla {
        let palette = Palette::of(cx);
        rgb(match self {
            Self::Visitors => palette.chart_visitors,
            Self::Views => palette.chart_views,
        })
        .into()
    }

    /// How opaque the area under the line is.
    pub fn wash(self) -> f32 {
        match self {
            Self::Visitors => 0.12,
            Self::Views => 0.08,
        }
    }

    /// Its name, after a sample of its colour.
    pub fn key(self, cx: &App) -> impl IntoElement + use<> {
        let swatch = div()
            .flex_none()
            .size(px(SWATCH_SIZE))
            .rounded(px(SWATCH_RADIUS))
            .bg(self.color(cx));
        h_flex().gap(px(SWATCH_GAP)).child(swatch).child(
            Label::new(self.label())
                .id(self.label())
                .small_text()
                .text_color(rgb(Palette::of(cx).text_secondary)),
        )
    }
}

pub fn legend(cx: &App) -> impl IntoElement + use<> {
    h_flex()
        .flex_none()
        .gap(px(LEGEND_GAP))
        .children(Series::ALL.map(|series| series.key(cx)))
}
