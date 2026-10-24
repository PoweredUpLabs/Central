//! Wires Sprint 31 UCAN root handoff and member removal-with-export.

use crate::{resolve_vault_data_dir, CentralWin11Shell, Sprint31Bridge, Sprint31Host};
use db_core::{UcanMemberCapability, VaultManager};
use slint::{ComponentHandle, Global};
use std::cell::RefCell;
use std::rc::Rc;

struct Sprint31Session {
    #[allow(dead_code)]
    _dir: Option<tempfile::TempDir>,
    vault: VaultManager,
    space_id: String,
    root_member_id: Option<String>,
    remove_member_id: Option<String>,
    export_dir: std::path::PathBuf,
}

pub fn wire_sprint31_host(window: &Sprint31Host) -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| err.to_string())?;
    let path = dir.path().to_path_buf();
    let session = Rc::new(RefCell::new(open_session(&path, Some(dir))?));
    install_sprint31(window, session);
    Ok(())
}

pub fn wire_sprint31_shell(window: &CentralWin11Shell) -> Result<(), String> {
    let dir = resolve_vault_data_dir().join("sprint31");
    let session = Rc::new(RefCell::new(open_session(&dir, None)?));
    install_sprint31(window, session);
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
    vault.create_space(name, true).map_err(|err| err.to_string())
}

fn open_session(
    dir: &std::path::Path,
    holder: Option<tempfile::TempDir>,
) -> Result<Sprint31Session, String> {
    let vault = VaultManager::init_or_load(dir).map_err(|err| err.to_string())?;
    let space = named_space(&vault, "UCAN Share Lab")?;
    let export_dir = dir.join("member-export-offer");
    Ok(Sprint31Session {
        _dir: holder,
        vault,
        space_id: space.space_id,
        root_member_id: None,
        remove_member_id: None,
        export_dir,
    })
}

fn install_sprint31<W>(window: &W, session: Rc<RefCell<Sprint31Session>>)
where
    W: ComponentHandle + 'static,
    for<'a> Sprint31Bridge<'a>: Global<'a, W>,
{
    refresh(window, &session.borrow());

    let session_hand = session.clone();
    let weak_hand = window.as_weak();
    window.global::<Sprint31Bridge>().on_hand_root(move || {
        let Some(window) = weak_hand.upgrade() else {
            return;
        };
        let bridge = window.global::<Sprint31Bridge>();
        let mut session = session_hand.borrow_mut();
        match hand_root(&mut session) {
            Ok(summary) => {
                bridge.set_hand_root_value(summary.into());
                bridge.set_hand_root_body(
                    "Space root handed as a delegated UCAN (space/admin).".into(),
                );
                bridge.set_hand_root_action("Root handed".into());
            }
            Err(err) => {
                bridge.set_hand_root_value(format!("error:{err}").into());
            }
        }
    });

    let session_remove = session;
    let weak_remove = window.as_weak();
    window
        .global::<Sprint31Bridge>()
        .on_remove_member(move || {
            let Some(window) = weak_remove.upgrade() else {
                return;
            };
            let bridge = window.global::<Sprint31Bridge>();
            let mut session = session_remove.borrow_mut();
            match remove_member(&mut session) {
                Ok(summary) => {
                    bridge.set_remove_value(summary.into());
                    bridge.set_remove_body(
                        "Export offered, then UCAN access dropped while the Space was open."
                            .into(),
                    );
                    bridge.set_remove_action("Access dropped".into());
                }
                Err(err) => {
                    bridge.set_remove_value(format!("error:{err}").into());
                }
            }
        });
}

fn refresh<W>(window: &W, session: &Sprint31Session)
where
    W: ComponentHandle,
    for<'a> Sprint31Bridge<'a>: Global<'a, W>,
{
    let bridge = window.global::<Sprint31Bridge>();
    bridge.set_hand_root_value("root:idle".into());
    bridge.set_hand_root_body(
        format!(
            "Holder can hand the Space root UCAN for {} to another member.",
            session.space_id
        )
        .into(),
    );
    bridge.set_hand_root_action("Hand space root".into());
    bridge.set_remove_value("removal:idle".into());
    bridge.set_remove_body(
        "Removal offers a Space export, then drops UCAN access even if open.".into(),
    );
    bridge.set_remove_action("Remove member".into());
}

fn hand_root(session: &mut Sprint31Session) -> Result<String, String> {
    let holder = session
        .vault
        .space_root_holder_pubkey(&session.space_id)
        .map_err(|err| err.to_string())?;
    let member = if let Some(member_id) = session.root_member_id.clone() {
        session
            .vault
            .list_space_members(&session.space_id)
            .map_err(|err| err.to_string())?
            .into_iter()
            .find(|item| item.member_id == member_id)
            .ok_or_else(|| format!("member {member_id} missing"))?
    } else {
        let invited = session
            .vault
            .invite_space_member(
                &session.space_id,
                "Bea",
                "bea-sprint31-aud",
                UcanMemberCapability::Share,
            )
            .map_err(|err| err.to_string())?;
        session.root_member_id = Some(invited.member_id.clone());
        invited
    };

    let handed = session
        .vault
        .hand_space_root_to_member(&session.space_id, &holder, &member.member_id)
        .map_err(|err| err.to_string())?;
    let token = handed.member.ucan_token_json.to_ascii_lowercase();
    if !handed.member.ucan_token_json.contains("\"typ\":\"ucan\"")
        || !handed.member.ucan_token_json.contains("space/admin")
        || token.contains("acl")
        || !handed.member.capability.is_space_root()
    {
        return Err("not-ucan-root".into());
    }
    Ok(format!(
        "root:handed|can:{}|aud:{}|ucan:{}|prf:{}|member:{}",
        handed.member.capability.ability(),
        handed.member.audience_pubkey,
        handed.member.ucan_cid,
        handed.parent_root_cid,
        handed.member.display_name
    ))
}

fn remove_member(session: &mut Sprint31Session) -> Result<String, String> {
    let member_id = if let Some(member_id) = session.remove_member_id.clone() {
        member_id
    } else {
        let invited = session
            .vault
            .invite_space_member(
                &session.space_id,
                "Cy",
                "cy-sprint31-aud",
                UcanMemberCapability::Write,
            )
            .map_err(|err| err.to_string())?;
        session
            .vault
            .open_space_for_member(&invited.member_id)
            .map_err(|err| err.to_string())?;
        session.remove_member_id = Some(invited.member_id.clone());
        invited.member_id
    };

    if !session
        .vault
        .member_space_is_open(&member_id)
        .map_err(|err| err.to_string())?
    {
        session
            .vault
            .open_space_for_member(&member_id)
            .map_err(|err| err.to_string())?;
    }

    if session.export_dir.exists() {
        let _ = std::fs::remove_dir_all(&session.export_dir);
    }
    let removal = session
        .vault
        .remove_space_member_with_export(&member_id, &session.export_dir)
        .map_err(|err| err.to_string())?;
    session.remove_member_id = None;

    if !removal.export_offered || !removal.access_dropped || !removal.was_open {
        return Err(format!(
            "gate-failed export={} dropped={} open={}",
            removal.export_offered, removal.access_dropped, removal.was_open
        ));
    }
    let token = removal.member.ucan_token_json.to_ascii_lowercase();
    if token.contains("acl") || !removal.member.ucan_token_json.contains("\"revoked\":true") {
        return Err("not-ucan-revoke".into());
    }
    Ok(format!(
        "export:offered|access:dropped|was_open:1|ucan:revoked|path:{}",
        removal.export_path.display()
    ))
}
