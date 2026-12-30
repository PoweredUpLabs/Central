//! Dewey: `SHL.RAL.410.101.DSK` — the space switcher popover that opens from the
//! widgets sidebar header (`SHL.RAL.020.001.DSK@switch`). Its rows reuse the codes of
//! the actions they perform: `SHL.DOK.210.201.DSK@switcher:<space-id>` selects a
//! space. New space is not here: it lives in the account menu (`SHL.STM.410.005.DSK`).

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_ral_410_101_space_switcher_popover() {
    common::run_shell(|window| async move {
        let (_dir, mut vault) = common::personal_vault();
        let snapshot = common::apply(
            &mut vault,
            &ui_bridge::UiIntent::CreateSpace {
                name: "Studio".to_string(),
                is_private: true,
            },
        );
        let studio = snapshot
            .ui_spaces
            .iter()
            .find(|space| space.is_active)
            .expect("active space")
            .id
            .clone();
        assert_ne!(studio, common::SPACE);
        common::bind(&window, &snapshot);
        let state = Rc::new(RefCell::new((vault, snapshot)));

        let bridge = window.global::<central_shell::CentralUiBridge>();
        {
            let weak = window.as_weak();
            let state = state.clone();
            bridge.on_select_space(move |space_id| {
                let window = weak.upgrade().unwrap();
                let mut guard = state.borrow_mut();
                let (vault, snapshot) = &mut *guard;
                snapshot.apply_intent_with_vault(
                    vault,
                    &ui_bridge::UiIntent::SwitchSpace {
                        space_id: space_id.to_string(),
                    },
                );
                common::bind(&window, snapshot);
            });
        }

        // Closed: no popover and no switcher rows.
        assert_eq!(common::label_count(&window, "SHL.RAL.410.101.DSK"), 0);
        assert_eq!(
            common::label_count(&window, "SHL.DOK.210.201.DSK@switcher:*"),
            0
        );

        common::click_label(&window, "SHL.RAL.020.001.DSK@switch").await;
        let popover = common::labeled(&window, "SHL.RAL.410.101.DSK@open");
        assert_eq!(popover.len(), 1, "popover frame");
        let rows = common::labeled(&window, "SHL.DOK.210.201.DSK@switcher:*");
        assert_eq!(rows.len(), 2, "one row per space");
        for row in &rows {
            assert!(common::inside(&popover[0], row), "row inside popover");
        }
        let studio_row =
            common::labeled(&window, &format!("SHL.DOK.210.201.DSK@switcher:{studio}"));
        assert_eq!(studio_row[0].accessible_item_selected(), Some(true));
        assert_eq!(
            common::label_count(&window, "SHL.DOK.410.201.DSK@switcher:new"),
            0,
            "New space is in the account menu, not the switcher"
        );

        // Pick the personal space: it becomes active and the popover closes.
        common::click_label(
            &window,
            &format!("SHL.DOK.210.201.DSK@switcher:{}", common::SPACE),
        )
        .await;
        assert!(!bridge.get_space_switcher_open(), "popover closed");
        assert_eq!(common::label_count(&window, "SHL.RAL.410.101.DSK"), 0);
        {
            let guard = state.borrow();
            let active = guard
                .1
                .ui_spaces
                .iter()
                .find(|space| space.is_active)
                .expect("active space");
            assert_eq!(active.id, common::SPACE, "active space changed");
        }
    });
}
