//! A Website in the list of Home.

use gpui_kit::{
    App, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _, RenderOnce,
    SharedString, Styled as _, Window,
    component::{label::Label, v_flex},
    prelude::FluentBuilder as _,
    px, rgb,
};
use umami::Website;

use crate::theme::{palette::Palette, typography::Typography as _};

const NAME_SIZE: f32 = 14.;

#[derive(IntoElement)]
pub struct WebsiteRow {
    id: SharedString,
    name: SharedString,
    domain: Option<SharedString>,
    first: bool,
}

impl WebsiteRow {
    pub fn new(website: &Website) -> Self {
        Self {
            id: website.id.clone().into(),
            name: website.name.clone().into(),
            domain: website.domain.clone().map(SharedString::from),
            first: false,
        }
    }

    /// The first row has no line above it.
    pub fn first(mut self, first: bool) -> Self {
        self.first = first;
        self
    }
}

impl RenderOnce for WebsiteRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = Palette::of(cx);
        v_flex()
            .id(self.id)
            .w_full()
            .gap(px(2.))
            .py(px(12.))
            .px(px(20.))
            .when(!self.first, |row| {
                row.border_t_1().border_color(rgb(palette.border_soft))
            })
            .child(
                Label::new(self.name)
                    .truncate()
                    .body_text()
                    .text_size(px(NAME_SIZE))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .when_some(self.domain, |row, domain| {
                row.child(
                    Label::new(domain)
                        .truncate()
                        .small_text()
                        .text_color(rgb(palette.text_muted)),
                )
            })
    }
}
