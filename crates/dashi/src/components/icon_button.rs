//! A button that is only an icon. Its fill eases in under the pointer and gives in under a press. It
//! can open a menu, and keeps its fill while the menu is open.

use gpui_kit::{
    App, ClickEvent, Div, ElementId, Hsla, InteractiveElement, Interactivity, IntoElement,
    ParentElement as _, RenderOnce, Role, SharedString, Stateful, StatefulInteractiveElement as _,
    StyleRefinement, Styled, TestSupportExt as _, Transformation, Window,
    assets::IconName,
    component::{Icon, Selectable, label::Label, menu::DropdownMenu, tooltip::Tooltip},
    div, percentage,
    prelude::FluentBuilder as _,
    px, rgb,
};

use super::control::Control;
use crate::theme::{metrics::RADIUS_CONTROL, palette::Palette};

const ICON_SIZE: f32 = 16.;

type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// It animates, so it belongs in a cached view, unless it is seldom there.
#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    base: Stateful<Div>,
    label: SharedString,
    icon: IconName,
    size: f32,
    /// How far the icon is turned, as a share of a turn.
    turned: f32,
    /// Whether the menu it opens is open.
    is_open: bool,
    on_click: Option<ClickHandler>,
}

impl IconButton {
    /// A square button of `size` logical pixels. `label` names it, in a tooltip too.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        icon: IconName,
        size: f32,
    ) -> Self {
        let id = id.into();
        Self {
            base: div().id(id.clone()),
            id,
            label: label.into(),
            icon,
            size,
            turned: 0.,
            is_open: false,
            on_click: None,
        }
    }

    /// Turns the icon clockwise by `share` of a turn.
    pub fn turned(mut self, share: f32) -> Self {
        self.turned = share;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl Styled for IconButton {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl InteractiveElement for IconButton {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

/// A menu marks the button that opens it as selected while it is open.
impl Selectable for IconButton {
    fn selected(mut self, selected: bool) -> Self {
        self.is_open = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.is_open
    }
}

impl DropdownMenu for IconButton {}

impl RenderOnce for IconButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let control = Control::track(&self.id, window, cx);
        let palette = Palette::of(cx);
        let icon_color = rgb(palette.text_strong);
        let fill: Hsla = rgb(palette.hover).into();
        let is_filled = self.is_open || control.hovered(cx);
        // Transparent as the fill itself, so that only its opacity eases.
        let fill = if is_filled { fill } else { fill.opacity(0.) };
        let surface = control.surface(fill, None, RADIUS_CONTROL, true, window, cx);

        let tooltip = self.label.clone();
        control
            .attach(self.base)
            .role(Role::Button)
            .aria_label(self.label)
            .test_support()
            .track_focus(&control.focus_handle().clone().tab_stop(true))
            // It would stay over the menu.
            .when(!self.is_open, |button| {
                button.tooltip(move |window, cx| {
                    // A label, as the tests read no other text.
                    let label = tooltip.clone();
                    Tooltip::element(move |_, _| Label::new(label.clone())).build(window, cx)
                })
            })
            .when_some(self.on_click, |button, handler| button.on_click(handler))
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(self.size))
            .child(surface)
            .child(
                Icon::new(self.icon)
                    .transform(Transformation::rotate(percentage(self.turned)))
                    .size(px(ICON_SIZE))
                    .text_color(icon_color),
            )
    }
}
