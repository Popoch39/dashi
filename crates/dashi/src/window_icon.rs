//! The icon of the window on X11. Elsewhere it comes from the desktop entry, the bundle or the
//! executable.

use std::sync::Arc;

use image::{ImageFormat, RgbaImage};

static PNG: &[u8] = include_bytes!("../../../packaging/icons/dashi-256.png");

/// The icon, or none when it cannot be read: the window then keeps the one of the desktop.
pub fn window_icon() -> Option<Arc<RgbaImage>> {
    match image::load_from_memory_with_format(PNG, ImageFormat::Png) {
        Ok(icon) => Some(Arc::new(icon.into_rgba8())),
        Err(error) => {
            eprintln!("Cannot read the icon of the window: {error}");
            None
        }
    }
}
