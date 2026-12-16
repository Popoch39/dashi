//! A Website in the list of Home.

use gpui_kit::{
    App, ClickEvent, FocusHandle, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    Styled as _, TestSupportExt as _, Window,
    component::{label::Label, v_flex},
    prelude::FluentBuilder as _,
    px, rgb,
};
use umami::Website;

use crate::theme::{palette::Palette, typography::Typography as _};

const NAME_SIZE: f32 = 14.;

type OpenHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

#[derive(IntoElement)]
pub struct WebsiteRow {
    id: SharedString,
    name: SharedString,
    domain: Option<SharedString>,
    focus_handle: FocusHandle,
    first: bool,
    on_open: Option<OpenHandler>,
}

impl WebsiteRow {
    pub fn new(website: &Website, focus_handle: &FocusHandle) -> Self {
        Self {
            id: website.id.clone().into(),
            name: website.name.clone().into(),
            domain: website.domain.clone().map(SharedString::from),
            focus_handle: focus_handle.clone(),
            first: false,
            on_open: None,
        }
    }

    /// The first row has no line above it.
    pub fn first(mut self, first: bool) -> Self {
        self.first = first;
        self
    }

    pub fn on_open(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for WebsiteRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = Palette::of(cx);
        v_flex()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.name.clone())
            .test_support()
            .track_focus(&self.focus_handle.tab_stop(true))
            .when_some(self.on_open, |row, handler| row.on_click(handler))
            .hover(|row| row.bg(rgb(palette.well)))
            .focus_visible(|row| row.bg(rgb(palette.hover)))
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
