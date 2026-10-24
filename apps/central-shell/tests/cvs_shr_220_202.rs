//! Dewey: `CVS.SHR.220.202.DSK` — holder of a Space root capability hands that root to another member.

include!("support/sprint31_harness.rs");

#[test]
fn cvs_shr_220_202_holder_hands_space_root_to_member() {
    run_sprint31(|window| async move {
        let before = label_value(&window, "CVS.SHR.220.202.DSK");
        assert!(before.contains("root:idle"), "{before}");
        click_label(&window, "CVS.SHR.220.202.DSK").await;
        let handed = label_value(&window, "CVS.SHR.220.202.DSK");
        assert!(handed.contains("root:handed"), "{handed}");
        assert!(handed.contains("can:space/admin"), "{handed}");
        assert!(handed.contains("aud:bea-sprint31-aud"), "{handed}");
        assert!(handed.contains("ucan:"), "{handed}");
        assert!(handed.contains("prf:"), "{handed}");
        assert!(handed.contains("member:Bea"), "{handed}");
        assert!(!handed.to_ascii_lowercase().contains("acl"), "{handed}");
    });
}
