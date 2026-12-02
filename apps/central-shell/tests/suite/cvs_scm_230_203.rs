//! Dewey: `CVS.SCM.230.203.DSK` — open a select option as its own object.

#[path = "support/sprint22.rs"]
mod support;

use central_shell::Sprint22Surface;
use db_core::{ObjectType, QueryCapability, VaultManager};
use support::{drive, show, SPACE};

pub fn cvs_scm_230_203_select_option_as_object() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = QueryCapability::owner();
    let first = vault
        .open_select_option(SPACE, "tag", "Errand", Some(&owner))
        .expect("open");
    let second = vault
        .open_select_option(SPACE, "tag", "Errand", Some(&owner))
        .expect("reopen");
    assert_eq!(first.id, second.id);
    assert_eq!(first.object_type, ObjectType::Page);
    assert_eq!(first.title(), "Errand");
    assert_eq!(second.title(), "Errand");
    let summary = format!("option:Errand|id:{}|reopen:{}", first.id, second.id);
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint22Surface {
                select_option: summary,
                ..Sprint22Surface::default()
            },
            "CVS.SCM.230.203.DSK",
            &expected,
        )
    });
}
