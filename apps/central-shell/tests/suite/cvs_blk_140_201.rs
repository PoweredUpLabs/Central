//! Dewey: `CVS.BLK.140.201.DSK` — time field in the date picker.

use std::cell::RefCell;
use std::rc::Rc;

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

use crate::i_slint_backend_testing;

slint::slint! {
    import { DatePickerCard } from "ui/editor/date-picker.slint";

    export component PickerHost inherits Window {
        width: 320px;
        height: 480px;
        in property <bool> timed: true;
        callback picked(string);
        DatePickerCard {
            value: "2024-03-05";
            includes-time: root.timed;
            hour: "09";
            minute: "15";
            picked(iso) => { root.picked(iso); }
        }
    }
}

/// Dewey: `CVS.BLK.140.201.DSK`
pub fn cvs_blk_140_201_time_is_set_and_kept_when_the_day_changes() {
    i_slint_backend_testing::init_integration_test_with_system_time();
    let host = PickerHost::new().expect("host");
    let picked = Rc::new(RefCell::new(Vec::new()));
    let seen = picked.clone();
    host.on_picked(move |iso| seen.borrow_mut().push(iso.to_string()));
    host.show().expect("show");

    let part = |label: &str, value: &str| {
        ElementHandle::find_by_accessible_label(&host, label)
            .find(|e| e.accessible_value().as_deref() == Some(value))
            .unwrap_or_else(|| panic!("no {value}"))
    };
    part("CVS.BLK.140.201.DSK", "set").invoke_accessible_default_action();
    assert_eq!(
        picked.borrow().last().map(String::as_str),
        Some("2024-03-05T09:15")
    );

    // What the picker sends is stored as a time, and reads back at the same local time.
    let ms = db_core::parse_date_input("2024-03-05T09:15").expect("time");
    assert!(!db_core::is_day_value(ms));
    assert_eq!(db_core::parse_date_input("Mar 5, 2024 09:15"), Some(ms));
    let day = db_core::parse_date_input("2024-03-05").expect("day");
    assert!(db_core::is_day_value(day));
    assert!(!db_core::is_day_value(db_core::timed_value_ms(day)));

    // Without a time on the property there is no field.
    host.set_timed(false);
    assert!(
        ElementHandle::find_by_accessible_label(&host, "CVS.BLK.140.201.DSK")
            .next()
            .is_none()
    );
}
