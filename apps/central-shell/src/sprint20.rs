//! Wires the sprint 20 surface to the vault, media objects, and bookmark fetch.

use crate::{resolve_vault_data_dir, CentralWin11Shell, Sprint20Bridge, Sprint20Host};
use db_core::{LocalApiKeyAccess, UcanMemberCapability, VaultManager};
use editor_block::{
    central_media_objects, fetch_bookmark_preview, media_action_label, media_body,
    presentation_summary, toggle_media_presentation, MediaObjectView, CENTRAL_BOOKMARK_FIXTURE_URL,
};
use slint::{ComponentHandle, Global};
use std::cell::RefCell;
use std::rc::Rc;

struct Sprint20Session {
    #[allow(dead_code)]
    _dir: Option<tempfile::TempDir>,
    vault: VaultManager,
    media: Vec<MediaObjectView>,
    member_id: Option<String>,
    api_key_id: Option<String>,
    alpha_space_id: String,
    alpha_name: String,
    beta_space_id: String,
}

pub fn wire_sprint20_host(window: &Sprint20Host) -> Result<(), String> {
    let dir = tempfile::tempdir().map_err(|err| err.to_string())?;
    let path = dir.path().to_path_buf();
    let session = Rc::new(RefCell::new(open_session(&path, Some(dir))?));
    install_sprint20(window, session);
    Ok(())
}

pub fn wire_sprint20_shell(window: &CentralWin11Shell) -> Result<(), String> {
    let dir = resolve_vault_data_dir().join("sprint20");
    let session = Rc::new(RefCell::new(open_session(&dir, None)?));
    install_sprint20(window, session);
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
) -> Result<Sprint20Session, String> {
    let vault = VaultManager::init_or_load(dir).map_err(|err| err.to_string())?;
    let alpha = named_space(&vault, "Alpha")?;
    let beta = named_space(&vault, "Beta")?;
    Ok(Sprint20Session {
        _dir: holder,
        vault,
        media: central_media_objects(),
        member_id: None,
        api_key_id: None,
        alpha_space_id: alpha.space_id,
        alpha_name: alpha.name,
        beta_space_id: beta.space_id,
    })
}

