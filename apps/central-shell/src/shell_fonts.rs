//! Vendored UI typography for Slint (`assets/fonts/`).

/// Must match `CentralFonts.ui-family` and the TTF name table (name ID 1).
pub const UI_FONT_FAMILY: &str = "JetBrainsMono NF";

pub const UI_FONT_FILE: &str = "assets/fonts/JetBrainsMonoNerdFont-Regular.ttf";

/// Bytes of the vendored Regular TTF (sanity / future runtime registration).
pub const UI_FONT_TTF: &[u8] = include_bytes!("../assets/fonts/JetBrainsMonoNerdFont-Regular.ttf");
