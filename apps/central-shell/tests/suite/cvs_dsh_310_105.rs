//! Dewey: `CVS.DSH.310.105.DSK` — file-backup widget counts.

use central_shell::dashboard::{count_file_backups, format_file_backup_counts, FileBackupState};
use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

pub fn cvs_dsh_310_105_file_backup_widget_counts() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let counts = count_file_backups(&[
            FileBackupState::Stored,
            FileBackupState::Sending,
            FileBackupState::Stored,
            FileBackupState::StorageLimited,
        ]);
        let window = central_shell::CentralShell::new().expect("shell window");
        let dash = window.global::<central_shell::CvsDsh>();
        dash.set_files_stored(counts.stored as i32);
        dash.set_files_sending(counts.sending as i32);
        dash.set_files_storage_limited(counts.storage_limited as i32);
        dash.set_open(true);
        window
            .window()
            .set_size(slint::LogicalSize::new(1680.0, 920.0));
        window.show().unwrap();

        let card: Vec<_> =
            ElementHandle::find_by_accessible_label(&window, "CVS.DSH.310.105.DSK").collect();
        assert_eq!(card.len(), 1);
        assert_eq!(
            card[0].accessible_value().as_deref(),
            Some(format_file_backup_counts(&counts).as_str())
        );
        assert_eq!(counts.stored, 2);
        assert_eq!(counts.sending, 1);
        assert_eq!(counts.storage_limited, 1);

        // With a vault open, the counts are its real files, for the dashboard's scope.
        let (_dir, vault) = temp_vault();
        let work = {
            let vault = vault.lock().unwrap();
            let work = vault.create_space("Work", true).unwrap().space_id;
            for (space, name) in [("space-personal-vault", "a"), (&work, "b"), (&work, "c")] {
                vault
                    .create_file_object_from_bytes(space, name, "text/plain", name.as_bytes())
                    .unwrap();
            }
            work
        };
        central_shell::dashboard::wire_dashboard(&window, vault);
        assert!(wait_until(|| dash.get_files_stored() == 3).await);
        assert_eq!(dash.get_files_sending(), 0);
        assert_eq!(dash.get_files_storage_limited(), 0);
        window
            .global::<central_shell::CentralUiBridge>()
            .set_active_space_id(work.as_str().into());
        // Arriving in a Space closes an open dashboard; open it on that Space.
        wait_until(|| !dash.get_open()).await;
        dash.set_scope("space_overview".into());
        dash.set_open(true);
        assert!(wait_until(|| dash.get_files_stored() == 2).await);

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}

include!("support/dashboard_vault.rs");
