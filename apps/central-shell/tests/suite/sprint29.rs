//! Sprint 29 UI tests. One Rust test per Dewey id.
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
        crate::i_slint_backend_testing::init_integration_test_with_system_time();
    });
    guard
}

fn run<Fut>(test: impl FnOnce(central_shell::Sprint29Host) -> Fut + 'static)
where
    Fut: Future<Output = Result<(), String>> + 'static,
{
    let case = std::thread::current()
        .name()
        .unwrap_or("sprint29")
        .to_string();
    match std::env::var("SPRINT29_INNER") {
        Ok(inner) if inner == case => {}
        Ok(inner) => panic!("sprint 29 child {inner} ran as {case}"),
        Err(_) => {
            let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
                .args(["--exact", &case, "--test-threads=1"])
                .env("SPRINT29_INNER", &case)
                .output()
                .expect("re-exec sprint 29 test");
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
        let window = central_shell::Sprint29Host::new().expect("sprint 29 window");
        window
            .window()
            .set_size(slint::LogicalSize::new(760.0, 1480.0));
        if let Err(err) = central_shell::wire_sprint29_host(&window) {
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

fn value(window: &central_shell::Sprint29Host, label: &str) -> Result<String, String> {
    let found: Vec<_> = ElementHandle::find_by_accessible_label(window, label).collect();
    if found.len() != 1 {
        return Err(format!("{label} count {}", found.len()));
    }
    Ok(found[0].accessible_value().unwrap_or_default().to_string())
}

async fn click(window: &central_shell::Sprint29Host, label: &str) -> Result<String, String> {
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

fn has_field(value: &str, key: &str, expected: &str) -> bool {
    field(value, key) == expected
}

pub fn shl_hst_010_004() {
    run(|window| async move {
        let initial = value(&window, "SHL.HST.010.004.WEB")?;
        if !has_field(&initial, "shell", "desktop")
            || !has_field(&initial, "same", "1")
            || !has_field(&initial, "web", "0")
        {
            return Err(format!("browser shell was {initial}"));
        }
        let opened = click(&window, "SHL.HST.010.004.WEB").await?;
        if !has_field(&opened, "shell", "browser")
            || !has_field(&opened, "same", "1")
            || !has_field(&opened, "web", "1")
        {
            return Err(format!("browser open was {opened}"));
        }
        let vault_a = field(&initial, "vault");
        let vault_b = field(&opened, "vault");
        if vault_a.is_empty() || vault_a != vault_b {
            return Err(format!("vault identity drifted {vault_a} vs {vault_b}"));
        }
        Ok(())
    });
}

pub fn shl_hst_040_201() {
    run(|window| async move {
        let initial = value(&window, "SHL.HST.040.201.DSK")?;
        if !has_field(&initial, "space", "space-personal-vault")
            || field(&initial, "tabs") != "obj-alpha,obj-beta"
            || !has_field(&initial, "scroll", "120")
            || !has_field(&initial, "device", "1")
        {
            return Err(format!("session was {initial}"));
        }
        let restored = click(&window, "SHL.HST.040.201.DSK").await?;
        if !has_field(&restored, "space", "space-personal-vault")
            || !field(&restored, "tabs").contains("obj-gamma")
            || !has_field(&restored, "scroll", "480")
            || !has_field(&restored, "home", "obj-gamma")
            || !has_field(&restored, "restored", "1")
        {
            return Err(format!("relaunch restore was {restored}"));
        }
        Ok(())
    });
}

pub fn shl_hst_040_202() {
    run(|window| async move {
        let initial = value(&window, "SHL.HST.040.202.DSK")?;
        if field(&initial, "open") != "obj-alpha,obj-beta" || !has_field(&initial, "relaunch", "1")
        {
            return Err(format!("tabs were {initial}"));
        }
        let opened = click(&window, "SHL.HST.040.202.DSK").await?;
        if !field(&opened, "open").contains("obj-gamma") {
            return Err(format!("open tab was {opened}"));
        }
        let pinned = click(&window, "SHL.HST.040.202.DSK").await?;
        if field(&pinned, "pinned") != "obj-alpha" {
            return Err(format!("pin was {pinned}"));
        }
        let reordered = click(&window, "SHL.HST.040.202.DSK").await?;
        if !field(&reordered, "order").starts_with("obj-alpha,obj-beta") {
            return Err(format!("reorder was {reordered}"));
        }
        let middle = click(&window, "SHL.HST.040.202.DSK").await?;
        if field(&middle, "open").contains("obj-gamma") {
            return Err(format!("middle-click close was {middle}"));
        }
        let detached = click(&window, "SHL.HST.040.202.DSK").await?;
        if field(&detached, "detached") != "win-beta"
            || field(&detached, "open").contains("obj-beta")
        {
            return Err(format!("drag-out was {detached}"));
        }
        Ok(())
    });
}

pub fn shl_hst_040_203() {
    run(|window| async move {
        let initial = value(&window, "SHL.HST.040.203.DSK")?;
        if initial != "split:0|left:obj-alpha|right:obj-beta" {
            return Err(format!("split was {initial}"));
        }
        let open = click(&window, "SHL.HST.040.203.DSK").await?;
        if open != "split:1|left:obj-alpha|right:obj-beta" {
            return Err(format!("side-by-side was {open}"));
        }
        Ok(())
    });
}

pub fn shl_hst_060_001() {
    run(|window| async move {
        let initial = value(&window, "SHL.HST.060.001.MOB")?;
        if !has_field(&initial, "layout", "phone") || !has_field(&initial, "bottom-bar", "sprint2")
        {
            return Err(format!("tablet layout was {initial}"));
        }
        let tablet = click(&window, "SHL.HST.060.001.MOB").await?;
        if !has_field(&tablet, "layout", "tablet")
            || !has_field(&tablet, "landscape", "1")
            || field(&tablet, "widgets").parse::<i64>().unwrap_or(0) < 1
            || !has_field(&tablet, "bottom-bar", "sprint2")
        {
            return Err(format!("tablet landscape was {tablet}"));
        }
        Ok(())
    });
}

pub fn shl_chn_210_202() {
    run(|window| async move {
        let initial = value(&window, "SHL.CHN.210.202.DSK")?;
        if !has_field(&initial, "slot", "0") || !field(&initial, "pinned").contains("space-") {
            return Err(format!("pins were {initial}"));
        }
        let pinned = click(&window, "SHL.CHN.210.202.DSK").await?;
        if !has_field(&pinned, "slot", "1") || field(&pinned, "shortcut").is_empty() {
            return Err(format!("pin-to-top was {pinned}"));
        }
        let shortcut = click(&window, "SHL.CHN.210.202.DSK").await?;
        if !has_field(&shortcut, "slot", "2") {
            return Err(format!("shortcut cycle was {shortcut}"));
        }
        Ok(())
    });
}

pub fn shl_chn_240_101() {
    run(|window| async move {
        let initial = value(&window, "SHL.CHN.240.101.DSK")?;
        if initial != "inbox:2|unread:2|badge:2|background:0|alert:0" {
            return Err(format!("notifications were {initial}"));
        }
        let background = click(&window, "SHL.CHN.240.101.DSK").await?;
        if background != "inbox:2|unread:2|badge:2|background:1|alert:1" {
            return Err(format!("background alert was {background}"));
        }
        let read = click(&window, "SHL.CHN.240.101.DSK").await?;
        if read != "inbox:2|unread:1|badge:1|background:1|alert:1" {
            return Err(format!("inbox read was {read}"));
        }
        Ok(())
    });
}

pub fn shl_chn_250_101() {
    run(|window| async move {
        let book = value(&window, "SHL.CHN.250.101.DSK")?;
        if book != "contacts:2|names:Ada,Ben|cross-space:true|reachable:2" {
            return Err(format!("contact book was {book}"));
        }
        Ok(())
    });
}

pub fn shl_chn_410_203() {
    run(|window| async move {
        let initial = value(&window, "SHL.CHN.410.203.DSK")?;
        if !has_field(&initial, "kind", "sandbox")
            || !has_field(&initial, "user-created-sandbox", "0")
            || !has_field(&initial, "user-created", "1")
            || !has_field(&initial, "separate", "1")
            || !has_field(&initial, "first-launch", "1")
        {
            return Err(format!("sandbox was {initial}"));
        }
        let after = click(&window, "SHL.CHN.410.203.DSK").await?;
        if !has_field(&after, "separate", "1") || !has_field(&after, "kind", "sandbox") {
            return Err(format!("sandbox stayed separate? {after}"));
        }
        if field(&after, "sandbox") == field(&after, "user-space") {
            return Err(format!("sandbox merged with user space: {after}"));
        }
        Ok(())
    });
}

pub fn sprint29_legacy_empty_sections_demo() {
    run(|window| async move {
        let initial = value(&window, "sprint29-empty-sections")?;
        if !has_field(&initial, "show-empty", "0")
            || !field(&initial, "empty-types").contains("emptykind")
        {
            return Err(format!("empty sections were {initial}"));
        }
        let shown = click(&window, "sprint29-empty-sections").await?;
        if !has_field(&shown, "show-empty", "1") || !has_field(&shown, "bin", "0") {
            return Err(format!("show empty was {shown}"));
        }
        Ok(())
    });
}

pub fn shl_spc_230_104() {
    run(|window| async move {
        let ada = value(&window, "SHL.SPC.230.104.DSK")?;
        if ada != "viewer:Ada|mine:Ada Favorite|other-hidden:1|shared-pins:Shared Pin|apart:1" {
            return Err(format!("ada favorites were {ada}"));
        }
        let ben = click(&window, "SHL.SPC.230.104.DSK").await?;
        if ben != "viewer:Ben|mine:Ben Favorite|other-hidden:1|shared-pins:Shared Pin|apart:1" {
            return Err(format!("ben favorites were {ben}"));
        }
        Ok(())
    });
}

pub fn shl_spc_240_205() {
    run(|window| async move {
        let initial = value(&window, "SHL.SPC.240.205.DSK")?;
        if !has_field(&initial, "suggestions", "2")
            || !has_field(&initial, "beside-bin", "1")
            || field(&initial, "active").is_empty()
        {
            return Err(format!("cleanup was {initial}"));
        }
        let dismissed = click(&window, "SHL.SPC.240.205.DSK").await?;
        if !has_field(&dismissed, "left-in-place", "1") || field(&dismissed, "dismissed").is_empty()
        {
            return Err(format!("dismiss was {dismissed}"));
        }
        Ok(())
    });
}

pub fn sprint29_legacy_widget_from_object_demo() {
    run(|window| async move {
        let initial = value(&window, "sprint29-widget-from-object")?;
        if !field(&initial, "from-object").is_empty() {
            return Err(format!("widget seed was {initial}"));
        }
        let from_object = click(&window, "sprint29-widget-from-object").await?;
        if field(&from_object, "from-object") != "widget-from-alpha" {
            return Err(format!("from object was {from_object}"));
        }
        let from_drop = click(&window, "sprint29-widget-from-object").await?;
        if field(&from_drop, "from-drop") != "widget-drop-beta" {
            return Err(format!("from drop was {from_drop}"));
        }
        Ok(())
    });
}

pub fn sprint29_legacy_widget_layout_demo() {
    run(|window| async move {
        let initial = value(&window, "sprint29-widget-layout")?;
        if !has_field(&initial, "layout", "calendar")
            || !field(&initial, "choices").contains("board")
            || !field(&initial, "choices").contains("gallery")
        {
            return Err(format!("widget layout was {initial}"));
        }
        let board = click(&window, "sprint29-widget-layout").await?;
        if !has_field(&board, "stored", "calendar") || !has_field(&board, "layout", "board") {
            return Err(format!("calendar stored was {board}"));
        }
        let gallery = click(&window, "sprint29-widget-layout").await?;
        if !has_field(&gallery, "stored", "board") || !has_field(&gallery, "layout", "gallery") {
            return Err(format!("board stored was {gallery}"));
        }
        Ok(())
    });
}

pub fn shl_spc_250_206() {
    run(|window| async move {
        let initial = value(&window, "SHL.SPC.250.206.DSK")?;
        if initial != "tree:widget-tree|hide-icons:0|kind:tree" {
            return Err(format!("tree icons were {initial}"));
        }
        let hidden = click(&window, "SHL.SPC.250.206.DSK").await?;
        if hidden != "tree:widget-tree|hide-icons:1|kind:tree" {
            return Err(format!("hide icons was {hidden}"));
        }
        Ok(())
    });
}

pub fn shl_spc_260_101() {
    run(|window| async move {
        let browser = value(&window, "SHL.SPC.260.101.DSK")?;
        if !has_field(&browser, "count", "5")
            || !has_field(&browser, "unlinked", "obj-orphan")
            || !has_field(&browser, "canvas", "1")
            || !field(&browser, "all").contains("obj-linked")
        {
            return Err(format!("all-objects was {browser}"));
        }
        Ok(())
    });
}

pub fn shl_spc_260_202() {
    run(|window| async move {
        let initial = value(&window, "SHL.SPC.260.202.DSK")?;
        if !has_field(&initial, "scope", "device-opened")
            || !has_field(&initial, "device-local", "1")
            || !field(&initial, "device").contains("obj-alpha")
        {
            return Err(format!("recently opened was {initial}"));
        }
        let space = click(&window, "SHL.SPC.260.202.DSK").await?;
        if !has_field(&space, "scope", "space-edited")
            || !field(&space, "shown").contains("edit-space")
            || !field(&space, "device").contains("obj-beta")
        {
            return Err(format!("space edited was {space}"));
        }
        let member = click(&window, "SHL.SPC.260.202.DSK").await?;
        if !has_field(&member, "scope", "member-edited") || field(&member, "shown") != "edit-ada" {
            return Err(format!("member edited was {member}"));
        }
        Ok(())
    });
}

pub fn shl_spc_270_101() {
    run(|window| async move {
        let initial = value(&window, "SHL.SPC.270.101.DSK")?;
        if !has_field(&initial, "three-pane", "0") || !has_field(&initial, "tree", "hidden") {
            return Err(format!("three-pane was {initial}"));
        }
        let open = click(&window, "SHL.SPC.270.101.DSK").await?;
        if !has_field(&open, "three-pane", "1") || !has_field(&open, "tree", "visible") {
            return Err(format!("three-pane open was {open}"));
        }
        Ok(())
    });
}

pub fn cvs_blk_260_207() {
    run(|window| async move {
        let initial = value(&window, "CVS.BLK.260.207.DSK")?;
        if !has_field(&initial, "pinned", "0")
            || field(&initial, "attachments") != "file-chat-a,file-chat-b"
        {
            return Err(format!("chat actions were {initial}"));
        }
        let pinned = click(&window, "CVS.BLK.260.207.DSK").await?;
        if !has_field(&pinned, "pinned", "1") {
            return Err(format!("pin message was {pinned}"));
        }
        let forwarded = click(&window, "CVS.BLK.260.207.DSK").await?;
        if !has_field(&forwarded, "forwarded", "conv-space") {
            return Err(format!("forward was {forwarded}"));
        }
        let code = click(&window, "CVS.BLK.260.207.DSK").await?;
        if !has_field(&code, "code", "1") {
            return Err(format!("composer code was {code}"));
        }
        let one = click(&window, "CVS.BLK.260.207.DSK").await?;
        if field(&one, "downloaded") != "file-chat-a" {
            return Err(format!("download one was {one}"));
        }
        let all = click(&window, "CVS.BLK.260.207.DSK").await?;
        if field(&all, "downloaded") != "file-chat-a,file-chat-b" {
            return Err(format!("download all was {all}"));
        }
        Ok(())
    });
}

pub fn cvs_blk_290_201() {
    run(|window| async move {
        let initial = value(&window, "CVS.BLK.290.201.DSK")?;
        if !has_field(&initial, "object", "obj-alpha")
            || !has_field(&initial, "discussion", "disc-alpha")
            || !has_field(&initial, "space-conv", "conv-space")
            || !has_field(&initial, "apart", "1")
        {
            return Err(format!("object discussion was {initial}"));
        }
        let reply = click(&window, "CVS.BLK.290.201.DSK").await?;
        if !has_field(&reply, "replies", "1") || !has_field(&reply, "apart", "1") {
            return Err(format!("reply was {reply}"));
        }
        let reaction = click(&window, "CVS.BLK.290.201.DSK").await?;
        if !has_field(&reaction, "reactions", "1") {
            return Err(format!("reaction was {reaction}"));
        }
        let attach = click(&window, "CVS.BLK.290.201.DSK").await?;
        if !has_field(&attach, "attachments", "1") || !has_field(&attach, "apart", "1") {
            return Err(format!("discussion attachment was {attach}"));
        }
        Ok(())
    });
}
