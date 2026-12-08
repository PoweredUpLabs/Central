//! Dewey: `CVS.SHR.230.202.DSK` — removing a member offers a Space export, then drops access even if open.

include!("support/sprint31_harness.rs");

#[test]
fn cvs_shr_230_202_removal_offers_export_then_drops_open_access() {
    run_sprint31(|window| async move {
        let before = label_value(&window, "CVS.SHR.230.202.DSK");
        assert!(before.contains("removal:idle"), "{before}");
        click_label(&window, "CVS.SHR.230.202.DSK").await;
        let removed = label_value(&window, "CVS.SHR.230.202.DSK");
        assert!(removed.contains("export:offered"), "{removed}");
        assert!(removed.contains("access:dropped"), "{removed}");
        assert!(removed.contains("was_open:1"), "{removed}");
        assert!(removed.contains("ucan:revoked"), "{removed}");
        assert!(removed.contains("path:"), "{removed}");
        assert!(!removed.to_ascii_lowercase().contains("acl"), "{removed}");
        assert!(
            !removed.to_ascii_lowercase().contains("invite link"),
            "{removed}"
        );
        assert!(
            !removed.to_ascii_lowercase().contains("guest key"),
            "{removed}"
        );
        assert!(
            !removed.to_ascii_lowercase().contains("read receipt"),
            "{removed}"
        );
    });
}
