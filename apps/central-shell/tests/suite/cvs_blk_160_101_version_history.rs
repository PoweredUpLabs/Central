//! Dewey: `CVS.BLK.160.101.DSK` (Version history panel) and `CVS.BLK.160.201.DSK`
//! (Restore this version), in Anytype's layout (Figma page 6, frame 55:9739): the
//! object menu opens a 300px panel in the properties panel's place, with the saved
//! versions newest first under day headings, and Restore brings back an older one
//! as a new change while every later version stays.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use central_shell::bind_snapshot_to_slint;
use common::{label, SPACE};
use db_core::{ObjectType, VaultManager};
use slint::platform::PointerEventButton;
use slint::ComponentHandle;
use ui_bridge::{UiIntent, UiViewportSnapshot};

fn open(vault: &mut VaultManager, object_id: &str) -> UiViewportSnapshot {
    common::apply(
        vault,
        &UiIntent::OpenObject {
            object_id: object_id.to_string(),
        },
    )
}

fn one(window: &central_shell::CentralShell, key: &str) -> i_slint_backend_testing::ElementHandle {
    let found = label(window, key);
    assert_eq!(found.len(), 1, "{key}: expected 1, found {}", found.len());
    found.into_iter().next().unwrap()
}

/// The bridge lists the open object's versions newest first, the newest marked
/// current, with one "Today" heading for today's versions.
fn revisions_on_the_bridge(vault: &mut VaultManager, object_id: &str) -> UiViewportSnapshot {
    let snapshot = open(vault, object_id);
    let rows = &snapshot.active_object_revisions;
    assert_eq!(rows.len(), 3, "{rows:?}");
    assert!(rows[0].current && !rows[1].current && !rows[2].current);
    assert!(
        rows[0].summary.contains("\"Draft\" to \"Final\""),
        "{rows:?}"
    );
    assert!(rows[2].summary.starts_with("Created"), "{rows:?}");
    assert_eq!(rows[0].day_label, "Today");
    assert!(rows[1].day_label.is_empty() && rows[2].day_label.is_empty());
    assert!(rows[0].time_label.ends_with("AM") || rows[0].time_label.ends_with("PM"));
    snapshot
}

