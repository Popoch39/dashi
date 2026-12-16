//! The app under test, driven as a user drives it.

use std::{
    thread,
    time::{Duration, Instant},
};

use dashi::app;
use gpui_kit::{
    AnyWindowHandle, Bounds, Decorations, Modifiers, Pixels, Point, Role, ScrollDelta, ScrollEvent,
    TestAppContext, VisualTestContext, point, px, size,
    test::{ElementSnapshot, TestQueryExt as _, TestWindowExt},
};

use super::{machine::Machine, umami::Umami};

/// Real time given to a real HTTP answer. Never reached when the app works.
const PATIENCE: Duration = Duration::from_secs(10);

/// The app in its window, with the Umami it can connect to.
pub struct Dashi {
    cx: VisualTestContext,
    pub umami: Umami,
    pub machine: Machine,
}

impl Dashi {
    /// Starts the app as `main` does, on a machine where it never ran.
    pub fn open(cx: &mut TestAppContext) -> Self {
        Self::open_on(Machine::new(), cx)
    }

    /// The same at `time`, a date with its time zone, such as
    /// `2026-12-16T16:17:00+01:00[Europe/Paris]`.
    pub fn open_at(time: &str, cx: &mut TestAppContext) -> Self {
        Self::open_on(Machine::starting_at(time), cx)
    }

    /// Starts the app on `machine`.
    pub fn open_on(machine: Machine, cx: &mut TestAppContext) -> Self {
        Self::launch(machine, Umami::start(), cx)
    }

    /// Quits the app, then starts it again on the same machine, with the same Umami.
    pub fn relaunch(self) -> Self {
        self.cx.quit();
        Self::launch(self.machine, self.umami, &self.cx)
    }

    fn launch(machine: Machine, umami: Umami, cx: &TestAppContext) -> Self {
        // Answers come from the threads of the network runtime, which the test scheduler takes
        // for a mistake unless it may park.
        cx.executor().allow_parking();
        // An app of its own, as in a process of its own: a test can open several.
        let cx = &mut cx.new_app();
        let environment = machine.environment(cx.executor());
        cx.update(|cx| {
            app::install(environment, cx).expect("the app starts");
            // Animations end at once: no test waits for one.
            cx.set_reduce_motion(true);
            app::open(cx).detach();
        });
        cx.run_until_parked();
        let window: AnyWindowHandle = cx.windows()[0];
        let mut dashi = Self {
            cx: VisualTestContext::from_window(window, cx),
            umami,
            machine,
        };
        // Test windows open inactive, whatever their options say.
        dashi.activate();
        dashi
    }

    /// Fills the Connection form for the simulated Umami and submits it.
    #[track_caller]
    pub fn connect(&mut self) {
        let url = self.umami.url();
        self.connect_to(&url);
    }

    /// Fills the Connection form with `url` and the right API key, and submits it.
    #[track_caller]
    pub fn connect_to(&mut self, url: &str) {
        self.type_in("Server URL", url);
        self.type_in("API key", Umami::API_KEY);
        self.click("Connect");
    }

    /// Waits in real time, without moving the test clock, until `text` is shown. Only for what
    /// comes from the network: everything else is done when an action returns.
    ///
    /// Wait for a text only the awaited answer brings: one already there returns at once.
    #[track_caller]
    pub fn wait_for_text(&mut self, text: &str) {
        let deadline = Instant::now() + PATIENCE;
        loop {
            self.cx.run_until_parked();
            if self.shows(text) {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "{text:?} never came. Shown: {:#?}",
                self.texts()
            );
            thread::sleep(Duration::from_millis(2));
        }
    }

    /// Lets `duration` pass in real time, for an answer that must change nothing.
    pub fn linger(&mut self, duration: Duration) {
        let deadline = Instant::now() + duration;
        while Instant::now() < deadline {
            self.cx.run_until_parked();
            thread::sleep(Duration::from_millis(2));
        }
        self.cx.run_until_parked();
    }

    /// Makes the window tall enough to show a long list whole.
    pub fn make_room(&mut self) {
        self.resize(1200., 10_000.);
    }

    /// Gives the window a size, in logical pixels.
    pub fn resize(&mut self, width: f32, height: f32) {
        self.cx.simulate_resize(size(px(width), px(height)));
        self.cx.run_until_parked();
    }

    /// Turns the desktop dark, or light, while the app runs.
    pub fn turn_system_dark(&mut self, is_dark: bool) {
        self.machine.turn_dark(is_dark);
        // gpui tells its test windows of a change of decorations only. That calls what a change of
        // appearance calls.
        let window = self.cx.update(|window, _| window.window_handle());
        self.cx
            .simulate_window_decorations_change(window, Decorations::Server);
        self.cx.run_until_parked();
    }

    /// Every surface on screen with its colours, without forcing a redraw: a view that kept the
    /// colours of another theme still shows them here.
    pub fn surfaces(&mut self) -> Vec<String> {
        let quads = self.cx.update(|window, _| window.painted_quads());
        quads
            .iter()
            .map(|quad| {
                format!(
                    "{:?} {:?} {:?}",
                    quad.bounds, quad.background, quad.border_color
                )
            })
            .collect()
    }

    /// Whether the ground of the window is dark.
    #[track_caller]
    pub fn is_dark(&mut self) -> bool {
        let quads = self.cx.update(|window, _| window.painted_quads());
        let ground = quads
            .iter()
            .filter_map(|quad| quad.background.as_solid())
            .find(|color| color.is_opaque())
            .expect("the window has a ground");
        ground.l < 0.5
    }

