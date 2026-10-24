//! Wires Sprint 33 optional on-device assistant to the vault write API.

use std::cell::RefCell;
use std::rc::Rc;

use db_core::{AssistantModelChoice, ObjectType, PropertyValue, VaultManager};
use slint::{ComponentHandle, Global, SharedString};

use crate::{resolve_vault_data_dir, CentralUiBridge, CentralWin11Shell, Sprint33Bridge, Sprint33Host};

struct Sprint33Session {
    #[allow(dead_code)]
    _dir: Option<tempfile::TempDir>,
    vault: VaultManager,
    space_id: String,
    seed_a: String,
    seed_b: String,
}

pub fn wire_sprint33_host(window: &Sprint33Host) -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| err.to_string())?;
    let path = dir.path().to_path_buf();
    let session = Rc::new(RefCell::new(open_session(&path, Some(dir))?));
    install_bridge(window, session);
    Ok(())
}

pub fn wire_sprint33_shell(window: &CentralWin11Shell) -> Result<(), String> {
    let dir = resolve_vault_data_dir().join("sprint33");
    let session = Rc::new(RefCell::new(open_session(&dir, None)?));
    install_bridge(window, session.clone());
    install_shell_side_effects(window, session);
    Ok(())
}

fn named_space(vault: &VaultManager, name: &str) -> Result<db_core::SpaceConfig, String> {
    if let Some(existing) = vault
        .list_spaces()
        .map_err(|err| err.to_string())?
        .into_iter()
        .find(|space| space.name == name)
    {
        return Ok(existing);
    }
    vault
        .create_space(name, true)
        .map_err(|err| err.to_string())
}

fn open_session(
    dir: &std::path::Path,
    holder: Option<tempfile::TempDir>,
) -> Result<Sprint33Session, String> {
    let vault = VaultManager::init_or_load(dir).map_err(|err| err.to_string())?;
    let space = named_space(&vault, "Assistant Lab")?;
    let seed_a = ensure_note(&vault, &space.space_id, "sprint33-seed-a", "Alpha")?;
    let seed_b = ensure_note(&vault, &space.space_id, "sprint33-seed-b", "Beta")?;
    Ok(Sprint33Session {
        _dir: holder,
        vault,
        space_id: space.space_id,
        seed_a,
        seed_b,
    })
}

fn ensure_note(
    vault: &VaultManager,
    space_id: &str,
    object_id: &str,
    title: &str,
) -> Result<String, String> {
    if vault
        .get_object(object_id)
        .map_err(|err| err.to_string())?
        .is_some()
    {
        return Ok(object_id.to_string());
    }
    vault
        .create_object_with_id(object_id, space_id, ObjectType::Note, title, Some("Todo"))
        .map_err(|err| err.to_string())?;
    Ok(object_id.to_string())
}

fn install_bridge<W>(window: &W, session: Rc<RefCell<Sprint33Session>>)
where
    W: ComponentHandle + 'static,
    for<'a> Sprint33Bridge<'a>: Global<'a, W>,
{
    refresh(window, &session.borrow());

    let session_toggle = session.clone();
    let weak_toggle = window.as_weak();
    window.global::<Sprint33Bridge>().on_toggle_ai(move || {
        let Some(window) = weak_toggle.upgrade() else {
            return;
        };
        let session = session_toggle.borrow_mut();
        let next = !session.vault.ai_enabled().unwrap_or(false);
        if let Err(err) = session.vault.set_ai_enabled(next) {
            window
                .global::<Sprint33Bridge>()
                .set_ai_gate_value(format!("error:{err}").into());
            return;
        }
        refresh(&window, &session);
    });

    let session_model = session.clone();
    let weak_model = window.as_weak();
    window.global::<Sprint33Bridge>().on_cycle_model(move || {
        let Some(window) = weak_model.upgrade() else {
            return;
        };
        let session = session_model.borrow_mut();
        let current = session
            .vault
            .assistant_model_choice()
            .unwrap_or(AssistantModelChoice::Local);
        let next = match current {
            AssistantModelChoice::Local => AssistantModelChoice::Remote,
            AssistantModelChoice::Remote => AssistantModelChoice::Local,
        };
        if let Err(err) = session.vault.set_assistant_model_choice(next) {
            window
                .global::<Sprint33Bridge>()
                .set_assistant_value(format!("error:{err}").into());
            return;
        }
        refresh(&window, &session);
    });

    let session_invite = session.clone();
    let weak_invite = window.as_weak();
    window.global::<Sprint33Bridge>().on_invite_space(move || {
        let Some(window) = weak_invite.upgrade() else {
            return;
        };
        let session = session_invite.borrow_mut();
        if let Err(err) = session.vault.invite_assistant_to_space(&session.space_id) {
            window
                .global::<Sprint33Bridge>()
                .set_assistant_value(format!("error:{err}").into());
            return;
        }
        refresh(&window, &session);
    });

    let session_run = session;
    let weak_run = window.as_weak();
    window.global::<Sprint33Bridge>().on_run_assistant(move || {
        let Some(window) = weak_run.upgrade() else {
            return;
        };
        let session = session_run.borrow_mut();
        let model = session
            .vault
            .assistant_model_choice()
            .unwrap_or(AssistantModelChoice::Local);
        let bulk = vec![session.seed_a.clone(), session.seed_b.clone()];
        match session.vault.assistant_create_and_bulk_edit(
            &session.space_id,
            "Assistant note",
            &bulk,
            "status",
            PropertyValue::Select("Done".into()),
            model,
        ) {
            Ok(result) => {
                let bridge = window.global::<Sprint33Bridge>();
                bridge.set_assistant_value(result.label().into());
                bridge.set_assistant_body(
                    format!(
                        "Created {} and bulk-edited {} objects via vault write API. Trace: {}.",
                        result.created_title,
                        result.bulk_count,
                        result.effect_kinds.join(","),
                    )
                    .into(),
                );
                refresh_gate_only(&window, &session);
            }
            Err(err) => {
                window
                    .global::<Sprint33Bridge>()
                    .set_assistant_value(format!("error:{err}").into());
            }
        }
    });
}

