#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use dashi::{app, environment::Environment};
use gpui_kit::TaskExt as _;

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            if let Err(error) = app::install(Environment::system(), cx) {
                eprintln!("Dashi cannot start: {error:#}");
                cx.quit();
                return;
            }
            app::open(cx).detach_and_log_err(cx);
        });
}
