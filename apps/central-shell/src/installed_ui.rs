//! Sprint 14 window: first-party packs, plugins, and custom hubs.

use db_core::VaultManager;
use installed_surfaces::{
    connect_anytype_mcp, host_and_join_custom_hub, ingest_banking_sample, ingest_gmail_sample,
    inject_journal_pack, inject_sovereign_crm, run_media_sample, sync_calendar_sample,
    verify_local_member_tap, PERSONAL_SPACE,
};
use slint::ComponentHandle;
use std::path::Path;
use std::rc::Rc;

slint::slint! {
    import { CentralTokens } from "../ui/design-tokens.slint";
    import { Sprint14Surface } from "../ui/installed/sprint-14.slint";

    export component Sprint14Host inherits Window {
        title: "Central — Packs, plugins, and hubs";
        preferred-width: 880px;
        preferred-height: 760px;
        min-width: 480px;
        min-height: 480px;
        background: CentralTokens.color-bg-canvas;
        default-font-family: "sans-serif";
        default-font-size: CentralTokens.font-body-md;

        in-out property <string> visible-panel <=> surface.visible-panel;
        in-out property <string> crm-status <=> surface.crm-status;
        in-out property <string> jrn-status <=> surface.jrn-status;
        in-out property <string> bnk-status <=> surface.bnk-status;
        in-out property <string> gml-status <=> surface.gml-status;
        in-out property <string> gcl-status <=> surface.gcl-status;
        in-out property <string> nfc-status <=> surface.nfc-status;
        in-out property <string> med-status <=> surface.med-status;
        in-out property <string> atp-status <=> surface.atp-status;
        in-out property <string> atp-base-url <=> surface.atp-base-url;
        in-out property <string> atp-code <=> surface.atp-code;
        in-out property <string> hub-status <=> surface.hub-status;
        in-out property <string> hub-name <=> surface.hub-name;
        in-out property <string> hub-relay <=> surface.hub-relay;

        callback inject-crm <=> surface.inject-crm;
        callback inject-journal <=> surface.inject-journal;
        callback ingest-bank <=> surface.ingest-bank;
        callback ingest-gmail <=> surface.ingest-gmail;
        callback sync-calendar <=> surface.sync-calendar;
        callback verify-nfc <=> surface.verify-nfc;
        callback run-media <=> surface.run-media;
        callback connect-anytype <=> surface.connect-anytype;
        callback host-join-hub <=> surface.host-join-hub;

        surface := Sprint14Surface {
            width: 100%;
            height: 100%;
        }
    }
}

pub fn wire_installed_actions(
    window: &Sprint14Host,
    vault: Rc<VaultManager>,
    runtime: Rc<tokio::runtime::Runtime>,
) {
    let weak = window.as_weak();
    let vault_crm = vault.clone();
    window.on_inject_crm(move || {
        let status = match inject_sovereign_crm(&vault_crm, PERSONAL_SPACE) {
            Ok(report) => report.status_label,
            Err(error) => format!("error:{error}"),
        };
        if let Some(host) = weak.upgrade() {
            host.set_crm_status(status.into());
        }
    });

    let weak = window.as_weak();
    let vault_journal = vault.clone();
    window.on_inject_journal(move || {
        let status = match inject_journal_pack(&vault_journal, PERSONAL_SPACE) {
            Ok(report) => report.status_label,
            Err(error) => format!("error:{error}"),
        };
        if let Some(host) = weak.upgrade() {
            host.set_jrn_status(status.into());
        }
    });

    let weak = window.as_weak();
    let vault_bank = vault.clone();
    window.on_ingest_bank(move || {
        let status = match ingest_banking_sample(&vault_bank, PERSONAL_SPACE) {
            Ok(report) => report.status_label,
            Err(error) => format!("error:{error}"),
        };
        if let Some(host) = weak.upgrade() {
            host.set_bnk_status(status.into());
        }
    });

    let weak = window.as_weak();
    let vault_gmail = vault.clone();
    window.on_ingest_gmail(move || {
        let status = match ingest_gmail_sample(&vault_gmail, PERSONAL_SPACE) {
            Ok(report) => report.status_label,
            Err(error) => format!("error:{error}"),
        };
        if let Some(host) = weak.upgrade() {
            host.set_gml_status(status.into());
        }
    });

    let weak = window.as_weak();
    let vault_calendar = vault.clone();
    window.on_sync_calendar(move || {
        let status = match sync_calendar_sample(&vault_calendar, PERSONAL_SPACE) {
            Ok(report) => report.status_label,
            Err(error) => format!("error:{error}"),
        };
        if let Some(host) = weak.upgrade() {
            host.set_gcl_status(status.into());
        }
    });

    let weak = window.as_weak();
    let vault_nfc = vault.clone();
    window.on_verify_nfc(move || {
        let status = match verify_local_member_tap(&vault_nfc, PERSONAL_SPACE) {
            Ok(report) => report.status_label,
            Err(error) => format!("error:{error}"),
        };
        if let Some(host) = weak.upgrade() {
            host.set_nfc_status(status.into());
        }
    });

    let weak = window.as_weak();
    let vault_media = vault.clone();
    window.on_run_media(move || {
        let status = match run_media_sample(&vault_media, PERSONAL_SPACE) {
            Ok(report) => report.status_label,
            Err(error) => format!("error:{error}"),
        };
        if let Some(host) = weak.upgrade() {
            host.set_med_status(status.into());
        }
    });

    let weak = window.as_weak();
    let vault_anytype = vault.clone();
    let runtime_anytype = runtime;
    window.on_connect_anytype(move || {
        let Some(host) = weak.upgrade() else {
            return;
        };
        let base_url = host.get_atp_base_url().to_string();
        let code = host.get_atp_code().to_string();
        let status = if base_url.trim().is_empty() {
            "needs-base-url".to_string()
        } else {
            match runtime_anytype.block_on(connect_anytype_mcp(
                &vault_anytype,
                PERSONAL_SPACE,
                &base_url,
                &code,
            )) {
                Ok(report) => report.status_label,
                Err(error) => format!("error:{error}"),
            }
        };
        host.set_atp_status(status.into());
    });

    let weak = window.as_weak();
    let vault_hub = vault;
    window.on_host_join_hub(move || {
        let Some(host) = weak.upgrade() else {
            return;
        };
        let name = host.get_hub_name().to_string();
        let relay = host.get_hub_relay().to_string();
        let status = match host_and_join_custom_hub(&vault_hub, &name, &relay) {
            Ok(report) => report.status_label,
            Err(error) => format!("error:{error}"),
        };
        host.set_hub_status(status.into());
    });
}

pub fn run_installed_surface(data_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let vault = Rc::new(VaultManager::init_or_load(data_dir)?);
    let runtime = Rc::new(tokio::runtime::Runtime::new()?);
    let window = Sprint14Host::new()?;
    crate::apply_xdg_app_id();
    wire_installed_actions(&window, vault, runtime);
    window.run()?;
    Ok(())
}