/// When AI turns off in the integrated shell, drop Pepper pin and close the drawer.
fn install_shell_side_effects(
    window: &CentralWin11Shell,
    session: Rc<RefCell<Sprint33Session>>,
) {
    // Re-wrap toggle so shell chrome reacts after the vault write.
    let weak_toggle = window.as_weak();
    window.global::<Sprint33Bridge>().on_toggle_ai(move || {
        let Some(window) = weak_toggle.upgrade() else {
            return;
        };
        let session = session.borrow_mut();
        let next = !session.vault.ai_enabled().unwrap_or(false);
        if let Err(err) = session.vault.set_ai_enabled(next) {
            window
                .global::<Sprint33Bridge>()
                .set_ai_gate_value(format!("error:{err}").into());
            return;
        }
        refresh(&window, &session);
        let ui = window.global::<CentralUiBridge>();
        if !next {
            ui.set_copilot_drawer_open(false);
            if ui.get_channels_active_pin().as_str() == "pepper_hq" {
                ui.set_channels_active_pin(SharedString::from("command_center"));
            }
        }
    });
}

fn refresh<W>(window: &W, session: &Sprint33Session)
where
    W: ComponentHandle,
    for<'a> Sprint33Bridge<'a>: Global<'a, W>,
{
    let bridge = window.global::<Sprint33Bridge>();
    let ai_on = session.vault.ai_enabled().unwrap_or(false);
    let invited = session
        .vault
        .assistant_invited_to_space(&session.space_id)
        .unwrap_or(false);
    let model = session
        .vault
        .assistant_model_choice()
        .unwrap_or(AssistantModelChoice::Local);

    bridge.set_ai_enabled(ai_on);
    bridge.set_space_invited(invited);
    bridge.set_model_choice(SharedString::from(model.as_str()));
    bridge.set_ai_gate_value(SharedString::from(gate_label(ai_on)));

    let current = bridge.get_assistant_value().to_string();
    if current.starts_with("created:") {
        return;
    }

    bridge.set_assistant_value(SharedString::from(idle_assistant_label(
        model, invited, ai_on,
    )));
    if ai_on {
        bridge.set_assistant_body(
            "Invite the assistant to a Space, pick local or remote, then create and bulk-edit."
                .into(),
        );
    } else {
        bridge.set_assistant_body(
            "Turn AI on, invite a Space, pick local or remote, then create and bulk-edit.".into(),
        );
    }
}

fn refresh_gate_only<W>(window: &W, session: &Sprint33Session)
where
    W: ComponentHandle,
    for<'a> Sprint33Bridge<'a>: Global<'a, W>,
{
    let bridge = window.global::<Sprint33Bridge>();
    let ai_on = session.vault.ai_enabled().unwrap_or(false);
    let invited = session
        .vault
        .assistant_invited_to_space(&session.space_id)
        .unwrap_or(false);
    let model = session
        .vault
        .assistant_model_choice()
        .unwrap_or(AssistantModelChoice::Local);
    bridge.set_ai_enabled(ai_on);
    bridge.set_space_invited(invited);
    bridge.set_model_choice(SharedString::from(model.as_str()));
    bridge.set_ai_gate_value(SharedString::from(gate_label(ai_on)));
}

fn gate_label(ai_on: bool) -> String {
    if ai_on {
        "ai:on|pepper:present|drawer:present|chrome:present".into()
    } else {
        "ai:off|pepper:absent|drawer:absent|chrome:absent".into()
    }
}

fn idle_assistant_label(model: AssistantModelChoice, invited: bool, ai_on: bool) -> String {
    format!(
        "idle|model:{}|invited:{}|ai:{}",
        model.as_str(),
        if invited { 1 } else { 0 },
        if ai_on { "on" } else { "off" },
    )
}
