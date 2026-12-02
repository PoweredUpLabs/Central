//! Dewey: `CVS.QRY.220.204.DSK` — kanban cards can show the object cover.

#[path = "support/sprint28.rs"]
mod support;

use central_shell::Sprint28Surface;
use db_core::sprint28::KanbanCover;
use db_core::{ObjectType, PropertyValue, VaultManager};
use support::{drive, owner, show, SPACE};

pub fn cvs_qry_220_204_kanban_cards_show_object_cover() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let cap = owner();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let view = vault
        .save_sprint28_view(SPACE, None, "Board", Some(&ObjectType::Task), &[], &[], &[])
        .expect("view");
    let card = vault
        .create_object(SPACE, ObjectType::Task, "Launch", None)
        .expect("card");
    vault
        .set_typed_property(
            &card.id,
            "cover",
            PropertyValue::Text("cover-launch.png".to_string()),
            true,
        )
        .expect("cover");
    vault
        .save_kanban_cover(
            &view.view_id,
            &KanbanCover {
                show_cover: true,
                cover_key: "cover".to_string(),
            },
        )
        .expect("save");
    let shown = vault
        .kanban_cards(&view.view_id, Some(&cap))
        .expect("cards");
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].title, "Launch");
    assert_eq!(shown[0].cover, "cover-launch.png");
    vault
        .save_kanban_cover(
            &view.view_id,
            &KanbanCover {
                show_cover: false,
                cover_key: "cover".to_string(),
            },
        )
        .expect("hide");
    let hidden = vault
        .kanban_cards(&view.view_id, Some(&cap))
        .expect("hidden");
    assert_eq!(hidden[0].cover, "");
    let summary = format!("show:{}|hide:empty", shown[0].cover);
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint28Surface {
                kanban_cover: summary,
                ..Sprint28Surface::default()
            },
            "CVS.QRY.220.204.DSK",
            &expected,
        )
    });
}