pub fn cvs_blk_160_101_version_history_panel() {
    let dir = tempfile::tempdir().expect("vault dir");
    let mut vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let note = vault
        .create_object(SPACE, ObjectType::Note, "Plan", None)
        .expect("note");
    vault
        .update_object_title(&note.id, "Draft")
        .expect("rename");
    vault
        .update_object_title(&note.id, "Final")
        .expect("rename");
    let snapshot = revisions_on_the_bridge(&mut vault, &note.id);
    let oldest = snapshot.active_object_revisions[2].id.clone();
    let vault = Rc::new(RefCell::new(vault));
    let object_id = note.id.clone();

    common::run_shell(move |window| async move {
        bind_snapshot_to_slint(&window, &snapshot);
        let bridge = window.global::<central_shell::CentralUiBridge>();
        let restored: Rc<RefCell<Vec<(String, String)>>> = Rc::default();
        let log = restored.clone();
        bridge.on_restore_object_revision(move |obj, rev| {
            log.borrow_mut().push((obj.to_string(), rev.to_string()));
        });

        // Closed: the properties panel shows, with no History tab left on it.
        assert!(label(&window, "CVS.BLK.160.101.DSK#groupbox").is_empty());
        one(&window, "CVS.BLK.130.101.DSK#groupbox");
        assert!(label(&window, "CVS.BLK.160.101.DSK@History").is_empty());

        // The object menu's Version history opens the panel in the properties panel's place.
        one(&window, "CVS.BLK.410.001.DSK@closed")
            .single_click(PointerEventButton::Left)
            .await;
        one(&window, "CVS.BLK.160.101.DSK@menu")
            .single_click(PointerEventButton::Left)
            .await;
        let panel = one(&window, "CVS.BLK.160.101.DSK#groupbox");
        assert_eq!(panel.accessible_value().as_deref(), Some("panel:3"));
        assert!(
            (panel.size().width - 300.0).abs() < 0.5,
            "{:?}",
            panel.size()
        );
        assert!(label(&window, "CVS.BLK.130.101.DSK#groupbox").is_empty());
        let title = one(&window, "CVS.BLK.110.201.DSK");
        assert!(panel.absolute_position().x >= title.absolute_position().x + title.size().width);

        // One "Today" heading, then three rows; the newest is picked and can't be restored.
        assert_eq!(label(&window, "CVS.BLK.160.101.DSK@day:*").len(), 1);
        one(&window, "CVS.BLK.160.101.DSK@day:Today");
        let rows = label(&window, "CVS.BLK.160.101.DSK@row:*");
        assert_eq!(rows.len(), 3);
        for row in &rows {
            assert!((row.size().height - 40.0).abs() < 0.5);
        }
        assert!(rows[0].accessible_value().unwrap().ends_with(":selected"));
        let restore = one(&window, "CVS.BLK.160.201.DSK");
        assert_eq!(restore.accessible_value().as_deref(), Some("current"));
        restore.single_click(PointerEventButton::Left).await;
        assert!(restored.borrow().is_empty());

        // Pick the oldest version, then restore it.
        one(&window, &format!("CVS.BLK.160.101.DSK@row:{oldest}"))
            .single_click(PointerEventButton::Left)
            .await;
        one(
            &window,
            &format!("CVS.BLK.160.101.DSK@row:{oldest}:selected"),
        );
        let restore = one(&window, "CVS.BLK.160.201.DSK@restore");
        restore.single_click(PointerEventButton::Left).await;
        assert_eq!(
            restored.borrow().as_slice(),
            [(object_id.clone(), oldest.clone())]
        );

        // The vault brings it back as a new change and the panel shows it on top.
        let snapshot = {
            let mut vault = vault.borrow_mut();
            let mut snapshot = open(&mut vault, &object_id);
            snapshot.apply_intent_with_vault(
                &mut vault,
                &UiIntent::RestoreObjectRevision {
                    object_id: object_id.clone(),
                    revision_id: oldest.clone(),
                },
            );
            open(&mut vault, &object_id)
        };
        bind_snapshot_to_slint(&window, &snapshot);
        assert_eq!(
            snapshot
                .active_object_card
                .as_ref()
                .map(|c| c.title.as_str()),
            Some("Plan")
        );
        let panel = one(&window, "CVS.BLK.160.101.DSK#groupbox");
        assert_eq!(panel.accessible_value().as_deref(), Some("panel:4"));
        assert!(snapshot.active_object_revisions[0]
            .summary
            .starts_with("Restored version: Created"));
        assert!(snapshot
            .active_object_revisions
            .iter()
            .any(|r| r.summary.contains("\"Draft\" to \"Final\"")));
        let rows = label(&window, "CVS.BLK.160.101.DSK@row:*");
        assert!(rows[0].accessible_value().unwrap().ends_with(":selected"));
        assert_eq!(
            one(&window, "CVS.BLK.160.201.DSK")
                .accessible_value()
                .as_deref(),
            Some("current")
        );

        // Close brings the properties panel back.
        one(&window, "CVS.BLK.160.101.DSK@close")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(!bridge.get_version_history_open());
        assert!(label(&window, "CVS.BLK.160.101.DSK#groupbox").is_empty());
        one(&window, "CVS.BLK.130.101.DSK#groupbox");
    });
}

/// Restoring a version that belongs to another object changes nothing.
pub fn cvs_blk_160_201_restore_keeps_later_versions() {
    let dir = tempfile::tempdir().expect("vault dir");
    let mut vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let note = vault
        .create_object(SPACE, ObjectType::Note, "Plan", None)
        .expect("note");
    let other = vault
        .create_object(SPACE, ObjectType::Note, "Other", None)
        .expect("other");
    vault
        .update_object_title(&note.id, "Final")
        .expect("rename");
    let before = open(&mut vault, &note.id).active_object_revisions;
    let foreign = open(&mut vault, &other.id).active_object_revisions[0]
        .id
        .clone();
    let mut snapshot = open(&mut vault, &note.id);
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::RestoreObjectRevision {
            object_id: note.id.clone(),
            revision_id: foreign,
        },
    );
    let after = open(&mut vault, &note.id);
    assert_eq!(after.active_object_revisions, before);
    assert_eq!(after.active_object_card.unwrap().title, "Final");

    // A real restore keeps both earlier versions and adds one.
    let mut snapshot = open(&mut vault, &note.id);
    snapshot.apply_intent_with_vault(
        &mut vault,
        &UiIntent::RestoreObjectRevision {
            object_id: note.id.clone(),
            revision_id: before[1].id.clone(),
        },
    );
    let after = open(&mut vault, &note.id).active_object_revisions;
    assert_eq!(after.len(), before.len() + 1);
    assert!(before
        .iter()
        .all(|old| after.iter().any(|r| r.id == old.id)));
}