    /// Moves the test clock, timers and time of day together.
    pub fn advance(&mut self, duration: Duration) {
        self.cx.executor().advance_clock(duration);
        self.cx.run_until_parked();
    }

    /// Leaves the window for another one.
    pub fn deactivate(&mut self) {
        self.cx.deactivate_window();
        self.cx.run_until_parked();
    }

    /// Comes back to the window.
    pub fn activate(&mut self) {
        self.cx.update(|window, _| window.activate_window());
        self.cx.run_until_parked();
    }

    /// Turns the wheel down over the middle of the window, by `distance`.
    pub fn scroll_down(&mut self, distance: Pixels) {
        let window = self.cx.update(|window, _| window.viewport_size());
        self.cx.simulate_event(ScrollEvent {
            position: point(window.width / 2., window.height / 2.),
            delta: ScrollDelta::Pixels(point(px(0.), -distance)),
            ..ScrollEvent::default()
        });
        self.cx.run_until_parked();
    }

    /// The texts on screen, without forcing a redraw: a view that forgot to notify still shows
    /// its old text here. Only a gpui-kit `Label` is seen.
    pub fn texts(&mut self) -> Vec<String> {
        self.cx
            .update(|window, _| window.elements())
            .iter()
            .filter(|element| element.role() == Some(Role::Label) && element.visible())
            .filter_map(|element| element.value().map(str::to_owned))
            .collect()
    }

    pub fn shows(&mut self, text: &str) -> bool {
        self.texts().iter().any(|shown| shown == text)
    }

    /// What the tooltip of the chart says, in words.
    #[track_caller]
    pub fn tooltip(&mut self) -> String {
        let tooltip = self.find_tooltip();
        tooltip
            .label()
            .expect("a tooltip says something")
            .to_owned()
    }

    /// The tooltip of the chart.
    #[track_caller]
    pub fn find_tooltip(&mut self) -> ElementSnapshot {
        let elements = self.cx.update(|window, _| window.elements());
        let is_tooltip = |element: &ElementSnapshot| element.role() == Some(Role::Tooltip);
        elements.into_iter().find(is_tooltip).expect("a tooltip")
    }

    /// The marks of the points read on the chart.
    pub fn chart_marks(&mut self) -> Vec<Bounds<Pixels>> {
        const SIZE: Pixels = px(10.);
        let (quads, scale) = self
            .cx
            .update(|window, _| (window.painted_quads(), window.scale_factor()));
        let round = |radius: f32| (radius / scale - SIZE.as_f32() / 2.).abs() < 0.5;
        let mut marks: Vec<_> = quads
            .iter()
            .filter(|quad| round(quad.corner_radii.top_left.as_f32()))
            .map(|quad| quad.bounds.map(|length| px(length.as_f32() / scale)))
            .filter(|bounds| (bounds.size.width - SIZE).abs() < px(0.5))
            .collect();
        // Each is painted in several pieces.
        marks.dedup();
        marks
    }

    /// The one control labelled `label`.
    #[track_caller]
    pub fn find(&mut self, label: &str) -> ElementSnapshot {
        self.cx.update(|window, _| window.find_by_label(label))
    }

    #[track_caller]
    pub fn click(&mut self, label: &str) {
        let center = self.find(label).bounds().center();
        self.cx.simulate_click(center, Modifiers::default());
    }

    /// Moves the pointer over the control labelled `label`: `across` and `down` are shares of its
    /// width and height, from its top left corner.
    #[track_caller]
    pub fn hover_at(&mut self, label: &str, across: f32, down: f32) {
        let bounds = self.find(label).bounds();
        let offset = point(bounds.size.width * across, bounds.size.height * down);
        self.cx
            .simulate_mouse_move(bounds.origin + offset, None, Modifiers::default());
        self.cx.run_until_parked();
    }

    /// Moves the pointer to a place of the window.
    pub fn point_at(&mut self, place: Point<Pixels>) {
        self.cx
            .simulate_mouse_move(place, None, Modifiers::default());
        self.cx.run_until_parked();
    }

    /// Presses a key, such as `enter`, where the keyboard focus is.
    pub fn press(&mut self, key: &str) {
        self.cx
            .update(|window, cx| TestWindowExt::press(window, key, cx));
        self.cx.run_until_parked();
    }

    /// Whether a control or a dialog labelled `label` is on screen.
    pub fn has(&mut self, label: &str) -> bool {
        self.cx
            .update(|window, _| window.elements())
            .iter()
            .any(|element| element.label() == Some(label) && element.visible())
    }

    /// Moves the keyboard focus to the control labelled `label`, one step at a time.
    #[track_caller]
    pub fn tab_to(&mut self, label: &str) {
        /// More controls than any screen of the tests has.
        const STEPS: usize = 20;
        for _ in 0..STEPS {
            if self.find(label).focused() == Some(true) {
                return;
            }
            self.press("tab");
        }
        panic!("the keyboard does not reach {label:?}");
    }

    /// Focuses the field labelled `label` by clicking it, then types.
    #[track_caller]
    pub fn type_in(&mut self, label: &str, text: &str) {
        self.click(label);
        self.type_text(text);
    }

    /// Types over what the field labelled `label` holds.
    #[track_caller]
    pub fn retype_in(&mut self, label: &str, text: &str) {
        self.click(label);
        self.press("secondary-a");
        self.type_text(text);
    }

    /// Types where the keyboard focus is.
    pub fn type_text(&mut self, text: &str) {
        self.cx.simulate_input(text);
    }
}
