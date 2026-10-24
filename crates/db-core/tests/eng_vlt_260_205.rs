//! Dewey: `ENG.VLT.260.205.COR` — invalid multi-op edit leaves the object unchanged.

use db_core::{ObjectEditOp, ObjectType, PropertyValue, VaultManager};

#[test]
fn eng_vlt_260_205_invalid_multi_op_leaves_object_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let space = "space-personal-vault";
    let page = vault
        .create_object(space, ObjectType::Page, "Outline", None)
        .unwrap();
    vault
        .set_typed_property(
            &page.id,
            "status",
            PropertyValue::Text("open".into()),
            true,
        )
        .unwrap();
    let before = vault.get_object(&page.id).unwrap().unwrap();

    let ok = vault
        .apply_object_edits(
            &page.id,
            &[
                ObjectEditOp::SetOutlineTitle {
                    title: "Renamed".into(),
                },
                ObjectEditOp::SetBlock {
                    index: 0,
                    text: "First block".into(),
                },
                ObjectEditOp::SetProperty {
                    key: "status".into(),
                    value: PropertyValue::Text("done".into()),
                    is_public: true,
                },
            ],
        )
        .unwrap();
    assert_eq!(ok.title(), "Renamed");
    assert_eq!(
        ok.public_properties.get("status"),
        Some(&PropertyValue::Text("done".into()))
    );

    let failed = vault.apply_object_edits(
        &page.id,
        &[
            ObjectEditOp::SetProperty {
                key: "status".into(),
                value: PropertyValue::Text("wip".into()),
                is_public: true,
            },
            ObjectEditOp::SetOutlineTitle {
                title: String::new(),
            },
            ObjectEditOp::SetProperty {
                key: "status".into(),
                value: PropertyValue::Text("should-not-apply".into()),
                is_public: true,
            },
        ],
    );
    assert!(failed.is_err());

    let after = vault.get_object(&page.id).unwrap().unwrap();
    assert_eq!(after.title(), "Renamed");
    assert_eq!(
        after.public_properties.get("status"),
        Some(&PropertyValue::Text("done".into())),
        "invalid op must leave the object unchanged"
    );
    assert_eq!(
        after.public_properties.get("block_0"),
        Some(&PropertyValue::Text("First block".into()))
    );
    let _ = before;
}
