//! Dewey: `AGT.OBJ.210.503.DSK` — invited Spaces: create + bulk edit via vault write API.

use central_plugin_ai::assistant::{
    assistant_create_and_bulk_edit, invite_assistant_to_space, AssistantModelChoice,
};
use db_core::{ObjectType, PropertyValue, VaultManager};

const SPACE: &str = "space-personal-vault";

pub fn agt_obj_210_503_create_and_bulk_edit_in_invited_space() {
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    invite_assistant_to_space(&vault, SPACE).expect("invite");
    let seed_a = vault
        .create_object(SPACE, ObjectType::Note, "Alpha", Some("Todo"))
        .expect("a");
    let seed_b = vault
        .create_object(SPACE, ObjectType::Note, "Beta", Some("Todo"))
        .expect("b");
    let result = assistant_create_and_bulk_edit(
        &vault,
        true,
        SPACE,
        "Assistant note",
        &[seed_a.id, seed_b.id],
        "status",
        PropertyValue::Text("Done".into()),
        AssistantModelChoice::Remote,
    )
    .expect("assistant write");
    assert_eq!(result.bulk_count, 2);
    assert_eq!(result.model, AssistantModelChoice::Remote);
    assert!(!result.created_id.is_empty());
}
