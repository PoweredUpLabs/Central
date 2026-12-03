//! Sprint 27 media, canvas, and capture. One test per Dewey ID.

#[path = "support/sprint27.rs"]
mod support;

use std::fs;
use std::path::PathBuf;

use db_core::{
    CaptureTarget, ObjectType, PropertyValue, QueryCapability, QuickCaptureMenu, ShareCaptureKind,
    VaultManager, FOLDER_PATH_KEY, LINKED_FILE_KEY, VAULT_MOUNT_FORMAT,
};
use editor_block::{
    BookmarkDraft, CropRect, FreeformCanvas, ImageTools, InkPoint, LinkedFile, PageInk, PdfDocument,
};
use slint::ComponentHandle;
use support::{accessible_value, click_label, drive};

fn bridge(window: &central_shell::CentralWin11Shell) -> central_shell::Sprint27Bridge<'_> {
    window.global::<central_shell::Sprint27Bridge>()
}

fn temp_vault() -> Result<(tempfile::TempDir, VaultManager, String), String> {
    let dir = tempfile::tempdir().map_err(|err| err.to_string())?;
    let vault = VaultManager::init_or_load(dir.path()).map_err(|err| err.to_string())?;
    let space = vault
        .create_space("Sprint27", true)
        .map_err(|err| err.to_string())?;
    Ok((dir, vault, space.space_id))
}

