//! Twins of "Notifications and bell #943".

use std::path::PathBuf;

use ::i_slint_backend_testing::{AccessibleRole, ElementHandle};
use central_shell::{CentralShell, CentralUiBridge};
use slint::platform::{Key, PointerEventButton};
use slint::ComponentHandle;

use crate::harness::{click_at, found, key, wait, Case};
use crate::seeded::seeded;

const BELL: &str = "SHL.TOP.140.104.DSK";
const INBOX: &str = "SHL.NTF.010.001.DSK";

async fn bell(window: &CentralShell) {
    let all: Vec<_> = ElementHandle::find_by_accessible_label(window, BELL)
        .filter(|e| e.accessible_role() == Some(AccessibleRole::Button))
        .collect();
    assert_eq!(all.len(), 1, "one bell");
    all[0].single_click(PointerEventButton::Left).await;
    wait(100).await;
}

fn open(window: &CentralShell) -> bool {
    window
        .global::<CentralUiBridge>()
        .get_notification_inbox_open()
}

fn inbox(window: &CentralShell) -> Option<ElementHandle> {
    ElementHandle::find_by_accessible_label(window, INBOX)
        .find(|e| e.accessible_role() == Some(AccessibleRole::Groupbox))
}

fn opens_and_closes(home: PathBuf) {
    seeded(&home, |window, _| async move {
        assert!(inbox(&window).is_none());
        bell(&window).await;
        assert!(open(&window));
        let panel = inbox(&window).expect("inbox shown");
        assert!(
            panel.absolute_position().x < 120.0 && (panel.size().width - 256.0).abs() < 1.0,
            "not in the left rail's place: x={} width={}",
            panel.absolute_position().x,
            panel.size().width
        );
        bell(&window).await;
        assert!(!open(&window));
        assert!(inbox(&window).is_none(), "rail should return");
    });
}

fn empty(home: PathBuf) {
    seeded(&home, |window, _| async move {
        bell(&window).await;
        assert!(
            !found(&window, "You're all caught up").is_empty(),
            "empty text"
        );
        assert_eq!(
            window
                .global::<CentralUiBridge>()
                .get_unread_notification_count(),
            0
        );
        // The header's visible "N new" text; the panel's accessibility string always says "0 new".
        assert!(found(&window, "0 new").is_empty(), "shows a \"new\" count");
    });
}

fn rail_collapsed(home: PathBuf) {
    seeded(&home, |window, _| async move {
        window
            .global::<CentralUiBridge>()
            .set_space_sidebar_collapsed(true);
        wait(150).await;
        bell(&window).await;
        let panel = inbox(&window).expect("inbox");
        assert!((panel.size().width - 320.0).abs() < 1.0, "not floating");
        click_at(&window, 1200.0, 700.0);
        wait(100).await;
        assert!(!open(&window), "outside click should close it");
    });
}

fn escape(home: PathBuf) {
    seeded(&home, |window, _| async move {
        bell(&window).await;
        let panel = inbox(&window).expect("inbox");
        let (at, size) = (panel.absolute_position(), panel.size());
        click_at(&window, at.x + size.width / 2.0, at.y + size.height / 2.0);
        wait(60).await;
        assert!(open(&window), "a click inside closed it");
        key(&window, Key::Escape);
        wait(60).await;
        assert!(!open(&window), "Escape did not close it");
    });
}

pub const CASES: &[Case] = &[
    Case {
        key: "nt-01",
        phases: &[opens_and_closes],
    },
    Case {
        key: "nt-02",
        phases: &[empty],
    },
    Case {
        key: "nt-03",
        phases: &[rail_collapsed],
    },
    Case {
        key: "nt-04",
        phases: &[escape],
    },
];
