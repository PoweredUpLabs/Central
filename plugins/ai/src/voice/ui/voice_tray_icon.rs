//! Generic chat-bubble tray glyphs (no vendor branding).
//! SVG sources: `ui/icons/voice-chat-tray*.svg` for Omarchy registration.

/// Repo-relative path for Omarchy / `.desktop` Icon registration.
pub fn tray_svg_path(health: &str) -> &'static str {
    match health {
        "ok" => "apps/central-shell/ui/icons/voice-chat-tray_ok.svg",
        "degraded" => "apps/central-shell/ui/icons/voice-chat-tray_warn.svg",
        "error" => "apps/central-shell/ui/icons/voice-chat-tray_err.svg",
        _ => "apps/central-shell/ui/icons/voice-chat-tray.svg",
    }
}

pub fn tray_svg_bytes(health: &str) -> &'static [u8] {
    match health {
        "ok" => include_bytes!("../../../../../apps/central-shell/ui/icons/voice-chat-tray_ok.svg"),
        "degraded" => {
            include_bytes!("../../../../../apps/central-shell/ui/icons/voice-chat-tray_warn.svg")
        }
        "error" => {
            include_bytes!("../../../../../apps/central-shell/ui/icons/voice-chat-tray_err.svg")
        }
        _ => include_bytes!("../../../../../apps/central-shell/ui/icons/voice-chat-tray.svg"),
    }
}

/// Rasterize a compact chat bubble for `tray-icon` (22×22 RGBA).
pub fn raster_tray_icon(health: &str) -> (Vec<u8>, u32, u32) {
    let w = 22u32;
    let h = 22u32;
    let mut rgba = vec![0u8; (w * h * 4) as usize];

    let bubble_fill = match health {
        "ok" | "degraded" | "error" => (236u8, 239, 241),
        _ => (176, 190, 197),
    };
    let badge = match health {
        "ok" => Some((129, 199, 132)),
        "degraded" => Some((255, 213, 79)),
        "error" => Some((229, 115, 115)),
        _ => None,
    };

    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) * 4) as usize;
            if chat_bubble_pixel(x, y) {
                rgba[i] = bubble_fill.0;
                rgba[i + 1] = bubble_fill.1;
                rgba[i + 2] = bubble_fill.2;
                rgba[i + 3] = 255;
            }
            if let Some((r, g, b)) = badge {
                let dx = x as i32 - 17;
                let dy = y as i32 - 17;
                if dx * dx + dy * dy <= 9 {
                    rgba[i] = r;
                    rgba[i + 1] = g;
                    rgba[i + 2] = b;
                    rgba[i + 3] = 255;
                }
            }
        }
    }
    (rgba, w, h)
}

fn chat_bubble_pixel(x: u32, y: u32) -> bool {
    let xf = x as f32;
    let yf = y as f32;
    // Rounded rectangle body
    if (3.0..=19.0).contains(&xf) && (4.0..=13.5).contains(&yf) {
        let in_h = yf > 5.0 && yf < 12.5;
        let in_w = xf > 4.5 && xf < 17.5;
        if in_h && in_w {
            return true;
        }
        if (yf - 5.0).abs() < 1.1 || (yf - 12.5).abs() < 1.1 {
            if (4.5..=17.5).contains(&xf) {
                return true;
            }
        }
        if (xf - 4.5).abs() < 1.1 || (xf - 17.5).abs() < 1.1 {
            if (5.0..=12.5).contains(&yf) {
                return true;
            }
        }
    }
    // Tail (bottom-left)
    if (4.0..=9.5).contains(&xf) && (12.0..=17.5).contains(&yf) {
        if xf + yf * 0.55 <= 14.5 {
            return true;
        }
    }
    false
}
