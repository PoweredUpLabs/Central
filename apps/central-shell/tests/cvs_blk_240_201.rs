//! Dewey: `CVS.BLK.240.201.DSK` — file, image, audio, video, and PDF as a link or an embed.

include!("support/sprint20_harness.rs");

#[test]
fn cvs_blk_240_201_file_image_audio_video_pdf_link_or_embed() {
    run_sprint20(|window| async move {
        let before = label_value(&window, "CVS.BLK.240.201.DSK");
        assert_eq!(
            before,
            "file:link,image:link,audio:link,video:link,pdf:link"
        );
        click_label(&window, "CVS.BLK.240.201.DSK").await;
        let after = label_value(&window, "CVS.BLK.240.201.DSK");
        assert_eq!(
            after,
            "file:embed,image:embed,audio:embed,video:embed,pdf:embed"
        );
    });
}
