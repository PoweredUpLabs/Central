//! Dewey: `ENG.VLT.320.217.COR` — Default template property on a type (#205).

use std::collections::BTreeMap;

use db_core::{ObjectLayout, PropertyValue, VaultManager};

const SPACE: &str = "space-personal-vault";

#[test]
fn eng_vlt_320_217_default_template_property() {
    let dir = tempfile::tempdir().unwrap();
    let (type_id, beta_id) = {
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let ty = vault
            .create_type_object(
                SPACE,
                "cookbook",
                "Cookbook",
                "Cookbooks",
                ObjectLayout::Basic,
            )
            .unwrap();
        let body = |text: &str| BTreeMap::from([("body".into(), PropertyValue::Text(text.into()))]);
        let alpha = vault
            .create_type_template(SPACE, "cookbook", "Alpha", body("Alpha body"), true)
            .unwrap();
        let beta = vault
            .create_type_template(SPACE, "cookbook", "Beta", body("Summary: soup"), false)
            .unwrap();
        assert_eq!(
            vault.default_template_id(SPACE, "cookbook").unwrap(),
            Some(alpha.id.clone()),
            "a template made default on create is the type's default"
        );
        vault
            .set_type_default_template_id(&ty.id, Some(beta.id.clone()))
            .unwrap();
        (ty.id, beta.id)
    };

    // Reopen: the default lives on the type object.
    let vault = VaultManager::init_or_load(dir.path()).unwrap();
    let ty = vault.get_object(&type_id).unwrap().unwrap();
    assert_eq!(
        ty.public_properties
            .get("default_template_id")
            .and_then(PropertyValue::as_text),
        Some(beta_id.as_str())
    );
    let default = vault.default_template_id(SPACE, "cookbook").unwrap();
    assert_eq!(default.as_deref(), Some(beta_id.as_str()));

    // A new object of the type starts from the default template.
    let made = vault
        .create_object_from_type_template(SPACE, &beta_id, Some("Soup"))
        .unwrap();
    assert_eq!(
        made.public_properties
            .get("body")
            .and_then(PropertyValue::as_text),
        Some("Summary: soup")
    );
    assert_eq!(vault.template_stamp(&made.id).unwrap().template_id, beta_id);
}
