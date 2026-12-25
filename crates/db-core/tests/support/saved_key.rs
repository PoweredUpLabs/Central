//! Copying a test vault's saved key along with the vault (`CNTRL-B-009`).

use std::path::Path;

/// Gives the vault in `to` the saved key of the vault in `from`, as if its owner had
/// entered the key there. Each test vault keeps its key in its own folder.
pub fn share_saved_key(from: &Path, to: &Path) {
    let file = |vault: &Path| vault_keys::default_host_state_dir(vault).join("vault-key.secrets");
    let target = file(to);
    std::fs::create_dir_all(target.parent().expect("state folder")).expect("state folder");
    std::fs::copy(file(from), target).expect("copy saved key");
}
