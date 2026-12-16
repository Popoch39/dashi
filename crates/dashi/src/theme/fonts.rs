//! The typefaces of the Spatial design, embedded in the binary so that text looks the same
//! whether or not they are installed.

use std::borrow::Cow;

use gpui_kit::App;

/// Body text.
pub const TEXT_FAMILY: &str = "Inter";
/// Titles and numbers.
pub const DISPLAY_FAMILY: &str = "Space Grotesk";

/// One static face per weight the design uses: the text system picks a face by its declared
/// weight and cannot take an instance out of a variable font. Both families are under the SIL
/// Open Font License, next to the files.
const FONTS: [&[u8]; 6] = [
    include_bytes!("../../assets/fonts/inter/Inter-Regular.ttf"),
    include_bytes!("../../assets/fonts/inter/Inter-Medium.ttf"),
    include_bytes!("../../assets/fonts/inter/Inter-SemiBold.ttf"),
    include_bytes!("../../assets/fonts/space-grotesk/SpaceGrotesk-Medium.ttf"),
    include_bytes!("../../assets/fonts/space-grotesk/SpaceGrotesk-SemiBold.ttf"),
    include_bytes!("../../assets/fonts/space-grotesk/SpaceGrotesk-Bold.ttf"),
];

/// Hands the embedded faces to the text system, before any text names their families.
pub fn register(cx: &App) -> anyhow::Result<()> {
    cx.text_system()
        .add_fonts(FONTS.iter().map(|font| Cow::Borrowed(*font)).collect())
}
