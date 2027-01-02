//! Twins of "Central menu #694".

use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use ::i_slint_backend_testing::{AccessibleRole, ElementHandle};
use central_shell::{CentralShell, CentralUiBridge, SettingsUiBridge, TitleMenuBridge};
use slint::platform::Key;
use slint::{ComponentHandle, Model};

use crate::harness::{click_at, key, one, press_button, wait, Case};
use crate::seeded::{seeded, ALPHA};

const MENU: &str = "SHL.TTL.410.101.DSK";
const ROWS: [&str; 9] = [
    "file",
    "edit",
    "window",
    "settings",
    "check-updates",
    "help",
    "about",
    "lock-vault",
    "quit",
];
const PIN: &str = "123456";

fn open_menu(window: &CentralShell) -> String {
    window.global::<TitleMenuBridge>().get_open().to_string()
}

async fn logo(window: &CentralShell) {
    let value = if open_menu(window) == "central" {
        "open"
    } else {
        "closed"
    };
    press_button(window, MENU, value).await;
}

async fn choose(window: &CentralShell, row: &str) {
    logo(window).await;
    assert_eq!(open_menu(window), "central");
    press_button(window, MENU, row).await;
}

fn rows_shown(window: &CentralShell) -> usize {
    ElementHandle::find_by_accessible_label(window, MENU)
        .filter(|e| {
            e.accessible_role() == Some(AccessibleRole::Button)
                && e.accessible_value()
                    .is_some_and(|v| ROWS.contains(&v.as_str()))
        })
        .count()
}

fn from_logo(home: PathBuf) {
    seeded(&home, |window, _| async move {
        assert_eq!(rows_shown(&window), 0);
        logo(&window).await;
        assert_eq!(open_menu(&window), "central");
        assert_eq!(rows_shown(&window), 9, "menu rows");
        logo(&window).await;
        assert_eq!(open_menu(&window), "", "second click should close it");
    });
}

fn escape_and_outside(home: PathBuf) {
    seeded(&home, |window, _| async move {
        logo(&window).await;
        key(&window, Key::Escape);
        wait(60).await;
        assert_eq!(open_menu(&window), "", "Escape");
        logo(&window).await;
        assert_eq!(open_menu(&window), "central");
        click_at(&window, 1000.0, 700.0);
        wait(60).await;
        assert_eq!(open_menu(&window), "", "outside click");
    });
}

fn file_and_edit(home: PathBuf) {
    seeded(&home, |window, _| async move {
        let bridge = window.global::<CentralUiBridge>();
        choose(&window, "file").await;
        assert!(bridge.get_quick_new_object_open(), "File");
        bridge.set_quick_new_object_open(false);
        wait(60).await;

        choose(&window, "edit").await;
        assert!(bridge.get_search_palette_open(), "Edit on a list page");
        bridge.set_search_palette_open(false);
        wait(60).await;

        bridge.invoke_create_object("note".into(), "Fake open note".into(), "".into());
        for _ in 0..100 {
            if bridge.get_active_view_mode() == "object_editor" {
                break;
            }
            wait(30).await;
        }
        assert_eq!(
            bridge.get_active_view_mode(),
            "object_editor",
            "no object open"
        );
        choose(&window, "edit").await;
        assert!(bridge.get_find_open(), "Edit inside an object");
        assert!(!bridge.get_search_palette_open());
    });
}

fn window_submenu(home: PathBuf) {
    seeded(&home, |window, _| async move {
        choose(&window, "window").await;
        assert_eq!(open_menu(&window), "window");
        let shown = ElementHandle::find_by_accessible_label(&window, "SHL.TTL.410.102.DSK")
            .any(|e| e.accessible_value().as_deref() == Some("show-tab-bar"));
        assert!(shown, "no Window submenu");
    });
}

fn settings_entries(home: PathBuf) {
    seeded(&home, |window, _| async move {
        let bridge = window.global::<CentralUiBridge>();
        for (row, tab) in [
            ("settings", "general"),
            ("check-updates", "updates"),
            ("help", "shortcuts"),
            ("about", "updates"),
        ] {
            choose(&window, row).await;
            assert!(bridge.get_settings_modal_open(), "{row}: Settings not open");
            assert_eq!(
                window.global::<SettingsUiBridge>().get_settings_tab(),
                tab,
                "{row}"
            );
            bridge.set_settings_modal_open(false);
            wait(60).await;
        }
    });
}

fn lock_without_pin(home: PathBuf) {
    seeded(&home, |window, _| async move {
        let settings = window.global::<SettingsUiBridge>();
        assert!(!settings.get_pin_set());
        choose(&window, "lock-vault").await;
        assert!(window.global::<CentralUiBridge>().get_settings_modal_open());
        assert_eq!(settings.get_settings_tab(), "security");
        assert!(!settings.get_pin_locked(), "locked without a PIN");
    });
}

fn lock_with_pin(home: PathBuf) {
    seeded(&home, |window, _| async move {
        let settings = window.global::<SettingsUiBridge>();
        settings.invoke_set_pin(PIN.into());
        wait(200).await;
        assert!(settings.get_pin_set(), "PIN not set");
        choose(&window, "lock-vault").await;
        assert!(settings.get_pin_locked());
        one(&window, "SHL.SET.060.001.DSK");
        settings.set_pin_draft(PIN.into());
        crate::harness::click(&window, "SHL.SET.250.303.DSK-lock-unlock").await;
        wait(200).await;
        assert!(!settings.get_pin_locked(), "right PIN did not unlock");
    });
}

fn quit(home: PathBuf) {
    seeded(&home, |window, _| async move {
        let closed = Rc::new(Cell::new(false));
        let flag = closed.clone();
        window.on_close_window(move || flag.set(true));
        choose(&window, "quit").await;
        assert!(closed.get(), "Quit did not ask the window to close");
    });
}

fn after_quit(home: PathBuf) {
    seeded(&home, |window, _| async move {
        let bridge = window.global::<CentralUiBridge>();
        bridge.invoke_refresh_all_objects();
        wait(100).await;
        assert!(
            bridge
                .get_all_objects()
                .iter()
                .any(|row| row.title == ALPHA),
            "data missing after restart"
        );
    });
}

pub const CASES: &[Case] = &[
    Case {
        key: "cm-01",
        phases: &[from_logo],
    },
    Case {
        key: "cm-02",
        phases: &[escape_and_outside],
    },
    Case {
        key: "cm-03",
        phases: &[file_and_edit],
    },
    Case {
        key: "cm-04",
        phases: &[window_submenu],
    },
    Case {
        key: "cm-05",
        phases: &[settings_entries],
    },
    Case {
        key: "cm-06",
        phases: &[lock_without_pin],
    },
    Case {
        key: "cm-07",
        phases: &[lock_with_pin],
    },
    Case {
        key: "cm-08",
        phases: &[quit, after_quit],
    },
];
