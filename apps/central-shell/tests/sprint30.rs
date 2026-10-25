//! Sprint 30 UI tests. One Rust test per Dewey id.
//! Each test runs in its own process because the Slint testing backend
//! provides one event loop per process.

use std::cell::RefCell;
use std::future::Future;
use std::rc::Rc;
use std::sync::{Mutex, Once};

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

fn lock_slint() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    static INIT: Once = Once::new();
    let guard = LOCK.lock().unwrap_or_else(|poison| poison.into_inner());
    INIT.call_once(|| {
        i_slint_backend_testing::init_integration_test_with_system_time();
    });
    guard
}

fn run<Fut>(test: impl FnOnce(central_shell::Sprint30Host) -> Fut + 'static)
where
    Fut: Future<Output = Result<(), String>> + 'static,
{
    let case = std::thread::current()
        .name()
        .unwrap_or("sprint30")
        .to_string();
    match std::env::var("SPRINT30_INNER") {
        Ok(inner) if inner == case => {}
        Ok(inner) => panic!("sprint 30 child {inner} ran as {case}"),
        Err(_) => {
            let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
                .args(["--exact", &case, "--test-threads=1"])
                .env("SPRINT30_INNER", &case)
                .output()
                .expect("re-exec sprint 30 test");
            if !output.status.success() {
                panic!(
                    "{case} failed\n{}{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
            }
            return;
        }
    }

    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let window = central_shell::Sprint30Host::new().expect("sprint 30 window");
        window
            .window()
            .set_size(slint::LogicalSize::new(760.0, 1280.0));
        if let Err(err) = central_shell::wire_sprint30_host(&window) {
            *slot.borrow_mut() = err;
            let _ = slint::quit_event_loop();
            return;
        }
        window.show().expect("show");
        if let Err(err) = test(window).await {
            *slot.borrow_mut() = err;
        }
        let _ = slint::quit_event_loop();
    })
    .expect("spawn");
    slint::run_event_loop().expect("event loop");
    let message = failure.borrow().clone();
    assert!(message.is_empty(), "{message}");
}

fn value(window: &central_shell::Sprint30Host, label: &str) -> Result<String, String> {
    let found: Vec<_> = ElementHandle::find_by_accessible_label(window, label).collect();
    if found.len() != 1 {
        return Err(format!("{label} count {}", found.len()));
    }
    Ok(found[0].accessible_value().unwrap_or_default().to_string())
}

async fn click(window: &central_shell::Sprint30Host, label: &str) -> Result<String, String> {
    let found: Vec<_> = ElementHandle::find_by_accessible_label(window, label).collect();
    if found.len() != 1 {
        return Err(format!("{label} count {}", found.len()));
    }
    found[0].single_click(PointerEventButton::Left).await;
    value(window, label)
}

fn field(value: &str, key: &str) -> String {
    value
        .split('|')
        .find_map(|part| part.strip_prefix(&format!("{key}:")).map(str::to_string))
        .unwrap_or_default()
}

#[test]
fn shl_set_210_203_editor_font_size_justification() {
    run(|window| async move {
        let initial = value(&window, "SHL.SET.210.203.DSK")?;
        if field(&initial, "font") != "Inter" || field(&initial, "size") != "16" {
            return Err(format!("initial editor was {initial}"));
        }
        let mono = click(&window, "SHL.SET.210.203.DSK").await?;
        if field(&mono, "font") != "JetBrains Mono" || field(&mono, "size") != "14" {
            return Err(format!("mono editor was {mono}"));
        }
        let serif = click(&window, "SHL.SET.210.203.DSK").await?;
        if field(&serif, "font") != "Source Serif"
            || field(&serif, "size") != "18"
            || field(&serif, "justify") != "center"
        {
            return Err(format!("serif editor was {serif}"));
        }
        Ok(())
    });
}

#[test]
fn shl_set_210_204_typed_as_typed_switch() {
    run(|window| async move {
        let off = value(&window, "SHL.SET.210.204.DSK")?;
        if off != "typed-as-typed:0|substitution:1" {
            return Err(format!("default typed switch was {off}"));
        }
        let on = click(&window, "SHL.SET.210.204.DSK").await?;
        if on != "typed-as-typed:1|substitution:0" {
            return Err(format!("typed-as-typed on was {on}"));
        }
        Ok(())
    });
}

#[test]
fn shl_set_210_205_sidebar_auto_hide() {
    run(|window| async move {
        let initial = value(&window, "SHL.SET.210.205.DSK")?;
        if !initial.contains("auto-hide:0") {
            return Err(format!("initial sidebar was {initial}"));
        }
        let enabled = click(&window, "SHL.SET.210.205.DSK").await?;
        if !enabled.contains("auto-hide:1") || !enabled.contains("pointer:inside") {
            return Err(format!("auto-hide enabled was {enabled}"));
        }
        let hidden = click(&window, "SHL.SET.210.205.DSK").await?;
        if !hidden.contains("pointer:outside") || !hidden.contains("hidden:1") {
            return Err(format!("auto-hide outside was {hidden}"));
        }
        Ok(())
    });
}

