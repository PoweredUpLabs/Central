//! Dewey: `SHL.TOP.140.401.DSK` — Share Object UCAN context trigger.

use std::cell::RefCell;
use std::rc::Rc;

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_top_140_401_share_ucan_trigger() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        window.show().unwrap();
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 920.0));
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let seen = Rc::new(RefCell::new(String::new()));
        let seen_slot = seen.clone();
        bridge.on_share_object_to_space(move |object_id, target_space| {
            *seen_slot.borrow_mut() = format!("{object_id}->{target_space}");
        });

        let mut card = bridge.get_active_object();
        card.id = "obj-1".into();
        bridge.set_active_object(card);
        bridge.set_share_target_space("space-studio".into());

        let share: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "SHL.TOP.140.401.DSK").collect();
        assert_eq!(share.len(), 1);
        assert_eq!(share[0].accessible_value().as_deref(), Some("closed"));
        assert_eq!(
            share[0].accessible_description().as_deref(),
            Some("space-studio")
        );

        share[0].single_click(PointerEventButton::Left).await;
        assert!(bridge.get_share_context_open());
        assert_eq!(share[0].accessible_value().as_deref(), Some("open"));

        let grant: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "Create share grant").collect();
        assert_eq!(grant.len(), 1);
        grant[0].single_click(PointerEventButton::Left).await;
        assert_eq!(
            bridge.get_share_trigger_label().as_str(),
            "ucan:obj-1->space-studio"
        );
        assert_eq!(seen.borrow().as_str(), "obj-1->space-studio");

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
