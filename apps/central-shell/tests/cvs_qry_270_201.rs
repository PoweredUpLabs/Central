//! Dewey: `CVS.QRY.270.201.DSK` — export the link graph.
//!
//! Shell export button is deferred (plugin toolbar). Vault graph export stays covered.

use db_core::{ObjectType, QueryCapability, VaultManager};

const SPACE: &str = "space-personal-vault";

#[test]
fn cvs_qry_270_201_export_the_link_graph() {
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = QueryCapability::owner();
    let alpha = vault
        .create_object(SPACE, ObjectType::Note, "Alpha", None)
        .expect("alpha");
    let beta = vault
        .create_object(SPACE, ObjectType::Note, "Beta", None)
        .expect("beta");
    vault
        .set_object_links(&alpha.id, &[beta.id])
        .expect("link");

    let value = vault
        .export_link_graph_label(SPACE, Some(&owner))
        .expect("export");
    assert_eq!(value, "nodes:2|edges:1|Alpha -> Beta");
}
