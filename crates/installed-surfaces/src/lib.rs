//! First-party pack, plugin, and custom-hub surfaces for Sprint 14.

// Helpers and connector APIs are shared across packs; several are reserved for
// upcoming connectors and only referenced from integration tests today.
#![allow(dead_code, unused_imports)]

mod anytype;
mod banking;
mod calendar;
mod crm;
mod error;
mod gmail;
mod hub;
mod journal;
mod media;
mod nfc;
mod seal;
mod space;
mod tool_packs;
mod type_pack;

pub use anytype::{connect_anytype_mcp, spawn_anytype_fixture, AnytypeConnectReport};
pub use banking::{
    ingest_banking_feed, ingest_banking_sample, sample_banking_feed, BankIngestReport,
    BANK_STATUS_LABEL,
};
pub use calendar::{
    sample_calendar_events, sync_calendar_sample, sync_google_calendar, CalendarSyncReport,
    CALENDAR_STATUS_LABEL,
};
pub use crm::{
    crm_pack_manifest, inject_sovereign_crm, CrmInjection, CRM_PACK_ID, CRM_STATUS_LABEL,
};
pub use error::InstalledSurfaceError;
pub use gmail::{
    ingest_gmail_mailbox, ingest_gmail_sample, sample_imap_messages, GmailIngestReport,
    GMAIL_STATUS_LABEL,
};
pub use hub::{host_and_join_custom_hub, HubFlow};
pub use journal::{
    inject_journal_pack, journal_pack_manifest, JournalInjection, JOURNAL_PACK_ID,
    JOURNAL_STATUS_LABEL,
};
pub use media::{run_media_sample, MediaIpcReport, MEDIA_STATUS_LABEL};
pub use nfc::{
    issue_ntag_challenge, sign_member_tap, verify_local_member_tap, verify_ntag424_tap,
    VerifiedTap, NFC_STATUS_LABEL,
};
pub use seal::{open_connector_secret, seal_connector_secret, SealedSecret};
pub use space::PERSONAL_SPACE;
pub use tool_packs::{
    install_required_packs, install_tool_with_packs, missing_packs, missing_tool_packs, ToolInstall,
};
pub use type_pack::{
    first_party_type_packs, freelance_ops_pack, install_type_pack, installed_type_packs,
    media_library_pack, uninstall_type_pack, TypePack, TypePackInstall, TypePackOption,
    TypePackProperty, TypePackRemoval, TypePackType, FREELANCE_OPS_PACK_ID, MEDIA_LIBRARY_PACK_ID,
};
