//! Dewey: `CVS.BLK.240.202.DSK` — bookmark fetch of title, description, and preview image.

include!("support/sprint20_harness.rs");

#[test]
fn cvs_blk_240_202_bookmark_fetches_title_description_and_image() {
    run_sprint20(|window| async move {
        let before = label_value(&window, "CVS.BLK.240.202.DSK");
        assert_eq!(before, "title:|description:|image:");
        click_label(&window, "CVS.BLK.240.202.DSK").await;
        let after = label_value(&window, "CVS.BLK.240.202.DSK");
        assert!(after.contains("title:Central Field Notes"), "{after}");
        assert!(
            after.contains("description:A portable note about the seed library"),
            "{after}"
        );
        assert!(
            after.contains("image:https://central.local/previews/field-notes.png"),
            "{after}"
        );
    });
}
