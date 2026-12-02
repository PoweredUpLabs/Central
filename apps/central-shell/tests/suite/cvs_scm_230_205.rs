//! Dewey: `CVS.SCM.230.205.DSK` — a departed member stays until the value changes.

#[path = "support/sprint22.rs"]
mod support;

use central_shell::Sprint22Surface;
use db_core::{ObjectType, VaultManager};
use support::{drive, show, SPACE};

pub fn cvs_scm_230_205_member_property_keeps_departed() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let note = vault
        .create_object(SPACE, ObjectType::Note, "Roster", None)
        .expect("note");
    vault
        .set_member_idents(
            &note.id,
            "assignee",
            &["ada".to_string(), "ben".to_string()],
        )
        .expect("set");
    let before = vault
        .read_member_idents(&note.id, "assignee", &["ada".to_string()])
        .expect("read");
    assert_eq!(before.stored, vec!["ada".to_string(), "ben".to_string()]);
    assert_eq!(before.departed, vec!["ben".to_string()]);
    vault
        .set_member_idents(&note.id, "assignee", &["ada".to_string()])
        .expect("change");
    let after = vault
        .read_member_idents(&note.id, "assignee", &["ada".to_string()])
        .expect("reread");
    assert_eq!(after.stored, vec!["ada".to_string()]);
    assert!(after.departed.is_empty());
    let summary = "stored:ada,ben|left:ben|changed:ada|left:none".to_string();
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint22Surface {
                members: summary,
                ..Sprint22Surface::default()
            },
            "CVS.SCM.230.205.DSK",
            &expected,
        )
    });
}
