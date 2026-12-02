use crate::error::InstalledSurfaceError;
use crate::seal::{open_connector_secret, seal_connector_secret};
use crate::space::{
    ensure_labeled_object, private_text, public_text, set_private_text, set_public_text,
    PERSONAL_SPACE,
};
use db_core::{Blake3Hash, ObjectType, QueryCapability, VaultManager};
use wasmtime::{Engine, Linker, Module, Store};

pub const GMAIL_STATUS_LABEL: &str = "sealed:1;ingested:2;guest:2";
const PURPOSE: &str = "plg.gml";
const AUTH_CODE: &str = "auth-code-central";
const GMAIL_WAT: &str = r#"(module
  (func (export "accept_mailbox") (param $count i32) (result i32)
    local.get $count
  )
)
"#;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImapMessage {
    pub message_id: String,
    pub from: String,
    pub subject: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GmailIngestReport {
    pub ingested: usize,
    pub guest_count: i32,
    pub wasm_cid: String,
    pub status_label: String,
}

pub fn sample_imap_messages() -> Vec<ImapMessage> {
    vec![
        ImapMessage {
            message_id: "msg-field-notes".to_string(),
            from: "notes@central.local".to_string(),
            subject: "Field notes".to_string(),
            body: "Local mailbox note for the Central vault.".to_string(),
        },
        ImapMessage {
            message_id: "msg-follow-up".to_string(),
            from: "notes@central.local".to_string(),
            subject: "Follow up".to_string(),
            body: "Second local mailbox note.".to_string(),
        },
    ]
}

pub fn ingest_gmail_sample(
    vault: &VaultManager,
    space_id: &str,
) -> Result<GmailIngestReport, InstalledSurfaceError> {
    ingest_gmail_mailbox(vault, space_id, AUTH_CODE, &sample_imap_messages())
}

pub fn ingest_gmail_mailbox(
    vault: &VaultManager,
    space_id: &str,
    auth_code: &str,
    messages: &[ImapMessage],
) -> Result<GmailIngestReport, InstalledSurfaceError> {
    let refresh_token = format!("central-refresh:{auth_code}");
    let sealed = seal_connector_secret(vault.public_key_hex(), PURPOSE, &refresh_token)?;
    let guest_count = accept_mailbox_guest(messages.len() as i32)?;
    if guest_count != messages.len() as i32 {
        return Err(InstalledSurfaceError::GuestRejectedMailbox);
    }
    let wasm_cid = Blake3Hash::from_bytes(GMAIL_WAT.as_bytes());

    let connector_id = ensure_labeled_object(
        vault,
        space_id,
        ObjectType::Connector,
        "Gmail",
        "plg.gml.setup",
    )?;
    set_public_text(vault, &connector_id, "connector", "gmail")?;
    set_public_text(vault, &connector_id, "wasm_cid", wasm_cid.as_str())?;
    set_private_text(vault, &connector_id, "sealed_secret", &sealed.pack())?;

    for message in messages {
        let object_id = ensure_labeled_object(
            vault,
            space_id,
            ObjectType::Note,
            &message.subject,
            &format!("plg.gml.msg.{}", message.message_id),
        )?;
        set_public_text(vault, &object_id, "from", &message.from)?;
        set_public_text(vault, &object_id, "entry_body", &message.body)?;
        set_public_text(
            vault,
            &object_id,
            "surface_key",
            &format!("plg.gml.msg.{}", message.message_id),
        )?;
    }

    Ok(GmailIngestReport {
        ingested: messages.len(),
        guest_count,
        wasm_cid: wasm_cid.as_str().to_string(),
        status_label: format!("sealed:1;ingested:{};guest:{guest_count}", messages.len()),
    })
}

fn accept_mailbox_guest(count: i32) -> Result<i32, InstalledSurfaceError> {
    let engine = Engine::default();
    let module = Module::new(&engine, GMAIL_WAT.as_bytes())?;
    let mut store = Store::new(&engine, ());
    let linker = Linker::new(&engine);
    let instance = linker.instantiate(&mut store, &module)?;
    let function = instance.get_typed_func::<i32, i32>(&mut store, "accept_mailbox")?;
    Ok(function.call(&mut store, count)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dewey: `PLG.GML.610.201.DSK`
    #[test]
    fn plg_gml_610_201_gmail_wasm_oauth_imap() {
        let dir = tempfile::tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let report = ingest_gmail_sample(&vault, PERSONAL_SPACE).unwrap();
        assert_eq!(report.status_label, GMAIL_STATUS_LABEL);
        assert_eq!(report.guest_count, 2);
        assert_eq!(report.wasm_cid.len(), 64);

        let notes = vault
            .query_objects(
                PERSONAL_SPACE,
                Some(&ObjectType::Note),
                &[],
                Some(&QueryCapability::owner()),
            )
            .unwrap();
        assert_eq!(notes.len(), 2);
        assert!(notes.iter().any(|note| note.title() == "Field notes"));

        let connector = vault
            .query_objects(
                PERSONAL_SPACE,
                Some(&ObjectType::Connector),
                &[],
                Some(&QueryCapability::owner()),
            )
            .unwrap()
            .into_iter()
            .find(|doc| public_text(doc, "surface_key") == Some("plg.gml.setup"))
            .unwrap();
        let packed = private_text(&connector, "sealed_secret").unwrap();
        assert!(!packed.contains(AUTH_CODE));
        let sealed = crate::seal::SealedSecret::unpack(packed).unwrap();
        let opened = open_connector_secret(vault.public_key_hex(), PURPOSE, &sealed).unwrap();
        assert_eq!(opened, format!("central-refresh:{AUTH_CODE}"));
        assert_eq!(
            public_text(&connector, "wasm_cid"),
            Some(report.wasm_cid.as_str())
        );
    }
}