/// Dewey: `CVS.BLK.240.205.DSK`
#[test]
fn cvs_blk_240_205() {
    drive(|window| async move {
        let mut image = ImageTools::new("img-cover", "Cover.png", b"PNG-CENTRAL-BYTES".to_vec());
        image.set_caption("Harbor at dusk");
        image
            .set_crop(CropRect {
                x: 8,
                y: 12,
                width: 320,
                height: 180,
            })
            .map_err(|err| err.to_string())?;
        image.copy_to_clipboard();
        let downloaded = image.download_original();
        if downloaded != b"PNG-CENTRAL-BYTES" {
            return Err("download did not return original bytes".into());
        }
        let value = image.summary();
        bridge(&window).set_cvs_blk_240_205(value.clone().into());
        click_label(&window, "CVS.BLK.240.205.DSK@crop-image").await?;
        let shown = accessible_value(&window, "CVS.BLK.240.205.DSK")?;
        if shown
            != "caption:Harbor at dusk|crop:320x180@8,12|clipboard:yes|download:yes|bytes:17"
        {
            return Err(format!("image tools label was {shown}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.240.206.DSK`
#[test]
fn cvs_blk_240_206() {
    drive(|window| async move {
        let mut pdf = PdfDocument::open("pdf-spec", "Spec.pdf", 3);
        pdf.annotate(1, "Check the title block", 12.0, 40.0)
            .map_err(|err| err.to_string())?;
        pdf.annotate(2, "Margin note", 8.0, 90.0)
            .map_err(|err| err.to_string())?;
        let value = pdf.summary();
        bridge(&window).set_cvs_blk_240_206(value.clone().into());
        click_label(&window, "CVS.BLK.240.206.DSK@annotate-pdf").await?;
        let shown = accessible_value(&window, "CVS.BLK.240.206.DSK")?;
        if shown != "open:yes|pages:3|notes:2|p1:Check the title block,p2:Margin note" {
            return Err(format!("pdf label was {shown}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.240.207.DSK`
#[test]
fn cvs_blk_240_207() {
    drive(|window| async move {
        let dir = tempfile::tempdir().map_err(|err| err.to_string())?;
        let path = dir.path().join("field-notes.txt");
        fs::write(&path, b"original linked bytes").map_err(|err| err.to_string())?;
        let bytes = fs::read(&path).map_err(|err| err.to_string())?;
        let mut linked = LinkedFile::link_in_place("file-notes", path.clone(), bytes);
        if linked.copied {
            return Err("in-place link must not copy".into());
        }
        linked
            .open_external_and_write_back(b"edited in other app".to_vec())
            .map_err(|err| err.to_string())?;
        fs::write(&path, &linked.bytes).map_err(|err| err.to_string())?;
        let round_trip = fs::read(&path).map_err(|err| err.to_string())?;
        if round_trip != b"edited in other app" {
            return Err("external edit did not write bytes back".into());
        }
        let value = linked.summary();
        bridge(&window).set_cvs_blk_240_207(value.clone().into());
        click_label(&window, "CVS.BLK.240.207.DSK@link-file").await?;
        let shown = accessible_value(&window, "CVS.BLK.240.207.DSK")?;
        if shown != "mode:external|path:field-notes.txt|copied:no|bytes:19" {
            return Err(format!("linked file label was {shown}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.240.208.DSK`
#[test]
fn cvs_blk_240_208() {
    drive(|window| async move {
        let (_hold, vault, space_id) = temp_vault()?;
        let root = _hold.path().join("Packet");
        fs::create_dir_all(root.join("photos")).map_err(|err| err.to_string())?;
        fs::create_dir_all(root.join("docs")).map_err(|err| err.to_string())?;
        fs::write(root.join("readme.txt"), b"top")
            .map_err(|err| err.to_string())?;
        fs::write(root.join("photos").join("cover.png"), b"png")
            .map_err(|err| err.to_string())?;
        fs::write(root.join("docs").join("spec.pdf"), b"%PDF")
            .map_err(|err| err.to_string())?;

        let dropped = vault
            .drop_folder_as_collection(&space_id, &root)
            .map_err(|err| err.to_string())?;
        if dropped.shape
            != vec![
                "docs/spec.pdf".to_string(),
                "photos/cover.png".to_string(),
                "readme.txt".to_string(),
            ]
        {
            return Err(format!("folder shape was {:?}", dropped.shape));
        }
        let files = vault
            .query_objects(
                &space_id,
                None,
                &[],
                Some(&QueryCapability::owner()),
            )
            .map_err(|err| err.to_string())?;
        let filed: Vec<_> = files
            .iter()
            .filter(|doc| {
                doc.public_properties
                    .get(FOLDER_PATH_KEY)
                    .and_then(PropertyValue::as_text)
                    .is_some()
            })
            .collect();
        if filed.len() != 3 {
            return Err(format!("expected 3 filed objects, got {}", filed.len()));
        }
        let value = dropped.summary();
        bridge(&window).set_cvs_blk_240_208(value.clone().into());
        click_label(&window, "CVS.BLK.240.208.DSK@drop-folder").await?;
        let shown = accessible_value(&window, "CVS.BLK.240.208.DSK")?;
        if shown
            != "collection:Packet|files:3|shape:docs/spec.pdf,photos/cover.png,readme.txt"
        {
            return Err(format!("folder drop label was {shown}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.240.209.DSK`
#[test]
fn cvs_blk_240_209() {
    drive(|window| async move {
        let (_hold, vault, space_id) = temp_vault()?;
        let host = vault
            .create_object(&space_id, ObjectType::Note, "Brief", None)
            .map_err(|err| err.to_string())?;
        let existing = vault
            .create_object(&space_id, ObjectType::File, "brief.pdf", None)
            .map_err(|err| err.to_string())?;
        let before = vault
            .query_objects(
                &space_id,
                Some(&ObjectType::File),
                &[],
                Some(&QueryCapability::owner()),
            )
            .map_err(|err| err.to_string())?
            .len();
        let inserted = vault
            .insert_existing_file(&host.id, &existing.id, &QueryCapability::owner())
            .map_err(|err| err.to_string())?;
        if inserted.duplicated {
            return Err("insert must not upload a second copy".into());
        }
        let after = vault
            .query_objects(
                &space_id,
                Some(&ObjectType::File),
                &[],
                Some(&QueryCapability::owner()),
            )
            .map_err(|err| err.to_string())?
            .len();
        if before != after {
            return Err("file object count changed after insert".into());
        }
        let host = vault
            .get_object(&host.id)
            .map_err(|err| err.to_string())?
            .ok_or_else(|| "host missing".to_string())?;
        match host.public_properties.get(LINKED_FILE_KEY) {
            Some(PropertyValue::Relation(id)) if id == &existing.id => {}
            other => return Err(format!("linked file was {other:?}")),
        }
        let value = inserted.summary();
        bridge(&window).set_cvs_blk_240_209(value.clone().into());
        click_label(&window, "CVS.BLK.240.209.DSK@insert-existing").await?;
        let shown = accessible_value(&window, "CVS.BLK.240.209.DSK")?;
        let expected = format!(
            "host:{}|file:{}|duplicated:no",
            inserted.host_object_id, inserted.file_object_id
        );
        if shown != expected {
            return Err(format!("insert existing label was {shown}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.240.210.DSK`
#[test]
fn cvs_blk_240_210() {
    drive(|window| async move {
        let mut draft = BookmarkDraft::fixture_draft().map_err(|err| err.to_string())?;
        draft.skip_article_text();
        // Clipped page creates a file object for an image only when asked.
        draft.ask_clip_image("img-clip-1");
        let saved = draft.save();
        if saved.article_text.is_some() {
            return Err("skipped article text was kept".into());
        }
        if saved.image_file_id.as_deref() != Some("img-clip-1") {
            return Err("clip image file was not created when asked".into());
        }
        let value = draft.summary();
        bridge(&window).set_cvs_blk_240_210(value.clone().into());
        click_label(&window, "CVS.BLK.240.210.DSK@save-bookmark").await?;
        let shown = accessible_value(&window, "CVS.BLK.240.210.DSK")?;
        if shown != "preview:Central Field Notes|article:skip|image:img-clip-1|saved:yes" {
            return Err(format!("bookmark draft label was {shown}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.280.201.DSK`
#[test]
fn cvs_blk_280_201() {
    drive(|window| async move {
        let mut canvas = FreeformCanvas::new("canvas-board", "Board");
        canvas.place_node("n1", "Inbox", 40.0, 20.0);
        canvas.place_node("n2", "Review", 220.0, 80.0);
        canvas
            .link("n1", "n2")
            .map_err(|err| err.to_string())?;
        let value = canvas.summary();
        bridge(&window).set_cvs_blk_280_201(value.clone().into());
        click_label(&window, "CVS.BLK.280.201.DSK@place-canvas").await?;
        let shown = accessible_value(&window, "CVS.BLK.280.201.DSK")?;
        if shown != "nodes:2|edges:1|Inbox@40,20,Review@220,80|n1->n2" {
            return Err(format!("canvas label was {shown}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.280.202.DSK`
#[test]
fn cvs_blk_280_202() {
    drive(|window| async move {
        let mut ink = PageInk::new("page-notes");
        ink.add_stroke(
            "stroke-a",
            vec![
                InkPoint { x: 1.0, y: 2.0 },
                InkPoint { x: 4.0, y: 6.0 },
                InkPoint { x: 8.0, y: 3.0 },
            ],
        )
        .map_err(|err| err.to_string())?;
        ink.add_stroke(
            "stroke-b",
            vec![InkPoint { x: 10.0, y: 10.0 }, InkPoint { x: 12.0, y: 14.0 }],
        )
        .map_err(|err| err.to_string())?;
        let value = ink.summary();
        bridge(&window).set_cvs_blk_280_202(value.clone().into());
        click_label(&window, "CVS.BLK.280.202.DSK@stroke-ink").await?;
        let shown = accessible_value(&window, "CVS.BLK.280.202.DSK")?;
        if shown != "strokes:2|points:5|stroke-a,stroke-b" {
            return Err(format!("ink label was {shown}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.QRY.300.101.DSK`
#[test]
fn cvs_qry_300_101() {
    drive(|window| async move {
        let (_hold, vault, space_id) = temp_vault()?;
        let root = vault
            .create_object(&space_id, ObjectType::Page, "Central", None)
            .map_err(|err| err.to_string())?;
        let left = vault
            .create_object(&space_id, ObjectType::Note, "Alpha", None)
            .map_err(|err| err.to_string())?;
        let right = vault
            .create_object(&space_id, ObjectType::Note, "Beta", None)
            .map_err(|err| err.to_string())?;
        vault
            .set_mind_parent(&left.id, &root.id)
            .map_err(|err| err.to_string())?;
        vault
            .set_mind_parent(&right.id, &root.id)
            .map_err(|err| err.to_string())?;
        let layout = vault
            .mind_map_layout(&space_id, &root.id, &QueryCapability::owner())
            .map_err(|err| err.to_string())?;
        if layout.nodes.len() != 3 {
            return Err(format!("mind map node count was {}", layout.nodes.len()));
        }
        if layout.nodes[0].title != "Central" || layout.nodes[0].depth != 0 {
            return Err(format!("root node was {:?}", layout.nodes[0]));
        }
        let value = layout.summary();
        bridge(&window).set_cvs_qry_300_101(value.clone().into());
        click_label(&window, "CVS.QRY.300.101.DSK@layout-mind").await?;
        let shown = accessible_value(&window, "CVS.QRY.300.101.DSK")?;
        if !shown.contains("Central:d0@0,0")
            || !shown.contains("Alpha:d1@")
            || !shown.contains("Beta:d1@")
        {
            return Err(format!("mind map label was {shown}"));
        }
        Ok(())
    });
}

/// Dewey: `SHL.TOP.130.202.DSK`
#[test]
fn shl_top_130_202() {
    drive(|window| async move {
        let (_hold, vault, space_id) = temp_vault()?;
        let current = vault
            .create_object(&space_id, ObjectType::Note, "Focus", None)
            .map_err(|err| err.to_string())?;
        let mut menu = QuickCaptureMenu::new("note");
        menu.pin_type("task");
        menu.pin_type("bookmark");
        menu.set_default("task");
        menu.set_target(CaptureTarget::NewObject);
        let created = vault
            .capture_quick(&space_id, &mut menu, Some(&current.id), "From menu", "body")
            .map_err(|err| err.to_string())?;
        if created.object_type != ObjectType::Task {
            return Err(format!("capture type was {:?}", created.object_type));
        }
        menu.set_target(CaptureTarget::CurrentObject);
        vault
            .capture_quick(
                &space_id,
                &mut menu,
                Some(&current.id),
                "Updated focus",
                "into current",
            )
            .map_err(|err| err.to_string())?;
        let value = menu.summary();
        bridge(&window).set_shl_top_130_202(value.clone().into());
        click_label(&window, "SHL.TOP.130.202.DSK@quick-capture").await?;
        let shown = accessible_value(&window, "SHL.TOP.130.202.DSK")?;
        if !shown.starts_with("pinned:note,task,bookmark|default:task|target:current|last:") {
            return Err(format!("quick capture label was {shown}"));
        }
        Ok(())
    });
}

/// Dewey: `SHL.TOP.160.201.DSK`
#[test]
fn shl_top_160_201() {
    drive(|window| async move {
        let (_hold, vault, space_id) = temp_vault()?;
        let page = vault
            .capture_from_share_sheet(
                &space_id,
                ShareCaptureKind::Page,
                "https://central.local/notes",
                "Full shared page body",
            )
            .map_err(|err| err.to_string())?;
        let selection = vault
            .capture_from_share_sheet(
                &space_id,
                ShareCaptureKind::Selection,
                "https://central.local/notes",
                "Only this selection",
            )
            .map_err(|err| err.to_string())?;
        let value = format!("{}|{}", page.summary(), selection.summary());
        bridge(&window).set_shl_top_160_201(value.clone().into());
        click_label(&window, "SHL.TOP.160.201.DSK@share-capture").await?;
        let shown = accessible_value(&window, "SHL.TOP.160.201.DSK")?;
        if !shown.contains("kind:page|source:https://central.local/notes")
            || !shown.contains("kind:selection|source:https://central.local/notes")
            || !shown.contains("chars:21")
            || !shown.contains("chars:19")
        {
            return Err(format!("share capture label was {shown}"));
        }
        Ok(())
    });
}

/// Dewey: `SHL.HST.050.201.DSK`
#[test]
fn shl_hst_050_201() {
    drive(|window| async move {
        let (_hold, vault, space_id) = temp_vault()?;
        vault
            .create_object(&space_id, ObjectType::Note, "Alpha", None)
            .map_err(|err| err.to_string())?;
        vault
            .create_object(&space_id, ObjectType::Page, "Beta", None)
            .map_err(|err| err.to_string())?;
        let mount_path: PathBuf = _hold.path().join("DesktopMount");
        let mounted = vault
            .mount_vault_as_folder(&space_id, &mount_path, &QueryCapability::owner())
            .map_err(|err| err.to_string())?;
        let manifest = fs::read_to_string(mount_path.join("manifest.json"))
            .map_err(|err| err.to_string())?;
        if !manifest.contains(VAULT_MOUNT_FORMAT) {
            return Err("mount manifest missing central format".into());
        }
        let objects = fs::read_dir(mount_path.join("objects"))
            .map_err(|err| err.to_string())?
            .count();
        if objects != mounted.object_count {
            return Err(format!(
                "mounted files {objects} != {}",
                mounted.object_count
            ));
        }
        let value = mounted.summary();
        bridge(&window).set_shl_hst_050_201(value.clone().into());
        click_label(&window, "SHL.HST.050.201.DSK@mount-vault").await?;
        let shown = accessible_value(&window, "SHL.HST.050.201.DSK")?;
        if !shown.starts_with(&format!("mounted:yes|objects:{}|", mounted.object_count))
            || !shown.contains("Alpha")
            || !shown.contains("Beta")
            || mounted.object_count < 2
        {
            return Err(format!("vault mount label was {shown}"));
        }
        Ok(())
    });
}

/// Dewey: `SHL.HST.050.202.AND`
#[test]
fn shl_hst_050_202_and() {
    drive(|window| async move {
        let (_hold, vault, space_id) = temp_vault()?;
        let photo = vault
            .android_document_picker_attach(&space_id, "trip.jpg", b"JPEG-BYTES")
            .map_err(|err| err.to_string())?;
        let video = vault
            .android_document_picker_attach(&space_id, "clip.mp4", b"MP4-BYTES-HERE")
            .map_err(|err| err.to_string())?;
        if !photo.exposed || photo.media_kind != "photo" {
            return Err(format!("photo attach was {:?}", photo));
        }
        if video.media_kind != "video" {
            return Err(format!("video attach was {:?}", video));
        }
        let value = format!("{}|{}", photo.summary(), video.summary());
        bridge(&window).set_shl_hst_050_202_and(value.clone().into());
        click_label(&window, "SHL.HST.050.201.DSK@android-pick").await?;
        let shown = accessible_value(&window, "SHL.HST.050.202.AND")?;
        if !shown.contains("exposed:yes|kind:photo|name:trip.jpg")
            || !shown.contains("kind:video|name:clip.mp4")
        {
            return Err(format!("android picker label was {shown}"));
        }
        Ok(())
    });
}