fn install_sprint20<W>(window: &W, session: Rc<RefCell<Sprint20Session>>)
where
    W: ComponentHandle + 'static,
    for<'a> Sprint20Bridge<'a>: Global<'a, W>,
{
    refresh(window, &session.borrow());

    let session_media = session.clone();
    let weak_media = window.as_weak();
    window.global::<Sprint20Bridge>().on_cycle_media(move || {
        let Some(window) = weak_media.upgrade() else {
            return;
        };
        let mut session = session_media.borrow_mut();
        toggle_media_presentation(&mut session.media);
        let bridge = window.global::<Sprint20Bridge>();
        apply_media(&bridge, &session.media);
    });

    let weak_bookmark = window.as_weak();
    window
        .global::<Sprint20Bridge>()
        .on_fetch_bookmark(move || {
            let Some(window) = weak_bookmark.upgrade() else {
                return;
            };
            let bridge = window.global::<Sprint20Bridge>();
            match fetch_bookmark_preview(CENTRAL_BOOKMARK_FIXTURE_URL) {
                Ok(preview) => {
                    bridge.set_bookmark_summary(preview.summary().into());
                    bridge.set_bookmark_body(
                        format!(
                            "{}\n{}\n{}",
                            preview.title, preview.description, preview.preview_image
                        )
                        .into(),
                    );
                    bridge.set_bookmark_action("Fetched".into());
                }
                Err(err) => {
                    bridge.set_bookmark_summary(format!("error:{err}").into());
                    bridge.set_bookmark_body(err.to_string().into());
                }
            }
        });

    let session_members = session.clone();
    let weak_members = window.as_weak();
    window
        .global::<Sprint20Bridge>()
        .on_cycle_members(move || {
            let Some(window) = weak_members.upgrade() else {
                return;
            };
            let bridge = window.global::<Sprint20Bridge>();
            let mut session = session_members.borrow_mut();
            if session.member_id.is_none() {
                match session.vault.invite_space_member(
                    &session.alpha_space_id,
                    "Ada",
                    "ada-member-pubkey",
                    UcanMemberCapability::Read,
                ) {
                    Ok(member) => {
                        let token = member.ucan_token_json.to_ascii_lowercase();
                        if !member.ucan_token_json.contains("\"typ\":\"ucan\"")
                            || !member.ucan_token_json.contains("space/read")
                            || token.contains("acl")
                        {
                            bridge.set_members_summary("error:not-ucan".into());
                            return;
                        }
                        session.member_id = Some(member.member_id.clone());
                        let active = session
                            .vault
                            .list_space_members(&session.alpha_space_id)
                            .map(|members| {
                                members.iter().filter(|item| item.left_at.is_none()).count()
                            })
                            .unwrap_or(0);
                        bridge.set_members_summary(
                            format!(
                                "members:{active}|{}|can:{}|ucan:{}|left:0",
                                member.display_name,
                                member.capability.ability(),
                                member.ucan_cid
                            )
                            .into(),
                        );
                        bridge.set_members_body(
                            format!(
                                "{} · UCAN {}",
                                member.display_name,
                                member.capability.ability()
                            )
                            .into(),
                        );
                        bridge.set_members_action("Leave space".into());
                    }
                    Err(err) => {
                        bridge.set_members_summary(format!("error:{err}").into());
                    }
                }
            } else if let Some(member_id) = session.member_id.clone() {
                match session.vault.leave_space_member(&member_id) {
                    Ok(member) => {
                        let active = session
                            .vault
                            .list_space_members(&session.alpha_space_id)
                            .map(|members| {
                                members.iter().filter(|item| item.left_at.is_none()).count()
                            })
                            .unwrap_or(1);
                        bridge.set_members_summary(
                            format!("members:{active}|ucan:revoked|left:1").into(),
                        );
                        bridge.set_members_body(
                            format!("{} left. UCAN revoked.", member.display_name).into(),
                        );
                        bridge.set_members_action("Invite with UCAN".into());
                        session.member_id = None;
                    }
                    Err(err) => {
                        bridge.set_members_summary(format!("error:{err}").into());
                    }
                }
            }
        });

    let session_keys = session;
    let weak_keys = window.as_weak();
    window
        .global::<Sprint20Bridge>()
        .on_cycle_api_key(move || {
            let Some(window) = weak_keys.upgrade() else {
                return;
            };
            let bridge = window.global::<Sprint20Bridge>();
            let mut session = session_keys.borrow_mut();
            if session.api_key_id.is_none() {
                match session.vault.create_local_api_key(
                    &[session.alpha_space_id.clone()],
                    LocalApiKeyAccess::Read,
                ) {
                    Ok(key) => {
                        session.api_key_id = Some(key.key_id.clone());
                        apply_api_key(&bridge, &session, &key);
                        bridge.set_api_key_action("Allow read-write".into());
                    }
                    Err(err) => bridge.set_api_key_summary(format!("error:{err}").into()),
                }
            } else if let Some(key_id) = session.api_key_id.clone() {
                match session
                    .vault
                    .set_local_api_key_access(&key_id, LocalApiKeyAccess::ReadWrite)
                {
                    Ok(key) => {
                        apply_api_key(&bridge, &session, &key);
                        bridge.set_api_key_action("Read-write key".into());
                    }
                    Err(err) => bridge.set_api_key_summary(format!("error:{err}").into()),
                }
            }
        });
}

fn refresh<W>(window: &W, session: &Sprint20Session)
where
    W: ComponentHandle,
    for<'a> Sprint20Bridge<'a>: Global<'a, W>,
{
    let bridge = window.global::<Sprint20Bridge>();
    apply_media(&bridge, &session.media);
    bridge.set_bookmark_summary("title:|description:|image:".into());
    bridge.set_bookmark_body("No preview yet.".into());
    bridge.set_bookmark_action("Fetch preview".into());
    bridge.set_members_summary("members:0".into());
    bridge.set_members_body("No members yet. Invite is a UCAN capability.".into());
    bridge.set_members_action("Invite with UCAN".into());
    bridge.set_api_key_summary("spaces:|access:read".into());
    bridge.set_api_key_body(
        format!(
            "Chosen Space: {}. {} stays out of this key.",
            session.alpha_name, "Beta"
        )
        .into(),
    );
    bridge.set_api_key_action("Create read key".into());
}

fn apply_media(bridge: &Sprint20Bridge<'_>, media: &[MediaObjectView]) {
    bridge.set_media_summary(presentation_summary(media).into());
    bridge.set_media_body(media_body(media).into());
    bridge.set_media_action(media_action_label(media).into());
}

fn apply_api_key(
    bridge: &Sprint20Bridge<'_>,
    session: &Sprint20Session,
    key: &db_core::LocalApiKey,
) {
    let write_label = if key.allows(&session.alpha_space_id, true) {
        "allowed"
    } else {
        "denied"
    };
    let other_label = if key.allows(&session.beta_space_id, false) {
        "allowed"
    } else {
        "denied"
    };
    bridge.set_api_key_summary(
        format!(
            "spaces:{}|access:{}|write:{write_label}|other:{other_label}",
            session.alpha_name,
            key.access.as_str()
        )
        .into(),
    );
    bridge.set_api_key_body(
        format!(
            "{} can {} {}. {} is out of scope.",
            session.alpha_name,
            key.access.as_str(),
            session.alpha_name,
            "Beta"
        )
        .into(),
    );
}
