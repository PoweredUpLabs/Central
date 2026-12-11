//! Dewey: `CVS.BLK.110.302.DSK` — cover focal point and full-width survive reopen.

#[path = "support/templates57.rs"]
mod templates57;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use db_core::{ObjectType, VaultManager};
use slint::{ComponentHandle, SharedString};
use templates57::{
    accessible_value, click_label, drive_templates_ui, set_shared, templates, wait_ms, SPACE,
};

pub fn cvs_blk_110_302_cover_and_width_persist() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let path = dir.path().to_path_buf();
    let vault_mgr = VaultManager::init_or_load(&path).expect("vault");
    let note = vault_mgr
        .create_object(SPACE, ObjectType::Note, "Wide", None)
        .expect("note");

    let vault = Arc::new(Mutex::new(vault_mgr));
    let note_id = note.id.clone();
    drive_templates_ui(vault.clone(), move |window| async move {
        set_shared(&window, "note");
        let bridge = templates(&window);
        bridge.set_chrome_object_id(SharedString::from(note_id.as_str()));
        let chrome = window.global::<central_shell::Sprint15Chrome>();
        chrome.set_cover_draft(SharedString::from("hero.png"));
        chrome.set_focal_draft(SharedString::from("0.25,0.80"));
        chrome.set_icon_draft(SharedString::from("star"));
        chrome.set_full_width_draft(false);
        chrome.invoke_apply_header_chrome();
        wait_ms(Duration::from_millis(30)).await;

        click_label(&window, "CVS.BLK.110.302.DSK@!apply#button").await?;
        wait_ms(Duration::from_millis(40)).await;
        let value = accessible_value(&window, "CVS.BLK.110.302.DSK@!apply#button")?;
        if !value.contains("cover:hero.png@0.25,0.80")
            || !value.contains("icon:star")
            || !value.contains("width:full")
        {
            return Err(format!("chrome digest was {value}"));
        }
        let _ = window.hide();
        Ok(())
    });

    // Release exclusive vault lock, then reopen from disk to prove chrome survived.
    assert_eq!(
        Arc::strong_count(&vault),
        1,
        "vault Arc still held after UI teardown (count={})",
        Arc::strong_count(&vault)
    );
    let fields_before = vault
        .lock()
        .expect("vault")
        .object_chrome_fields(&note.id)
        .expect("chrome fields before reopen");
    assert_eq!(fields_before.cover_source, "hero.png");
    assert!(fields_before.full_width);
    drop(vault);
    let reopened = VaultManager::init_or_load(&path).expect("reopen");
    let fields = reopened
        .object_chrome_fields(&note.id)
        .expect("chrome fields");
    assert_eq!(fields.cover_source, "hero.png");
    assert!((fields.focal_x - 0.25).abs() < f64::EPSILON);
    assert!((fields.focal_y - 0.80).abs() < f64::EPSILON);
    assert!(fields.full_width);
    assert_eq!(fields.icon, "star");
    drop(dir);
}
