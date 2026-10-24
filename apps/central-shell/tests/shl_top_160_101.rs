//! Dewey: `SHL.TOP.160.101.DSK` — long-running work shows progress and can be cancelled.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::sprint23::prepare;
use common::{click_label, label_value, SPACE};
use db_core::{VaultManager, WorkKind};

#[test]
fn shl_top_160_101_long_running_work_shows_progress_and_can_be_cancelled() {
    let dir = tempfile::tempdir().expect("vault dir");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    vault
        .start_work(SPACE, WorkKind::Import, 40)
        .expect("import");
    vault
        .start_work(SPACE, WorkKind::Export, 70)
        .expect("export");
    let vault = Rc::new(RefCell::new(vault));
    let vault_ui = vault.clone();
    common::with_shell(move |window| async move {
        prepare(&window, &vault_ui, SPACE, "SHL.TOP.160.101.DSK");
        assert_eq!(
            label_value(&window, "SHL.TOP.160.101.DSK"),
            "import:40|export:70"
        );
        click_label(&window, "SHL.TOP.160.101.DSK").await;
        assert_eq!(
            label_value(&window, "SHL.TOP.160.101.DSK"),
            "import:cancelled|export:70"
        );
        click_label(&window, "SHL.TOP.160.101.DSK").await;
        assert_eq!(
            label_value(&window, "SHL.TOP.160.101.DSK"),
            "import:cancelled|export:cancelled"
        );
    });
}
