use crate::error::InstalledSurfaceError;
use crate::seal::{open_connector_secret, seal_connector_secret};
use crate::space::{
    copy_public_properties, ensure_labeled_object, load_object, private_text, public_text,
    set_private_text, set_public_text, PERSONAL_SPACE,
};
use conn_banking_sync::{ingest_feed_item_to_transaction, ExternalBankFeedItem};
use db_core::{ObjectType, QueryCapability, VaultManager};

pub const BANK_STATUS_LABEL: &str = "sealed:1;ingested:1";
const PURPOSE: &str = "plg.bnk";
const SETUP_SECRET: &str = "central-bank-setup-token";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BankIngestReport {
    pub ingested: usize,
    pub status_label: String,
}

pub fn sample_banking_feed() -> Vec<ExternalBankFeedItem> {
    vec![ExternalBankFeedItem {
        external_id: "txn-1001".to_string(),
        provider: "banking-sync".to_string(),
        payee: "Studio supply".to_string(),
        amount_cents: 4200,
        posted_at_ms: 1_700_000_000_000,
    }]
}

pub fn ingest_banking_sample(
    vault: &VaultManager,
    space_id: &str,
) -> Result<BankIngestReport, InstalledSurfaceError> {
    ingest_banking_feed(vault, space_id, SETUP_SECRET, &sample_banking_feed())
}

pub fn ingest_banking_feed(
    vault: &VaultManager,
    space_id: &str,
    setup_secret: &str,
    items: &[ExternalBankFeedItem],
) -> Result<BankIngestReport, InstalledSurfaceError> {
    let sealed = seal_connector_secret(vault.public_key_hex(), PURPOSE, setup_secret)?;
    let connector_id = ensure_labeled_object(
        vault,
        space_id,
        ObjectType::Connector,
        "Banking sync",
        "plg.bnk.setup",
    )?;
    set_public_text(vault, &connector_id, "provider", "banking-sync")?;
    set_private_text(vault, &connector_id, "sealed_secret", &sealed.pack())?;

    for item in items {
        let draft = ingest_feed_item_to_transaction(space_id, item);
        let object_id = ensure_labeled_object(
            vault,
            space_id,
            ObjectType::Transaction,
            &item.payee,
            &format!("plg.bnk.tx.{}", item.external_id),
        )?;
        copy_public_properties(vault, &object_id, &draft.public_properties)?;
        set_public_text(
            vault,
            &object_id,
            "surface_key",
            &format!("plg.bnk.tx.{}", item.external_id),
        )?;
        set_public_text(vault, &object_id, "status", "Posted")?;
    }

    Ok(BankIngestReport {
        ingested: items.len(),
        status_label: format!("sealed:1;ingested:{}", items.len()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dewey: `PLG.BNK.610.201.DSK`
    #[test]
    fn plg_bnk_610_201_banking_sync_encrypted_ingestion() {
        let dir = tempfile::tempdir().unwrap();
        let vault = VaultManager::init_or_load(dir.path()).unwrap();
        let first = ingest_banking_sample(&vault, PERSONAL_SPACE).unwrap();
        let second = ingest_banking_sample(&vault, PERSONAL_SPACE).unwrap();
        assert_eq!(first.status_label, BANK_STATUS_LABEL);
        assert_eq!(second.ingested, 1);

        let transactions = vault
            .query_objects(
                PERSONAL_SPACE,
                Some(&ObjectType::Transaction),
                &[],
                Some(&QueryCapability::owner()),
            )
            .unwrap();
        assert_eq!(transactions.len(), 1);
        let amount = transactions[0]
            .public_properties
            .get("amount_cents")
            .and_then(|value| value.as_number());
        assert_eq!(amount, Some(4200.0));
        assert_eq!(
            public_text(&transactions[0], "description"),
            Some("Studio supply")
        );

        let connector = vault
            .query_objects(
                PERSONAL_SPACE,
                Some(&ObjectType::Connector),
                &[],
                Some(&QueryCapability::owner()),
            )
            .unwrap()
            .into_iter()
            .find(|doc| public_text(doc, "surface_key") == Some("plg.bnk.setup"))
            .unwrap();
        let packed = private_text(&connector, "sealed_secret").unwrap();
        assert!(!packed.contains(SETUP_SECRET));
        assert!(connector
            .public_properties
            .values()
            .all(|value| value.as_text() != Some(SETUP_SECRET)));
        let sealed = crate::seal::SealedSecret::unpack(packed).unwrap();
        let opened = open_connector_secret(vault.public_key_hex(), PURPOSE, &sealed).unwrap();
        assert_eq!(opened, SETUP_SECRET);
        let _ = load_object(&vault, &connector.id).unwrap();
    }
}
