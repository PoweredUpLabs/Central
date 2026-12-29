//! Dewey: `SHL.RAL.350.202.DSK` — a new type is a sidebar widget that can be hidden or removed.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::sprint23::prepare;
use common::{click_label, label_value, SPACE};
use db_core::{ObjectType, VaultManager};

pub fn shl_ral_350_202_type_widget_can_be_hidden_or_removed() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let layout = vault
        .create_custom_type(SPACE, "Cookbook", Vec::new())
        .expect("type");
    vault.focus_widget(SPACE, "cookbook").expect("focus");
    vault.set_widget_cap(SPACE, "cookbook", 2).expect("cap");
    for title in ["A", "B", "C", "D"] {
        vault
            .create_object(SPACE, layout.object_type.clone(), title, None)
            .expect(title);
    }
    let vault = Rc::new(RefCell::new(vault));
    let vault_ui = vault.clone();
    common::with_shell(move |window| async move {
        prepare(&window, &vault_ui, SPACE, "SHL.RAL.350.202.DSK");
        assert_eq!(
            label_value(&window, "SHL.RAL.350.202.DSK"),
            "type:Cookbook|widget:visible|rows:A,B|cap:2|type-remains:yes"
        );
        click_label(&window, "SHL.RAL.350.202.DSK").await;
        assert_eq!(
            label_value(&window, "SHL.RAL.350.202.DSK"),
            "type:Cookbook|widget:hidden|rows:|cap:2|type-remains:yes"
        );
        click_label(&window, "SHL.RAL.350.202.DSK").await;
        assert_eq!(
            label_value(&window, "SHL.RAL.350.202.DSK"),
            "type:Cookbook|widget:removed|rows:|cap:2|type-remains:yes"
        );
        let types = vault_ui
            .borrow()
            .list_types_with_counts(SPACE)
            .expect("types");
        assert!(types.iter().any(|(layout, count)| {
            layout.object_type == ObjectType::Custom("cookbook".to_string()) && *count == 4
        }));
    });
}
