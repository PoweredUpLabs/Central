//! Dewey: `CVS.DSH.310.105.DSK` — file-backup widget counts.

use central_shell::dashboard::{
    count_file_backups, format_file_backup_counts, FileBackupState,
};
use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

#[test]
fn cvs_dsh_310_105_file_backup_widget_counts() {
    i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let counts = count_file_backups(&[
            FileBackupState::Stored,
            FileBackupState::Sending,
            FileBackupState::Stored,
            FileBackupState::StorageLimited,
        ]);
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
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

        slint::quit_event_loop().unwrap();
    })
    .unwrap();

    slint::run_event_loop().unwrap();
}
