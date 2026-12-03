//! Dewey: `SHL.HST.010.002.DSK` — Central surface tokens.
//!
//! The shell's surfaces come from `CentralTokens` in `design-tokens.slint`
//! (canvas, rails, cards, accent), and the shell window paints the canvas token.

use slint::{Color, ComponentHandle};

pub fn shl_hst_010_002_surface_tokens() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    let window = central_shell::CentralShell::new().expect("shell window");
    let tokens = window.global::<central_shell::CentralTokens>();
    let hex = |c: Color| format!("#{:02X}{:02X}{:02X}", c.red(), c.green(), c.blue());
    assert_eq!(hex(tokens.get_color_bg_canvas()), "#09090B");
    assert_eq!(hex(tokens.get_color_bg_rail_outer()), "#111114");
    assert_eq!(hex(tokens.get_color_bg_surface_card()), "#1C1C21");
    assert_eq!(hex(tokens.get_color_accent_primary()), "#3B82F6");

    // The tokens are live: changing one restyles what reads it.
    tokens.set_color_bg_canvas(Color::from_rgb_u8(1, 2, 3));
    assert_eq!(hex(tokens.get_color_bg_canvas()), "#010203");
}
