//! Dewey: `CVS.QRY.240.104.DSK` — play audio or video from a gallery card without opening it.

#[path = "support/sprint28.rs"]
mod support;

use central_shell::Sprint28Surface;
use db_core::{ObjectType, VaultManager};
use support::{drive, show, SPACE};

pub fn cvs_qry_240_104_play_audio_or_video_from_gallery_card() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let view = vault
        .save_sprint28_view(SPACE, None, "Gallery", None, &[], &[], &[])
        .expect("view");
    let audio = vault
        .create_object(SPACE, ObjectType::Audio, "Voice note", None)
        .expect("audio");
    let video = vault
        .create_object(SPACE, ObjectType::Video, "Demo", None)
        .expect("video");
    let played_audio = vault
        .play_gallery_card(&view.view_id, &audio.id)
        .expect("play audio");
    let played_video = vault
        .play_gallery_card(&view.view_id, &video.id)
        .expect("play video");
    assert!(played_audio.playing && played_video.playing);
    assert!(!played_audio.opened_object && !played_video.opened_object);
    assert_eq!(played_audio.kind, "audio");
    assert_eq!(played_video.kind, "video");
    assert_eq!(played_audio.object_id, audio.id);
    assert_eq!(played_video.object_id, video.id);
    let summary = "audio:playing|opened:no|video:playing|opened:no".to_string();
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint28Surface {
                gallery_play: summary,
                ..Sprint28Surface::default()
            },
            "CVS.QRY.240.104.DSK",
            &expected,
        )
    });
}
