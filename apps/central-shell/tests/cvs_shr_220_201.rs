//! Dewey: `CVS.SHR.220.201.DSK` — members list, invite, and leave as UCAN capabilities.

include!("support/sprint20_harness.rs");

#[test]
fn cvs_shr_220_201_members_invite_and_leave_are_ucan_capabilities() {
    run_sprint20(|window| async move {
        let before = label_value(&window, "CVS.SHR.220.201.DSK");
        assert!(before.contains("members:0"), "{before}");
        click_label(&window, "CVS.SHR.220.201.DSK").await;
        let invited = label_value(&window, "CVS.SHR.220.201.DSK");
        assert!(invited.contains("members:1"), "{invited}");
        assert!(invited.contains("Ada"), "{invited}");
        assert!(invited.contains("can:space/read"), "{invited}");
        assert!(invited.contains("ucan:"), "{invited}");
        assert!(!invited.to_ascii_lowercase().contains("acl"), "{invited}");
        click_label(&window, "CVS.SHR.220.201.DSK").await;
        let left = label_value(&window, "CVS.SHR.220.201.DSK");
        assert!(left.contains("members:0"), "{left}");
        assert!(left.contains("ucan:revoked"), "{left}");
        assert!(left.contains("left:1"), "{left}");
    });
}