#[test]
fn shl_set_210_206_date_format_and_week_start() {
    run(|window| async move {
        let initial = value(&window, "SHL.SET.210.206.DSK")?;
        if initial != "date:YYYY-MM-DD|week-start:mon" {
            return Err(format!("initial date was {initial}"));
        }
        let us = click(&window, "SHL.SET.210.206.DSK").await?;
        if us != "date:MM/DD/YYYY|week-start:sun" {
            return Err(format!("US date was {us}"));
        }
        let eu = click(&window, "SHL.SET.210.206.DSK").await?;
        if eu != "date:DD.MM.YYYY|week-start:mon" {
            return Err(format!("EU date was {eu}"));
        }
        Ok(())
    });
}

#[test]
fn shl_set_220_204_display_name_and_picture() {
    run(|window| async move {
        let initial = value(&window, "SHL.SET.220.204.DSK")?;
        if !initial.contains("name:Central Owner") || !initial.contains("profile:profile-self") {
            return Err(format!("initial profile was {initial}"));
        }
        let updated = click(&window, "SHL.SET.220.204.DSK").await?;
        if field(&updated, "name") != "Ada Lovelace" || field(&updated, "picture") != "ada.png" {
            return Err(format!("updated profile was {updated}"));
        }
        if field(&updated, "profile") != "profile-self" {
            return Err(format!("profile object missing in {updated}"));
        }
        Ok(())
    });
}

#[test]
fn shl_set_240_102_storage_per_space_with_warning() {
    run(|window| async move {
        let initial = value(&window, "SHL.SET.240.102.DSK")?;
        if field(&initial, "space") != "Alpha" || field(&initial, "warn") != "0" {
            return Err(format!("initial storage was {initial}"));
        }
        let warned = click(&window, "SHL.SET.240.102.DSK").await?;
        if field(&warned, "used") != "80" || field(&warned, "warn") != "1" {
            return Err(format!("warned storage was {warned}"));
        }
        let critical = click(&window, "SHL.SET.240.102.DSK").await?;
        if field(&critical, "used") != "95" || field(&critical, "warn") != "1" {
            return Err(format!("critical storage was {critical}"));
        }
        Ok(())
    });
}

#[test]
fn shl_set_240_202_vault_folder_picker_after_exists() {
    run(|window| async move {
        let initial = value(&window, "SHL.SET.240.202.DSK")?;
        if field(&initial, "relocated") != "0" {
            return Err(format!("initial folder was {initial}"));
        }
        let objects_before = field(&initial, "objects");
        let moved = click(&window, "SHL.SET.240.202.DSK").await?;
        if field(&moved, "relocated") != "1" {
            return Err(format!("relocated folder was {moved}"));
        }
        if !field(&moved, "folder").contains("vault-relocated") {
            return Err(format!("folder path was {moved}"));
        }
        if field(&moved, "objects") != objects_before {
            return Err(format!(
                "object count changed on relocate: before={objects_before} after={}",
                field(&moved, "objects")
            ));
        }
        Ok(())
    });
}

#[test]
fn shl_set_240_203_local_only_confirmation() {
    run(|window| async move {
        let initial = value(&window, "SHL.SET.240.203.DSK")?;
        if initial != "local-only:0|confirm:0|explain:" {
            return Err(format!("initial local-only was {initial}"));
        }
        let pending = click(&window, "SHL.SET.240.203.DSK").await?;
        if !pending.contains("confirm:1") || !pending.contains("explain:local-network") {
            return Err(format!("pending confirm was {pending}"));
        }
        if field(&pending, "local-only") != "0" {
            return Err(format!("should not enable before confirm: {pending}"));
        }
        let enabled = click(&window, "SHL.SET.240.203.DSK").await?;
        if field(&enabled, "local-only") != "1" || !enabled.contains("explain:local-network") {
            return Err(format!("enabled local-only was {enabled}"));
        }
        Ok(())
    });
}

#[test]
fn shl_set_250_202_numeric_pin_in_os_key_store() {
    run(|window| async move {
        let unset = value(&window, "SHL.SET.250.202.DSK")?;
        if field(&unset, "pin-set") != "0" {
            return Err(format!("unset pin was {unset}"));
        }
        let set = click(&window, "SHL.SET.250.202.DSK").await?;
        if field(&set, "pin-set") != "1"
            || field(&set, "store") != "os-key"
            || field(&set, "digits") != "4"
        {
            return Err(format!("set pin was {set}"));
        }
        let locked = click(&window, "SHL.SET.250.202.DSK").await?;
        if field(&locked, "required-after-reboot") != "1" || field(&locked, "unlocked") != "0" {
            return Err(format!("reboot lock was {locked}"));
        }
        let unlocked = click(&window, "SHL.SET.250.202.DSK").await?;
        if field(&unlocked, "unlocked") != "1" || field(&unlocked, "store") != "os-key" {
            return Err(format!("unlock was {unlocked}"));
        }
        Ok(())
    });
}

