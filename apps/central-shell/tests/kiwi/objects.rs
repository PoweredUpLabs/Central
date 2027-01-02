//! Twins of "All objects #716".

use std::path::PathBuf;

use ::i_slint_backend_testing::{AccessibleRole, ElementHandle};
use central_shell::{CentralShell, CentralUiBridge, ShlBnt, SidebarUiBridge};
use slint::platform::Key;
use slint::{ComponentHandle, Model};

use crate::harness::{click_at, found, key, press_button, wait, Case};
use crate::seeded::{seeded, ALPHA, BRAVO, CHARLIE};

const PAGE: &str = "CVS.QRY.210.101.DSK";

async fn open_page(window: &CentralShell) {
    // The rail row is below the fold of a 900px window once the rail has sections.
    window
        .window()
        .set_size(slint::LogicalSize::new(1440.0, 2000.0));
    wait(100).await;
    press_button(window, PAGE, "open").await;
    wait(100).await;
    assert!(window.global::<CentralUiBridge>().get_all_objects_open());
}

/// Whether an element lies inside the All objects page. The rail and the right sidebar list
/// items too, so a title found elsewhere does not count.
fn in_page(window: &CentralShell, part: &ElementHandle) -> bool {
    let page = ElementHandle::find_by_accessible_label(window, PAGE)
        .find(|e| e.accessible_role() == Some(AccessibleRole::Groupbox))
        .expect("All objects page");
    let (from, size) = (page.absolute_position(), page.size());
    let at = part.absolute_position();
    // A list row is 40px high; the object open underneath has its own, smaller title.
    (part.size().height - 40.0).abs() < 1.0
        && at.x >= from.x
        && at.x < from.x + size.width
        && at.y >= from.y
}

fn visible(window: &CentralShell) -> Vec<&'static str> {
    [ALPHA, BRAVO, CHARLIE]
        .into_iter()
        .filter(|title| found(window, title).iter().any(|e| in_page(window, e)))
        .collect()
}

/// Clicks the visible text in the page, or in the rail to its left.
async fn click_text(window: &CentralShell, text: &str, page: bool) {
    let all = found(window, text);
    let part = all
        .iter()
        .find(|e| {
            if page {
                in_page(window, e)
            } else {
                e.size().height > 1.0 && e.absolute_position().x < 340.0
            }
        })
        .unwrap_or_else(|| panic!("no visible \"{text}\""));
    let (at, size) = (part.absolute_position(), part.size());
    click_at(
        window,
        at.x + size.width.min(60.0) / 2.0,
        at.y + size.height / 2.0,
    );
    wait(150).await;
}

fn opens_from_rail(home: PathBuf) {
    seeded(&home, |window, _| async move {
        open_page(&window).await;
        let rows: Vec<_> = window
            .global::<CentralUiBridge>()
            .get_all_objects()
            .iter()
            .collect();
        for title in [ALPHA, BRAVO, CHARLIE] {
            let row = rows.iter().find(|r| r.title == title).expect("seeded row");
            assert!(!row.type_name.is_empty(), "{title}: no type");
            // A note has no status; tasks do.
            assert!(
                title == CHARLIE || !row.status.is_empty(),
                "{title}: no status"
            );
            assert!(!row.owner_initials.is_empty() && !row.updated_label.is_empty());
        }
        assert!(
            !rows.iter().any(|r| r.type_name.starts_with("system/")
                || r.type_name.to_lowercase().starts_with("system")),
            "internal items listed"
        );
        assert_eq!(visible(&window).len(), 3);
    });
}

fn open_item(home: PathBuf) {
    seeded(&home, |window, _| async move {
        open_page(&window).await;
        click_text(&window, BRAVO, true).await;
        let bridge = window.global::<CentralUiBridge>();
        assert!(!bridge.get_all_objects_open(), "page still open");
        for _ in 0..60 {
            if bridge.get_active_object().title == BRAVO {
                return;
            }
            wait(30).await;
        }
        panic!("opened {:?}", bridge.get_active_object().title);
    });
}

fn search(home: PathBuf) {
    seeded(&home, |window, _| async move {
        open_page(&window).await;
        press_button(&window, PAGE, "toolbar-search").await;
        let bridge = window.global::<CentralUiBridge>();
        let input = ElementHandle::find_by_accessible_label(&window, PAGE)
            .find(|e| e.accessible_role() == Some(AccessibleRole::TextInput))
            .expect("search box");
        let (at, size) = (input.absolute_position(), input.size());
        click_at(&window, at.x + 20.0, at.y + size.height / 2.0);
        wait(60).await;
        for c in "fake".chars() {
            key(&window, c.to_string());
        }
        wait(100).await;
        assert_eq!(
            bridge.get_all_objects_query(),
            "fake",
            "typing did not reach the box"
        );
        assert_eq!(visible(&window).len(), 3);
        for c in "zzz".chars() {
            key(&window, c.to_string());
        }
        wait(100).await;
        assert!(
            visible(&window).is_empty(),
            "no match should empty the list"
        );
        for _ in 0..7 {
            key(&window, Key::Backspace);
        }
        wait(100).await;
        assert_eq!(bridge.get_all_objects_query(), "");
        assert_eq!(visible(&window).len(), 3);
    });
}

