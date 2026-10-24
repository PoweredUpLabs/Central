//! Sprint 25 UI tests. One Rust test per Dewey id.
//! Each test runs in its own process because the Slint testing backend
//! provides one event loop per process.

use std::cell::RefCell;
use std::future::Future;
use std::rc::Rc;
use std::sync::{Mutex, Once};

use db_core::sprint25::SPRINT25_HOST_SECRET;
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

fn run<Fut>(test: impl FnOnce(central_shell::Sprint25Host) -> Fut + 'static)
where
    Fut: Future<Output = Result<(), String>> + 'static,
{
    let case = std::thread::current()
        .name()
        .unwrap_or("sprint25")
        .to_string();
    match std::env::var("SPRINT25_INNER") {
        Ok(inner) if inner == case => {}
        Ok(inner) => panic!("sprint 25 child {inner} ran as {case}"),
        Err(_) => {
            let output = std::process::Command::new(std::env::current_exe().expect("test exe"))
                .args(["--exact", &case, "--test-threads=1"])
                .env("SPRINT25_INNER", &case)
                .output()
                .expect("re-exec sprint 25 test");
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
        let window = central_shell::Sprint25Host::new().expect("sprint 25 window");
        window
            .window()
            .set_size(slint::LogicalSize::new(760.0, 1280.0));
        if let Err(err) = central_shell::wire_sprint25_host(&window) {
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

fn value(window: &central_shell::Sprint25Host, label: &str) -> Result<String, String> {
    let found: Vec<_> = ElementHandle::find_by_accessible_label(window, label).collect();
    if found.len() != 1 {
        return Err(format!("{label} count {}", found.len()));
    }
    Ok(found[0].accessible_value().unwrap_or_default().to_string())
}

async fn click(window: &central_shell::Sprint25Host, label: &str) -> Result<String, String> {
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
fn shl_set_220_202_show_recovery_phrase_and_restore() {
    run(|window| async move {
        let hidden = value(&window, "SHL.SET.220.202.DSK")?;
        if hidden != "shown:0|confirmed:0|restored:0|same-key:0|words:0" {
            return Err(format!("hidden phrase was {hidden}"));
        }
        let shown = click(&window, "SHL.SET.220.202.DSK").await?;
        if !shown.starts_with("shown:1|confirmed:0|restored:0|same-key:0|words:33|phrase:") {
            return Err(format!("shown phrase was {shown}"));
        }
        let phrase = shown.split("|phrase:").nth(1).unwrap_or("");
        if phrase.split_whitespace().count() != 33 {
            return Err(format!(
                "phrase word count {}",
                phrase.split_whitespace().count()
            ));
        }
        let confirmed = click(&window, "SHL.SET.220.202.DSK").await?;
        if !confirmed.starts_with("shown:1|confirmed:1|restored:0|same-key:0|words:33|") {
            return Err(format!("confirmed phrase was {confirmed}"));
        }
        let restored = click(&window, "SHL.SET.220.202.DSK").await?;
        if !restored.contains("restored:1") || !restored.contains("same-key:1") {
            return Err(format!("restored phrase was {restored}"));
        }
        Ok(())
    });
}

#[test]
fn shl_set_220_203_switch_vault_account() {
    run(|window| async move {
        let first = value(&window, "SHL.SET.220.203.DSK")?;
        if field(&first, "account") != "primary"
            || field(&first, "open") != field(&first, "primary")
        {
            return Err(format!("primary account was {first}"));
        }
        if field(&first, "primary") == field(&first, "secondary")
            || field(&first, "primary").len() != 8
        {
            return Err(format!("account keys were {first}"));
        }
        let second = click(&window, "SHL.SET.220.203.DSK").await?;
        if field(&second, "account") != "secondary"
            || field(&second, "open") != field(&first, "secondary")
        {
            return Err(format!("secondary account was {second}"));
        }
        let third = click(&window, "SHL.SET.220.203.DSK").await?;
        if field(&third, "account") != "primary"
            || field(&third, "open") != field(&first, "primary")
        {
            return Err(format!("restored account was {third}"));
        }
        Ok(())
    });
}

#[test]
fn cvs_shr_220_101_member_card_distinct_identity() {
    run(|window| async move {
        let card = value(&window, "CVS.SHR.220.101.DSK")?;
        let expected = "count:2|name:Ada|id:ada.19c4e0b8|desc:Writes the notes|avatar:orb-2|name:Ada|id:ada.7f3a91c2|desc:Keeps the maps|avatar:orb-1";
        if card != expected {
            return Err(format!("member card was {card}"));
        }
        Ok(())
    });
}

#[test]
fn shl_set_240_101_device_list_presence() {
    run(|window| async move {
        let os = std::env::consts::OS;
        let listed = value(&window, "SHL.SET.240.101.DSK")?;
        let expected = format!(
            "name:Desk|system:{os}|version:0.1.0|scheduled:1|presence:live|name:Phone|system:android|version:0.1.0|scheduled:0|presence:offline"
        );
        if listed != expected {
            return Err(format!("device list was {listed}"));
        }
        let live = click(&window, "SHL.SET.240.101.DSK").await?;
        let expected = format!(
            "name:Desk|system:{os}|version:0.1.0|scheduled:1|presence:live|name:Phone|system:android|version:0.1.0|scheduled:0|presence:live"
        );
        if live != expected {
            return Err(format!("live presence was {live}"));
        }
        Ok(())
    });
}

#[test]
fn shl_set_240_201_rename_or_remove_device() {
    run(|window| async move {
        let initial = value(&window, "SHL.SET.240.201.DSK")?;
        let key = field(&initial, "key");
        if field(&initial, "self") != "Desk"
            || field(&initial, "self-remove") != ""
            || field(&initial, "removed") != "0"
            || field(&initial, "readd") != ""
            || key.len() != 8
        {
            return Err(format!("device keys started as {initial}"));
        }
        let renamed = click(&window, "SHL.SET.240.201.DSK").await?;
        if field(&renamed, "self") != "Studio" || field(&renamed, "key") != key {
            return Err(format!("rename was {renamed}"));
        }
        let refused = click(&window, "SHL.SET.240.201.DSK").await?;
        if field(&refused, "self-remove") != "refused" || field(&refused, "removed") != "0" {
            return Err(format!("self remove was {refused}"));
        }
        let removed = click(&window, "SHL.SET.240.201.DSK").await?;
        if field(&removed, "removed") != "1" || field(&removed, "key") != key {
            return Err(format!("remove was {removed}"));
        }
        let stayed = click(&window, "SHL.SET.240.201.DSK").await?;
        if field(&stayed, "readd") != "refused"
            || field(&stayed, "removed") != "1"
            || field(&stayed, "self-remove") != "refused"
            || field(&stayed, "self") != "Studio"
        {
            return Err(format!("removed key did not stay removed: {stayed}"));
        }
        Ok(())
    });
}

#[test]
fn shl_set_250_201_advertise_or_stay_quiet() {
    run(|window| async move {
        let loud = value(&window, "SHL.SET.250.201.DSK")?;
        if loud != "advertise:1|quiet:0|owner-sync:1" {
            return Err(format!("advertise was {loud}"));
        }
        let quiet = click(&window, "SHL.SET.250.201.DSK").await?;
        if quiet != "advertise:0|quiet:1|owner-sync:1" {
            return Err(format!("quiet was {quiet}"));
        }
        Ok(())
    });
}

#[test]
fn shl_set_260_101_help_shortcuts_and_commands() {
    run(|window| async move {
        let closed = value(&window, "SHL.SET.260.101.DSK")?;
        let expected = "open:0|shortcuts:Ctrl+K Search,Ctrl+N New object,Ctrl+/ Help|commands:search,new-object,jump-unread";
        if closed != expected {
            return Err(format!("help was {closed}"));
        }
        let open = click(&window, "SHL.SET.260.101.DSK").await?;
        if open != expected.replacen("open:0", "open:1", 1) {
            return Err(format!("open help was {open}"));
        }
        Ok(())
    });
}

#[test]
fn cvs_blk_260_101_unread_divider_moves_forward() {
    run(|window| async move {
        let initial = value(&window, "CVS.BLK.260.101.DSK")?;
        if initial != "cursor:0|divider:10|first:msg-u10|backfill:|rewind:|forward:1" {
            return Err(format!("unread start was {initial}"));
        }
        let read = click(&window, "CVS.BLK.260.101.DSK").await?;
        if read != "cursor:20|divider:30|first:msg-u30|backfill:|rewind:|forward:1" {
            return Err(format!("after read was {read}"));
        }
        let between = click(&window, "CVS.BLK.260.101.DSK").await?;
        if between != "cursor:20|divider:30|first:msg-u30|backfill:msg-u15|rewind:|forward:1" {
            return Err(format!("backfill was {between}"));
        }
        let rewind = click(&window, "CVS.BLK.260.101.DSK").await?;
        if rewind != "cursor:20|divider:30|first:msg-u30|backfill:msg-u15|rewind:refused|forward:1"
        {
            return Err(format!("rewind was {rewind}"));
        }
        Ok(())
    });
}

#[test]
fn cvs_blk_260_202_reactions_and_author_badge() {
    run(|window| async move {
        let initial = value(&window, "CVS.BLK.260.202.DSK")?;
        if initial != "author:Ada|reaction:|badge:0" {
            return Err(format!("reaction start was {initial}"));
        }
        let reacted = click(&window, "CVS.BLK.260.202.DSK").await?;
        if reacted != "author:Ada|reaction:ack|badge:1" {
            return Err(format!("reaction badge was {reacted}"));
        }
        let read = click(&window, "CVS.BLK.260.202.DSK").await?;
        if read != "author:Ada|reaction:ack|badge:0" {
            return Err(format!("reaction read was {read}"));
        }
        Ok(())
    });
}

#[test]
fn cvs_blk_260_203_reply_edit_delete_own_message() {
    run(|window| async move {
        let initial = value(&window, "CVS.BLK.260.203.DSK")?;
        if initial != "reply:0|edited:0|marker:none|deleted:0|other:foreign|other-body:foreign" {
            return Err(format!("message start was {initial}"));
        }
        let reply = click(&window, "CVS.BLK.260.203.DSK").await?;
        if reply != "reply:1|edited:0|marker:none|deleted:0|other:foreign|other-body:foreign" {
            return Err(format!("reply was {reply}"));
        }
        let edited = click(&window, "CVS.BLK.260.203.DSK").await?;
        if edited
            != "reply:1|edited:1|marker:from-change|deleted:0|other:foreign|other-body:foreign"
        {
            return Err(format!("edit was {edited}"));
        }
        let deleted = click(&window, "CVS.BLK.260.203.DSK").await?;
        if deleted
            != "reply:1|edited:1|marker:from-change|deleted:1|other:foreign|other-body:foreign"
        {
            return Err(format!("delete was {deleted}"));
        }
        let refused = click(&window, "CVS.BLK.260.203.DSK").await?;
        if refused
            != "reply:1|edited:1|marker:from-change|deleted:1|other:refused|other-body:foreign"
        {
            return Err(format!("foreign edit was {refused}"));
        }
        Ok(())
    });
}

#[test]
fn cvs_blk_260_204_mentions_filter_reply() {
    run(|window| async move {
        let initial = value(&window, "CVS.BLK.260.204.DSK")?;
        if initial != "reply-is-mention:1|first:msg-reply-mention|unread:1|jumped:" {
            return Err(format!("mentions were {initial}"));
        }
        let jumped = click(&window, "CVS.BLK.260.204.DSK").await?;
        if jumped != "reply-is-mention:1|first:|unread:0|jumped:msg-reply-mention" {
            return Err(format!("mention jump was {jumped}"));
        }
        Ok(())
    });
}

#[test]
fn cvs_blk_260_205_attach_file_or_object_link() {
    run(|window| async move {
        let attached = value(&window, "CVS.BLK.260.205.DSK")?;
        if attached != "file:file-spec|link:obj-atlas|back:msg-attach" {
            return Err(format!("attachments were {attached}"));
        }
        Ok(())
    });
}

#[test]
fn cvs_blk_260_102_search_conversation_space_or_all() {
    run(|window| async move {
        let found = value(&window, "CVS.BLK.260.102.DSK")?;
        let expected = "conversation:zephyr=1|space:zephyr=1|space:quasar=0|all:quasar=1|open:Be=Beta|jump:msg-zephyr";
        if found != expected {
            return Err(format!("search was {found}"));
        }
        Ok(())
    });
}

#[test]
fn cvs_blk_260_206_action_line() {
    run(|window| async move {
        let line = value(&window, "CVS.BLK.260.206.DSK")?;
        if line != "line:Ada renamed the conversation|kind:action|bubble:0|author:Ada" {
            return Err(format!("action line was {line}"));
        }
        Ok(())
    });
}

#[test]
fn cvs_blk_260_401_notice_level() {
    run(|window| async move {
        let initial = value(&window, "CVS.BLK.260.401.DSK")?;
        if initial != "space:all|conversation:inherit|effective:all|owner-devices:1" {
            return Err(format!("notice was {initial}"));
        }
        let muted = click(&window, "CVS.BLK.260.401.DSK").await?;
        if muted != "space:all|conversation:mute|effective:mute|owner-devices:1" {
            return Err(format!("muted notice was {muted}"));
        }
        Ok(())
    });
}

#[test]
fn cvs_blk_260_402_two_person_ucan_note() {
    run(|window| async move {
        let note = value(&window, "CVS.BLK.260.402.DSK")?;
        if note != "under:msg-group|readers:Ada,Ben|ucan:space/read|third:denied|guest:0|ecdh:0" {
            return Err(format!("two-person note was {note}"));
        }
        Ok(())
    });
}

#[test]
fn cvs_blk_260_403_watched_words_on_device() {
    run(|window| async move {
        let initial = value(&window, "CVS.BLK.260.403.DSK")?;
        if initial != "words:|badge:0|vault:0|device:1" {
            return Err(format!("watched words were {initial}"));
        }
        let badged = click(&window, "CVS.BLK.260.403.DSK").await?;
        if badged != "words:ship|badge:1|vault:0|device:1" {
            return Err(format!("watched badge was {badged}"));
        }
        Ok(())
    });
}

#[test]
fn cvs_blk_270_101_meeting_surfaces() {
    run(|window| async move {
        let initial = value(&window, "CVS.BLK.270.101.DSK")?;
        if initial != "when:1714521600000|duration:45|who:Ada,Ben|surfaces:notes,summary,transcript|revised:0" {
            return Err(format!("meeting was {initial}"));
        }
        let revised = click(&window, "CVS.BLK.270.101.DSK").await?;
        if revised != "when:1714521600000|duration:45|who:Ada,Ben|surfaces:notes,summary,transcript|revised:1" {
            return Err(format!("revised meeting was {revised}"));
        }
        Ok(())
    });
}

#[test]
fn cvs_shr_230_201_incoming_conversation_decline() {
    run(|window| async move {
        let pending = value(&window, "CVS.SHR.230.201.DSK")?;
        if pending != "status:pending|ucan:space/read|guest:0|ecdh:0|stuck:0|attempts:1" {
            return Err(format!("incoming was {pending}"));
        }
        let declined = click(&window, "CVS.SHR.230.201.DSK").await?;
        if declined != "status:declined|ucan:space/read|guest:0|ecdh:0|stuck:1|attempts:1" {
            return Err(format!("decline was {declined}"));
        }
        let again = click(&window, "CVS.SHR.230.201.DSK").await?;
        if again != "status:declined|ucan:space/read|guest:0|ecdh:0|stuck:1|attempts:2" {
            return Err(format!("decline did not stick: {again}"));
        }
        Ok(())
    });
}

#[test]
fn agt_cmd_210_204_choose_scheduled_device() {
    run(|window| async move {
        let initial = value(&window, "AGT.CMD.210.204.DSK")?;
        if initial != "runner:Desk|choices:Desk,Phone" {
            return Err(format!("runner was {initial}"));
        }
        let moved = click(&window, "AGT.CMD.210.204.DSK").await?;
        if moved != "runner:Phone|choices:Desk,Phone" {
            return Err(format!("moved runner was {moved}"));
        }
        Ok(())
    });
}

#[test]
fn agt_cmd_210_205_effect_trace_replay() {
    run(|window| async move {
        let initial = value(&window, "AGT.CMD.210.205.DSK")?;
        if initial != "effects:query,write|replay:|secret:0"
            || initial.contains(SPRINT25_HOST_SECRET)
        {
            return Err(format!("trace was {initial}"));
        }
        let replay = click(&window, "AGT.CMD.210.205.DSK").await?;
        if replay != "effects:query,write|replay:query,write|secret:0"
            || replay.contains(SPRINT25_HOST_SECRET)
        {
            return Err(format!("replay was {replay}"));
        }
        Ok(())
    });
}

#[test]
fn agt_cmd_210_206_background_memory() {
    run(|window| async move {
        let memory = value(&window, "AGT.CMD.210.206.DSK")?;
        let expected = "extracted:4|rolled:3|decayed:1|received:Ada likes tea; Ben likes rust|later:1|gone:Cara";
        if memory != expected {
            return Err(format!("memory was {memory}"));
        }
        Ok(())
    });
}

#[test]
fn agt_cmd_220_201_schedules_are_objects() {
    run(|window| async move {
        let schedules = value(&window, "AGT.CMD.220.201.DSK")?;
        if schedules != "schedule:1|trigger:1|queried:2" {
            return Err(format!("schedules were {schedules}"));
        }
        Ok(())
    });
}

#[test]
fn agt_cmd_220_202_agent_programs_apply_while_open() {
    run(|window| async move {
        let initial = value(&window, "AGT.CMD.220.202.DSK")?;
        if initial != "body:draft v1|applied:draft v1|open:1" {
            return Err(format!("program was {initial}"));
        }
        let edited = click(&window, "AGT.CMD.220.202.DSK").await?;
        if edited != "body:draft v2|applied:draft v2|open:1" {
            return Err(format!("edited program was {edited}"));
        }
        Ok(())
    });
}

#[test]
fn agt_obj_110_405_credentials_stay_on_host() {
    run(|window| async move {
        let stored = value(&window, "AGT.OBJ.110.405.DSK")?;
        if stored != "host:1|prompt:0|trace:0|vault:0|scrubbed:1"
            || stored.contains(SPRINT25_HOST_SECRET)
        {
            return Err(format!("credentials were {stored}"));
        }
        Ok(())
    });
}