#[test]
fn shl_set_270_201_update_notice_download_before_unlock() {
    run(|window| async move {
        let notice = value(&window, "SHL.SET.270.201.DSK")?;
        if field(&notice, "notice") != "1" || field(&notice, "available") != "0.2.0" {
            return Err(format!("notice was {notice}"));
        }
        let downloaded = click(&window, "SHL.SET.270.201.DSK").await?;
        if field(&downloaded, "download-before-unlock") != "1"
            || field(&downloaded, "downloaded") != "1"
        {
            return Err(format!("download before unlock was {downloaded}"));
        }
        Ok(())
    });
}

#[test]
fn shl_set_800_301_custom_shortcuts_conflict_system_fixed() {
    run(|window| async move {
        let empty = value(&window, "SHL.SET.800.301.DSK")?;
        if field(&empty, "system-fixed") != "1" {
            return Err(format!("empty shortcuts was {empty}"));
        }
        let custom = click(&window, "SHL.SET.800.301.DSK").await?;
        if !custom.contains("custom:open-settings=Ctrl+,") || field(&custom, "conflict") != "0" {
            return Err(format!("custom shortcut was {custom}"));
        }
        let conflict = click(&window, "SHL.SET.800.301.DSK").await?;
        if field(&conflict, "conflict") != "1" || field(&conflict, "system-fixed") != "1" {
            return Err(format!("conflict prompt was {conflict}"));
        }
        Ok(())
    });
}

#[test]
fn shl_set_500_801_reduce_motion_text_scale_contrast() {
    run(|window| async move {
        let initial = value(&window, "SHL.SET.500.801.DSK")?;
        if initial != "motion:full|text-scale:100|contrast:standard" {
            return Err(format!("initial a11y was {initial}"));
        }
        let reduced = click(&window, "SHL.SET.500.801.DSK").await?;
        if reduced != "motion:reduce|text-scale:os|contrast:standard" {
            return Err(format!("reduce motion was {reduced}"));
        }
        let contrast = click(&window, "SHL.SET.500.801.DSK").await?;
        if contrast != "motion:reduce|text-scale:os|contrast:high" {
            return Err(format!("high contrast was {contrast}"));
        }
        Ok(())
    });
}

#[test]
fn shl_set_800_801_rtl_interface_language() {
    run(|window| async move {
        let en = value(&window, "SHL.SET.800.801.DSK")?;
        if en != "lang:en|dir:ltr" {
            return Err(format!("english was {en}"));
        }
        let ar = click(&window, "SHL.SET.800.801.DSK").await?;
        if ar != "lang:ar|dir:rtl" {
            return Err(format!("arabic rtl was {ar}"));
        }
        let he = click(&window, "SHL.SET.800.801.DSK").await?;
        if he != "lang:he|dir:rtl" {
            return Err(format!("hebrew rtl was {he}"));
        }
        Ok(())
    });
}

#[test]
fn shl_top_120_105_fuller_search_partial_non_latin_filters() {
    run(|window| async move {
        let partial = click(&window, "SHL.TOP.120.105.DSK").await?;
        if field(&partial, "partial") != "1" || field(&partial, "hits") == "0" {
            return Err(format!("partial search was {partial}"));
        }
        if !partial.contains("zephyr") && !field(&partial, "titles").contains("Partial") {
            return Err(format!("partial titles missing in {partial}"));
        }
        let non_latin = click(&window, "SHL.TOP.120.105.DSK").await?;
        if field(&non_latin, "non-latin") != "1" || field(&non_latin, "collapsed") != "1" {
            return Err(format!("non-latin/collapsed search was {non_latin}"));
        }
        let filtered = click(&window, "SHL.TOP.120.105.DSK").await?;
        if field(&filtered, "type") != "note" || field(&filtered, "property") != "tags=flora" {
            return Err(format!("filtered search was {filtered}"));
        }
        if field(&filtered, "hits") == "0" {
            return Err(format!("expected garden flora hit in {filtered}"));
        }
        let settings = click(&window, "SHL.TOP.120.105.DSK").await?;
        if field(&settings, "settings") != "1" {
            return Err(format!("open settings from search was {settings}"));
        }
        Ok(())
    });
}

#[test]
fn shl_set_230_202_local_key_shell_actions_in_granted_spaces() {
    run(|window| async move {
        let empty = value(&window, "SHL.SET.230.202.DSK")?;
        if !empty.starts_with("object:|view:|chat:|widget:|other:|spaces:") {
            return Err(format!("empty key actions was {empty}"));
        }
        let granted = click(&window, "SHL.SET.230.202.DSK").await?;
        if field(&granted, "object") != "ok"
            || field(&granted, "view") != "ok"
            || field(&granted, "chat") != "ok"
            || field(&granted, "widget") != "ok"
        {
            return Err(format!("granted actions were {granted}"));
        }
        if field(&granted, "other") != "denied" || field(&granted, "spaces") != "Alpha" {
            return Err(format!("ungranted space leak in {granted}"));
        }
        Ok(())
    });
}
