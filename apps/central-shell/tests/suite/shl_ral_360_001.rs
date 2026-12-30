//! Dewey: `SHL.RAL.360.001.DSK` — Up and Down on a left rail row move the keyboard focus to the
//! previous or next row (the same step Tab and Shift+Tab take). Arrow keys on rows only; section
//! headings and menus keep their own keys.

mod common;

use std::cell::Cell;
use std::rc::Rc;

use slint::platform::{Key, WindowEvent};
use slint::ComponentHandle;

fn press(window: &central_shell::CentralShell, key: Key) {
    let text: slint::SharedString = key.into();
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text });
}

pub fn shl_ral_360_001_arrow_keys_step_between_rail_rows() {
    common::run_shell(|window| async move {
        let (_dir, vault) = common::personal_vault();
        let snapshot = common::reload(&vault);
        common::bind(&window, &snapshot);

        let sidebar = window.global::<central_shell::SidebarUiBridge>();
        let steps: Rc<Cell<(i32, i32)>> = Rc::default();
        {
            let steps = steps.clone();
            let weak = window.as_weak();
            sidebar.on_focus_step(move |direction| {
                let (up, down) = steps.get();
                steps.set(if direction < 0 {
                    (up + 1, down)
                } else {
                    (up, down + 1)
                });
                if let Some(window) = weak.upgrade() {
                    central_shell::step_focus(&window, direction);
                }
            });
        }

        // Tab to the first rail row, then Down asks for the next stop.
        let mut found = false;
        for _ in 0..40 {
            press(&window, Key::Tab);
            press(&window, Key::DownArrow);
            if steps.get().1 > 0 {
                found = true;
                break;
            }
        }
        assert!(found, "Down on a rail row asks the shell to step focus");
        press(&window, Key::UpArrow);
        assert!(
            steps.get().0 > 0,
            "Up on a rail row asks the shell to step focus back"
        );
    });
}
