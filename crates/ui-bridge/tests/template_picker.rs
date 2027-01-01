//! `CVS.SCM.400.101.DSK` / `CVS.SCM.400.102.DSK` — a new, empty object offers its
//! type's templates, starts from the picked one, and offers nothing once it holds text
//! (#734). Driven through the same intents as the app.

use db_core::{VaultManager, BLANK_TEMPLATE_START};
use ui_bridge::{SidebarIntent, TemplateIntent, UiIntent, UiViewportSnapshot};

const SPACE: &str = "space-personal-vault";

fn new_object(snapshot: &mut UiViewportSnapshot, vault: &mut VaultManager, key: &str) -> String {
    snapshot.apply_intent_with_vault(
        vault,
        &UiIntent::Sidebar(SidebarIntent::CreateObject {
            type_id: key.into(),
            template_id: Some(BLANK_TEMPLATE_START.into()),
        }),
    );
    snapshot.sidebar_session.create_result_id.clone()
}

fn write_first_line(snapshot: &mut UiViewportSnapshot, vault: &mut VaultManager, text: &str) {
    let object_id = snapshot.active_object_card.as_ref().unwrap().id.clone();
    let block_id = snapshot.active_object_blocks[0].id.clone();
    snapshot.apply_intent_with_vault(
        vault,
        &UiIntent::UpdateBlockText {
            object_id,
            block_id,
            new_text: text.into(),
        },
    );
}

fn start_from(
    snapshot: &mut UiViewportSnapshot,
    vault: &mut VaultManager,
    object: &str,
    from: &str,
) {
    snapshot.apply_intent_with_vault(
        vault,
        &UiIntent::Template(TemplateIntent::StartFrom {
            object_id: object.into(),
            template_id: from.into(),
        }),
    );
}

#[test]
fn a_new_object_starts_from_its_types_template() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);

    // No templates yet: a new note stays clean.
    new_object(&mut snapshot, &mut vault, "note");
    assert_eq!(snapshot.template_picker_object_id, "");

    // "New template" adds one and opens it in the editor, which offers no templates.
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::Template(TemplateIntent::NewForType {
            space_id: SPACE.into(),
            type_key: "note".into(),
        }),
    );
    let template = snapshot.ui_type_templates[0].clone();
    assert_eq!(template.name, "New Note");
    assert_eq!(template.target_type, "note");
    let open = snapshot.active_object_card.as_ref().unwrap().id.clone();
    assert_eq!(open, template.id);
    assert_eq!(snapshot.template_picker_object_id, "");
    write_first_line(&mut snapshot, &mut vault, "Agenda");

    // A task has no templates of its own; a new note offers the one above.
    new_object(&mut snapshot, &mut vault, "task");
    assert_eq!(snapshot.template_picker_object_id, "");
    let note = new_object(&mut snapshot, &mut vault, "note");
    assert_eq!(snapshot.template_picker_object_id, note);

    // Picking it brings its text, and the picker goes.
    start_from(&mut snapshot, &mut vault, &note, &template.id);
    assert_eq!(snapshot.templates_session.last_error, "");
    assert_eq!(snapshot.active_object_blocks[0].text, "Agenda");
    assert_eq!(snapshot.template_picker_object_id, "");
}

#[test]
fn text_or_a_blank_start_ends_the_offer() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let template = vault
        .create_type_template(SPACE, "task", "Bug report", Default::default(), false)
        .unwrap();
    let mut snapshot = UiViewportSnapshot::from_vault(&vault, SPACE);

    // Typing hides the picker, and a late pick can't replace what was written.
    let written = new_object(&mut snapshot, &mut vault, "task");
    assert_eq!(snapshot.template_picker_object_id, written);
    write_first_line(&mut snapshot, &mut vault, "Mine");
    assert_eq!(snapshot.template_picker_object_id, "");
    start_from(&mut snapshot, &mut vault, &written, &template.id);
    assert_ne!(snapshot.templates_session.last_error, "");
    assert_eq!(snapshot.active_object_blocks[0].text, "Mine");

    // So does a name.
    let named = new_object(&mut snapshot, &mut vault, "task");
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::UpdateObjectTitle {
            object_id: named,
            new_title: "Fix the boiler".into(),
        },
    );
    assert_eq!(snapshot.template_picker_object_id, "");

    // Blank keeps the object as it is, with the properties already set, and is remembered.
    let blank = new_object(&mut snapshot, &mut vault, "task");
    vault
        .set_object_property(&blank, "place", "text", "Attic", true)
        .unwrap();
    start_from(&mut snapshot, &mut vault, &blank, BLANK_TEMPLATE_START);
    assert_eq!(snapshot.templates_session.last_error, "");
    assert_eq!(snapshot.template_picker_object_id, "");
    let doc = vault.get_object(&blank).unwrap().unwrap();
    assert_eq!(
        doc.public_properties.get("place").and_then(|v| v.as_text()),
        Some("Attic")
    );
}
