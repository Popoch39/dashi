//! Pictures of the app, drawn offscreen by the GPU: no window opens. For people to look at, so
//! nothing here checks anything.

use std::{
    env, fs,
    path::PathBuf,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

use dashi::app;
use gpui_kit::{
    AnyWindowHandle, App, HeadlessAppContext, InputEvent as _, MouseMoveEvent, Window,
    component::{Theme, ThemeMode},
    platform, point, px, size,
    test::{TestQueryExt as _, TestWindowExt as _},
};

use super::{Umami, machine::Machine};

/// Real time given to a real HTTP answer.
const PATIENCE: Duration = Duration::from_secs(10);

/// The app in front of a camera.
pub struct Studio {
    cx: HeadlessAppContext,
    window: AnyWindowHandle,
    pub umami: Umami,
    pub machine: Machine,
}

impl Studio {
    pub fn open() -> Self {
        Self::open_on(Machine::new(), Umami::start())
    }

    /// The app on `machine`, next to `umami`.
    pub fn open_on(machine: Machine, umami: Umami) -> Self {
        // The text system of the machine: the one of the tests draws nothing.
        let mut cx = HeadlessAppContext::with_platform(
            platform::current_platform(true).text_system(),
            Arc::new(gpui_kit::assets::Assets),
            platform::current_headless_renderer,
        );
        cx.allow_parking();
        let environment = machine.environment(cx.background_executor().clone());
        cx.update(|cx| {
            app::install(environment, cx).expect("the app starts");
            cx.set_reduce_motion(true);
            app::open(cx).detach();
        });
        cx.run_until_parked();
        let window = cx.update(|cx| cx.windows()[0]);
        let mut studio = Self {
            cx,
            window,
            umami,
            machine,
        };
        // As in the tests, it opens inactive.
        studio.act(|window, _| window.activate_window());
        studio
    }

    pub fn resize(&mut self, width: f32, height: f32) {
        self.act(|window, cx| {
            window.resize(size(px(width), px(height)));
            window.bounds_changed(cx);
        });
    }

    /// Types where the keyboard focus is.
    pub fn type_text(&mut self, text: &str) {
        self.act(|window, cx| window.input(text, cx));
    }

    pub fn press(&mut self, key: &str) {
        self.act(|window, cx| window.press(key, cx));
    }

    /// Puts the pointer over the control labelled `label`.
    pub fn hover(&mut self, label: &str) {
        self.hover_at(label, 0.5, 0.5);
    }

    /// Moves the pointer over the control labelled `label`, at `across` and `down`, shares of its
    /// width and height.
    pub fn hover_at(&mut self, label: &str, across: f32, down: f32) {
        self.act(|window, cx| {
            let bounds = window.find_by_label(label).bounds();
            let offset = point(bounds.size.width * across, bounds.size.height * down);
            let moved = MouseMoveEvent {
                position: bounds.origin + offset,
                ..MouseMoveEvent::default()
            };
            window.dispatch_event(moved.to_platform_input(), cx);
        });
    }

    /// Moves the keyboard focus on, until it is on the control labelled `label`.
    pub fn tab_to(&mut self, label: &str) {
        while self.act(|window, _| window.find_by_label(label).focused()) != Some(true) {
            self.press("tab");
        }
    }

    /// Fills the Connection form and submits it, from the keyboard.
    pub fn connect(&mut self) {
        let url = self.umami.url();
        self.type_text(&url);
        self.press("tab");
        self.type_text(Umami::API_KEY);
        self.press("enter");
    }

    /// Waits until a text or a control reads `text`.
    #[track_caller]
    pub fn wait_for(&mut self, text: &str) {
        let deadline = Instant::now() + PATIENCE;
        while !self.act(|window, cx| {
            window.render_frame(cx);
            let elements = window.elements();
            elements
                .iter()
                .any(|element| element.value() == Some(text) || element.label() == Some(text))
        }) {
            assert!(Instant::now() < deadline, "{text:?} never came");
            thread::sleep(Duration::from_millis(2));
        }
    }

    /// Saves what the window shows, in each theme, as `name`-light.png and `name`-dark.png in the
    /// folder `SCREENSHOTS` names. Changing the theme changes nothing else.
    pub fn shoot(&mut self, name: &str) {
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            self.act(|_, cx| Theme::change(mode, None, cx));
            self.save(&format!("{name}-{}", mode.name()));
        }
    }

    fn save(&mut self, name: &str) {
        let folder = env::var_os("SCREENSHOTS").map_or_else(env::temp_dir, PathBuf::from);
        fs::create_dir_all(&folder).expect("the folder of the screenshots is writable");
        self.act(|window, cx| window.render_frame(cx));
        let image = self
            .cx
            .capture_screenshot(self.window)
            .expect("a GPU that draws offscreen");
        image
            .save(folder.join(format!("{name}.png")))
            .expect("the folder of the screenshots is writable");
    }

    fn act<R>(&mut self, act: impl FnOnce(&mut Window, &mut App) -> R) -> R {
        let result = self
            .cx
            .update_window(self.window, |_, window, cx| act(window, cx))
            .expect("the window is open");
        self.cx.run_until_parked();
        result
    }
}
