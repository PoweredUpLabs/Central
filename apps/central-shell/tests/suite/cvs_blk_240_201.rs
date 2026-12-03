//! Dewey: `CVS.BLK.240.201.DSK` — file/image/audio/video/PDF as link or embed on BlockDoc.

use std::fs;

use db_core::{FileObjectMeta, VaultManager};
use editor_block::{BlockId, BlockKindV2, BlockTreeStateMachine};
use ui_bridge::{EditorIntent, UiIntent, UiViewportSnapshot};

fn open_page(vault: &mut VaultManager) -> (UiViewportSnapshot, String) {
    let mut snapshot = UiViewportSnapshot::from_vault(vault, "space-personal-vault");
    snapshot.apply_intent_with_vault(
        vault,
        &UiIntent::CreateObject {
            type_key: "note".into(),
            title: "Media kinds".into(),
            initial_status: None,
        },
    );
    let object_id = snapshot.active_object_card.as_ref().unwrap().id.clone();
    if let Ok(Some(doc)) = vault.get_object(&object_id) {
        let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes)
            .unwrap_or_else(|_| BlockTreeStateMachine::new());
        {
            let mut body = sm.block_doc();
            let _ = body.ensure_body();
            if body.outline().map(|o| o.is_empty()).unwrap_or(true) {
                let _ = body.insert_child(&BlockId::root(), 0, BlockKindV2::Paragraph);
            }
        }
        let _ = vault.save_object_automerge_bytes(&object_id, sm.to_automerge_bytes());
    }
    snapshot.apply_intent_with_vault(
        vault,
        &UiIntent::OpenObject {
            object_id: object_id.clone(),
        },
    );
    (snapshot, object_id)
}

pub fn cvs_blk_240_201_file_image_audio_video_pdf_link_or_embed() {
    let dir = tempfile::tempdir().unwrap();
    let mut vault = VaultManager::init_or_load(dir.path()).unwrap();
    let (mut snapshot, object_id) = open_page(&mut vault);
    let after = snapshot.active_object_blocks[0].id.clone();

    let samples: [(&str, &[u8], bool); 5] = [
        ("notes.txt", b"plain", true),
        ("cover.png", b"PNG", false),
        ("memo.wav", b"RIFF", true),
        ("clip.mp4", b"ftyp", false),
        ("spec.pdf", b"%PDF", true),
    ];
    let mut after_id = after;
    let mut summaries = Vec::new();
    for (name, bytes, as_link) in samples {
        let path = dir.path().join(name);
        fs::write(&path, bytes).unwrap();
        snapshot.apply_intent_with_vault(
            &mut vault,
            &UiIntent::Editor {
                object_id: object_id.clone(),
                op: EditorIntent::InsertMedia {
                    after: after_id.clone(),
                    path,
                    as_link,
                },
            },
        );
        let doc = vault.get_object(&object_id).unwrap().unwrap();
        let mut sm = BlockTreeStateMachine::from_automerge_bytes(&doc.automerge_bytes).unwrap();
        let outline = sm.block_doc().outline().unwrap();
        let media = outline
            .iter()
            .rev()
            .find(|b| b.kind == BlockKindV2::Media)
            .expect("media");
        after_id = media.id.0.clone();
        let kind = media
            .props
            .get("media_kind")
            .and_then(|v| v.as_str())
            .unwrap_or("?");
        let presentation = media
            .props
            .get("presentation")
            .and_then(|v| v.as_str())
            .unwrap_or("?");
        let cid = media
            .props
            .get("cid")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let file_id = media
            .props
            .get("file_object_id")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        assert!(!cid.is_empty());
        let file_doc = vault.get_object(file_id).unwrap().unwrap();
        assert_eq!(FileObjectMeta::from_doc(&file_doc).unwrap().cid, cid);
        summaries.push(format!("{kind}:{presentation}"));
    }
    assert_eq!(
        summaries.join(","),
        "file:link,image:embed,audio:link,video:embed,pdf:link"
    );
}