/// Presses the "Type: …" or "Status: …" button, whatever value it shows.
async fn press_chip(window: &CentralShell, name: &str) {
    let bridge = window.global::<CentralUiBridge>();
    let value = match name {
        "Type" => bridge.get_all_objects_type_filter(),
        _ => bridge.get_all_objects_status_filter(),
    };
    let text = format!("{name}: {value}");
    let chip = found(window, &text)
        .into_iter()
        .find(|e| e.size().height > 1.0 && e.absolute_position().x > 340.0)
        .unwrap_or_else(|| panic!("no \"{text}\" button"));
    let (at, size) = (chip.absolute_position(), chip.size());
    click_at(window, at.x + size.width / 2.0, at.y + size.height / 2.0);
    wait(150).await;
}

fn filters(home: PathBuf) {
    seeded(&home, |window, _| async move {
        open_page(&window).await;
        let bridge = window.global::<CentralUiBridge>();
        // The filter bar starts open; the filter icon hides and shows it.
        press_button(&window, PAGE, "toolbar-filter").await;
        press_button(&window, PAGE, "toolbar-filter").await;
        for (value, expected) in [
            ("Task", vec![ALPHA, BRAVO]),
            ("Note", vec![CHARLIE]),
            ("Query", vec![]),
            ("Page", vec![]),
            ("Any", vec![CHARLIE, ALPHA, BRAVO]),
        ] {
            press_chip(&window, "Type").await;
            assert_eq!(bridge.get_all_objects_type_filter(), value);
            let mut got = visible(&window);
            got.sort();
            let mut expected: Vec<&str> = expected;
            expected.sort();
            assert_eq!(got, expected, "Type: {value}");
        }
        let none: Vec<&str> = Vec::new();
        for (value, expected) in [("In progress", none.clone()), ("Published", none)] {
            press_chip(&window, "Status").await;
            assert_eq!(bridge.get_all_objects_status_filter(), value);
            assert_eq!(visible(&window), expected, "Status: {value}");
        }
        press_button(&window, PAGE, "clear-filters").await;
        assert_eq!(bridge.get_all_objects_type_filter(), "Any");
        assert_eq!(bridge.get_all_objects_status_filter(), "Any");
        assert_eq!(visible(&window).len(), 3);
    });
}

fn titles(window: &CentralShell) -> Vec<String> {
    window
        .global::<CentralUiBridge>()
        .get_all_objects()
        .iter()
        .map(|r| r.title.to_string())
        .filter(|t| t.starts_with("Fake"))
        .collect()
}

fn sort(home: PathBuf) {
    seeded(&home, |window, _| async move {
        open_page(&window).await;
        // Status first, then title; a note's empty status sorts ahead.
        let ascending = vec![CHARLIE, BRAVO, ALPHA];
        assert_eq!(titles(&window), ascending);
        press_button(&window, PAGE, "toolbar-sort").await;
        let mut descending = ascending.clone();
        descending.reverse();
        assert_eq!(titles(&window), descending);
        press_button(&window, PAGE, "toolbar-sort").await;
        assert_eq!(titles(&window), ascending);
    });
}

fn new_and_arrow(home: PathBuf) {
    seeded(&home, |window, _| async move {
        open_page(&window).await;
        let bridge = window.global::<CentralUiBridge>();
        let count = || {
            bridge.invoke_refresh_all_objects();
            bridge.get_all_objects().row_count()
        };
        let before = count();
        press_button(&window, PAGE, "new-object").await;
        wait(400).await;
        assert_eq!(count(), before + 1, "New did not make an object");
        bridge.set_all_objects_open(false);
        wait(60).await;
        open_page(&window).await;
        press_button(&window, PAGE, "new-object-menu").await;
        let menu = ElementHandle::find_by_accessible_label(&window, "SHL.TTL.410.101.DSK")
            .any(|e| e.accessible_role() == Some(AccessibleRole::List));
        assert!(
            window.global::<SidebarUiBridge>().get_create_menu_open() && !menu,
            "the arrow did not open the create menu"
        );
    });
}

fn leaving(home: PathBuf) {
    seeded(&home, |window, _| async move {
        open_page(&window).await;
        let bridge = window.global::<CentralUiBridge>();
        click_text(&window, "Notes", false).await;
        assert!(!bridge.get_all_objects_open(), "Notes left it open");
        open_page(&window).await;
        crate::harness::click(&window, "SHL.DOK.110.201.DSK").await;
        wait(150).await;
        assert!(!bridge.get_all_objects_open(), "Home left it open");
        window.global::<ShlBnt>().set_open(false);
        window
            .global::<SidebarUiBridge>()
            .invoke_select_type("task".into());
        wait(200).await;
        open_page(&window).await;
        assert_eq!(bridge.get_selected_type_key(), "task");
        click_text(&window, "Tasks", false).await;
        assert!(
            !bridge.get_all_objects_open(),
            "the type already selected (Tasks) left All objects open"
        );
    });
}

pub const CASES: &[Case] = &[
    Case {
        key: "ao-01",
        phases: &[opens_from_rail],
    },
    Case {
        key: "ao-02",
        phases: &[open_item],
    },
    Case {
        key: "ao-03",
        phases: &[search],
    },
    Case {
        key: "ao-04",
        phases: &[filters],
    },
    Case {
        key: "ao-05",
        phases: &[sort],
    },
    Case {
        key: "ao-06",
        phases: &[new_and_arrow],
    },
    Case {
        key: "ao-09",
        phases: &[leaving],
    },
];
