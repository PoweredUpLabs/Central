//! The bank sync options listed in `plugin.toml` (`PLG.BNK.010.101.DSK`).

use serde::Deserialize;

/// This plugin's `plugin.toml`, the same text `export_plugin!` embeds.
pub const PLUGIN_TOML: &str = include_str!("../plugin.toml");

/// One `[[bank_sync.providers]]` table: an option card in the Connect a bank picker.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ProviderEntry {
    pub id: String,
    pub label: String,
    /// Shown exactly as written, never computed.
    pub cost: String,
    /// `YYYY-MM-DD` the cost text was checked.
    pub cost_as_of: String,
    /// Where the data goes, shown exactly as written.
    pub data_path: String,
    /// Host suffixes this option may call: a host matches an entry when it equals it or ends
    /// with `.<entry>`.
    #[serde(default)]
    pub allowed_hosts: Vec<String>,
    /// `false` shows the card as "Coming soon".
    #[serde(default = "yes")]
    pub available: bool,
}

fn yes() -> bool {
    true
}

impl ProviderEntry {
    /// `true` when `host` is one of [`ProviderEntry::allowed_hosts`] or a subdomain of one.
    pub fn allows_host(&self, host: &str) -> bool {
        let host = host.trim_end_matches('.').to_ascii_lowercase();
        self.allowed_hosts.iter().any(|entry| {
            let entry = entry.to_ascii_lowercase();
            host == entry || host.ends_with(&format!(".{entry}"))
        })
    }
}

#[derive(Deserialize)]
struct File {
    bank_sync: BankSync,
}

#[derive(Deserialize)]
struct BankSync {
    providers: Vec<ProviderEntry>,
}

/// Parses the `[[bank_sync.providers]]` tables of a `plugin.toml`.
pub fn parse_providers(toml_text: &str) -> Result<Vec<ProviderEntry>, String> {
    let file: File = toml::from_str(toml_text).map_err(|e| e.to_string())?;
    Ok(file.bank_sync.providers)
}

/// The options in this plugin's own `plugin.toml`, in file order.
pub fn providers() -> &'static [ProviderEntry] {
    static CACHE: std::sync::OnceLock<Vec<ProviderEntry>> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| parse_providers(PLUGIN_TOML).expect("plugin.toml bank_sync providers"))
}

/// The option with this id.
pub fn provider(id: &str) -> Option<&'static ProviderEntry> {
    providers().iter().find(|p| p.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use central_plugin_sdk::Manifest;

    /// Dewey: `PLG.BNK.010.101.DSK`
    #[test]
    fn plg_bnk_010_101_provider_registry_in_plugin_toml() {
        let (manifest, _warnings) = Manifest::from_toml(PLUGIN_TOML).expect("manifest loads");
        assert_eq!(manifest.plugin.id, "central-plugin-finance");
        assert_eq!(manifest.plugin.category.key(), "finance");
        assert_eq!(manifest.plugin.tier.key(), "central-verified");

        let list = providers();
        let ids: Vec<&str> = list.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["simplefin", "plaid-direct"]);
        for p in list {
            for (name, text) in [
                ("label", &p.label),
                ("cost", &p.cost),
                ("data_path", &p.data_path),
            ] {
                assert!(!text.trim().is_empty(), "{}: empty {name}", p.id);
            }
            let date: Vec<&str> = p.cost_as_of.split('-').collect();
            assert!(
                date.len() == 3 && date.iter().all(|d| d.parse::<u32>().is_ok()),
                "{}: cost_as_of `{}` is not YYYY-MM-DD",
                p.id,
                p.cost_as_of
            );
        }

        let simplefin = provider("simplefin").unwrap();
        assert!(simplefin.allows_host("beta-bridge.simplefin.org"));
        assert!(simplefin.allows_host("simplefin.org"));
        assert!(!simplefin.allows_host("evilsimplefin.org"));
        assert!(!simplefin.allows_host("simplefin.org.example.com"));
        // The old manifest's Teller host is gone; Plaid hosts belong to plaid-direct only.
        for p in list {
            assert!(!p.allows_host("api.teller.io"), "{}", p.id);
        }
        assert!(!simplefin.allows_host("production.plaid.com"));
        let plaid = provider("plaid-direct").unwrap();
        assert!(plaid.available && simplefin.available);
        assert!(plaid.allows_host("sandbox.plaid.com"));
        assert!(plaid.allows_host("production.plaid.com"));
        assert!(!plaid.allows_host("bridge.simplefin.org"));
        assert_eq!(manifest.contributes.panels, ["bank.connect", "bank.setup"]);
        assert_eq!(
            manifest.contributes.commands,
            ["bank.connect-a-bank", "bank.connections"]
        );
        assert!(manifest.permissions.secrets);
        for host in &manifest.permissions.network {
            assert!(
                list.iter().any(|p| p.allows_host(host)),
                "network host {host} belongs to no provider"
            );
        }
        assert!(parse_providers("[plugin]\nid = \"x\"\n").is_err());
    }
}
