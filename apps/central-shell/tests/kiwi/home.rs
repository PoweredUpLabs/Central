//! Twins of "Home rename #1132".

use std::path::PathBuf;

use ::i_slint_backend_testing::ElementHandle;
use central_shell::{CentralShell, ShlBnt};
use slint::platform::WindowEvent;
use slint::ComponentHandle;

use crate::harness::{click, found, one, wait, Case};
use crate::seeded::seeded;

const PIN: &str = "SHL.DOK.110.201.DSK";

fn old_name(window: &CentralShell) -> bool {
    ["Command Center", "Command center", "COMMAND CENTER"]
        .iter()
        .any(|name| !found(window, name).is_empty())
}

fn title(window: &CentralShell, text: &str) -> bool {
    found(window, text).iter().any(|e| e.size().height > 20.0)
}

fn names(home: PathBuf) {
    seeded(&home, |window, _| async move {
        let pin = one(&window, PIN);
        let tips = |w: &CentralShell| {
            ElementHandle::find_by_accessible_label(w, "SHL.ENT.011.059.DSK").count()
        };
        let before = tips(&window);
        let (at, size) = (pin.absolute_position(), pin.size());
        window.window().dispatch_event(WindowEvent::PointerMoved {
            position: slint::LogicalPosition::new(
                at.x + size.width / 2.0,
                at.y + size.height / 2.0,
            ),
        });
        wait(700).await;
        assert_eq!(tips(&window), before + 1, "no tooltip on hover");
        // The tooltip draws the same words the pin announces.
        assert_eq!(
            one(&window, PIN).accessible_description().as_deref(),
            Some("Home")
        );
        assert!(!old_name(&window));
        click(&window, PIN).await;
        wait(150).await;
        assert!(window.global::<ShlBnt>().get_open(), "Home did not open");
        assert!(title(&window, "Home"), "no Home title");
        assert!(!old_name(&window), "the old name is still shown");
    });
}

fn home_and_overview(home: PathBuf) {
    seeded(&home, |window, _| async move {
        click(&window, PIN).await;
        wait(150).await;
        let dash = window.global::<ShlBnt>();
        assert!(dash.get_open() && title(&window, "Home"));
        click(&window, "SHL.BNT.240.102.DSK").await;
        wait(150).await;
        assert_eq!(dash.get_scope(), "space_overview");
        if !dash.get_open() {
            panic!("Space Overview closed the panel");
        }
        assert!(title(&window, "Space Overview"), "no Space Overview title");
        click(&window, "SHL.BNT.240.101.DSK").await;
        wait(150).await;
        assert_eq!(dash.get_scope(), "command_center");
        assert!(title(&window, "Home"), "no Home title on return");
    });
}

pub const CASES: &[Case] = &[
    Case {
        key: "hr-01",
        phases: &[names],
    },
    Case {
        key: "hr-02",
        phases: &[home_and_overview],
    },
];
