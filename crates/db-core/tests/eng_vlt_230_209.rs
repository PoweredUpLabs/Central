//! Dewey: `ENG.VLT.230.209.COR` — number zero is a real value when the cell is idle.

use db_core::{
    number_cell_display, number_value_is_set, NumberCellFocus, ObjectType, PropertyValue,
    VaultManager,
};

#[test]
fn eng_vlt_230_209_number_zero_is_a_real_value() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = "space-personal-vault";
    let note = vault
        .create_object(space, ObjectType::Note, "Count", None)
        .unwrap();

    vault
        .set_number_property(&note.id, "qty", 0.0, true)
        .unwrap();

    let stored = vault.get_object(&note.id).unwrap().unwrap();
    assert_eq!(
        stored.public_properties.get("qty"),
        Some(&PropertyValue::Number(0.0))
    );
    assert!(number_value_is_set(stored.public_properties.get("qty")));

    let idle = vault
        .number_cell_text(&note.id, "qty", NumberCellFocus::Idle)
        .unwrap();
    assert_eq!(idle, "0");
    assert_eq!(
        number_cell_display(Some(&PropertyValue::Number(0.0)), NumberCellFocus::Idle),
        "0"
    );
    assert_eq!(
        number_cell_display(None, NumberCellFocus::Idle),
        ""
    );

    let focused = vault
        .number_cell_text(&note.id, "qty", NumberCellFocus::Focused)
        .unwrap();
    assert_eq!(focused, "0");
}
