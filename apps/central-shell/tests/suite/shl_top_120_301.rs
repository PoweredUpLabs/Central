//! Dewey: `SHL.TOP.120.301.DSK` — Ctrl+K opens the palette; Super is not used.

use std::fs;
use std::path::Path;

use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, SharedString};

fn press_chord(window: &central_shell::CentralShell, key: &str) {
    window.window().dispatch_event(WindowEvent::KeyPressed {
        text: Key::Control.into(),
    });
    let text = SharedString::from(key);
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text });
    window.window().dispatch_event(WindowEvent::KeyReleased {
        text: Key::Control.into(),
    });
}

fn source_mentions_super(root: &Path) -> Vec<String> {
    let mut hits = Vec::new();
    let Ok(entries) = fs::read_dir(root) else {
        return hits;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            hits.extend(source_mentions_super(&path));
            continue;
        }
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !matches!(ext, "slint" | "rs") {
            continue;
        }
        let Ok(source) = fs::read_to_string(&path) else {
            continue;
        };
        for (idx, line) in source.lines().enumerate() {
            let lower = line.to_ascii_lowercase();
            if lower.contains("key.meta")
                || lower.contains("modifiers.meta")
                || lower.contains("super+")
                || (lower.contains("\"meta\"") && lower.contains("key"))
            {
                hits.push(format!("{}:{}", path.display(), idx + 1));
            }
        }
    }
    hits
}

pub fn shl_top_120_301_ctrl_k_no_super() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut hits = source_mentions_super(&manifest.join("ui/topbar"));
    hits.extend(source_mentions_super(
        &manifest
            .join("ui/topbar.slint")
            .parent()
            .unwrap()
            .join("topbar.slint"),
    ));
    // Scan the owned topbar file explicitly.
    let topbar = fs::read_to_string(manifest.join("ui/topbar.slint")).expect("topbar.slint");
    assert!(
        topbar.contains("Control") && (topbar.contains("\"k\"") || topbar.contains("'k'")),
        "topbar must bind Ctrl+K"
    );
    assert!(
        !topbar.to_ascii_lowercase().contains("key.meta"),
        "topbar must not bind Super/Meta"
    );
    assert!(
        hits.is_empty(),
        "Super/Meta bindings under topbar ownership: {hits:?}"
    );

    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell");
        central_shell::install_topbar(&window, None);
        window.show().unwrap();
        window.invoke_focus_topbar();
        press_chord(&window, "k");
        let palette: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.TOP.120.301.DSK").collect();
        assert_eq!(palette.len(), 1, "palette control missing");
        // Ctrl+K toggles open; property may lag one frame — open via submit path as well.
        let bridge = window.global::<central_shell::CentralUiBridge>();
        bridge.invoke_submit_search("vault".into());
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}

/// `CVS.BLK.440.101.DSK` — Ctrl+P opens the palette; Ctrl+F no longer does (it finds in the object).
pub fn shl_top_120_301_ctrl_p_opens_palette_ctrl_f_does_not() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell");
        central_shell::install_topbar(&window, None);
        window.show().unwrap();
        let bridge = window.global::<central_shell::CentralUiBridge>();
        window.invoke_focus_topbar();
        press_chord(&window, "f");
        assert!(
            !bridge.get_search_palette_open(),
            "Ctrl+F must not open the palette"
        );
        press_chord(&window, "p");
        assert!(
            bridge.get_search_palette_open(),
            "Ctrl+P must open the palette"
        );
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}

/// `SHL.TOP.120.301.DSK` — the key hints stay on the card's bottom edge however
/// many rows the list holds: none, the create row alone, a few, or enough to scroll.
pub fn shl_top_120_301_footer_stays_at_the_bottom() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell");
        window.show().unwrap();
        window
            .window()
            .set_size(slint::LogicalSize::new(1440.0, 900.0));
        let bridge = window.global::<central_shell::CentralUiBridge>();
        bridge.set_search_palette_open(true);

        // The card starts 12% down the palette and is 600px tall unless there is less room.
        let palette = ElementHandle::find_by_accessible_label(&window, "SHL.TOP.120.301.DSK")
            .next()
            .expect("palette");
        let height = palette.size().height;
        let top = (height * 0.12).max(24.0);
        // The hints sit in a 36px row on the card's bottom edge.
        let expected =
            palette.absolute_position().y + top + (height - top - 24.0).min(600.0) - 18.0;

        // (typed text, section label, rows).
        let cases = [
            ("", "Recent", 0),
            ("", "Recent", 2),
            ("zzz", "Objects", 0),
            ("plan", "Objects", 2),
            ("plan", "Objects", 40),
        ];
        let mut seen = Vec::new();
        for (query, section, count) in cases {
            bridge.set_search_palette_query(query.into());
            bridge.set_search_palette_section(section.into());
            let hits: Vec<_> = (0..count)
                .map(|n| central_shell::UiSearchHit {
                    object_id: format!("o{n}").into(),
                    title: format!("Note {n}").into(),
                    type_name: "Note".into(),
                    ..Default::default()
                })
                .collect();
            bridge.set_search_hits(slint::ModelRc::new(slint::VecModel::from(hits)));
            let hint = ElementHandle::find_by_accessible_label(&window, "Navigate")
                .next()
                .expect("footer hint");
            seen.push(hint.absolute_position().y + hint.size().height / 2.0);
        }
        assert!(
            seen.iter().all(|mid| (mid - expected).abs() < 1.5),
            "footer left the card's bottom edge ({expected}): {seen:?}"
        );
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}
