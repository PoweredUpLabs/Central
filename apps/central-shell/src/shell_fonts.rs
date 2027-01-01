//! Vendored UI typography for Slint (`assets/fonts/`).

/// Must match `CentralFonts.ui-family` and the TTF name table (name ID 1).
pub const UI_FONT_FAMILY: &str = "Roboto";

pub const UI_FONT_FILE: &str = "assets/fonts/Roboto-VariableFont.ttf";

/// Bundled UI face (Roboto variable).
pub const UI_FONT_TTF: &[u8] = include_bytes!("../assets/fonts/Roboto-VariableFont.ttf");

/// Must match `CentralFonts.code-family`.
pub const CODE_FONT_FAMILY: &str = "JetBrainsMono NF";

pub const CODE_FONT_FILE: &str = "assets/fonts/JetBrainsMonoNerdFont-Regular.ttf";

pub const CODE_FONT_TTF: &[u8] =
    include_bytes!("../assets/fonts/JetBrainsMonoNerdFont-Regular.ttf");
