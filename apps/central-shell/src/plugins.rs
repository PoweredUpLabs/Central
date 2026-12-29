//! First-party plugin list and the shell's plugin registry (`ENG.EXH.010.201.COR`,
//! `DEV.OPS.080.101.BLD`).
//!
//! Each first-party plugin is one crate under `plugins/`, one Cargo feature `plugin-<name>` and
//! one line in [`first_party`]. Which plugins are installed, and their settings, live in
//! `<config>/plugins.toml` (device prefs, never the vault). Secrets are sealed in the vault by
//! [`ShellHost`].

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use central_plugin_sdk::registry::{PluginHost, UseError};
use central_plugin_sdk::{semver::Version, Plugin, SettingValue, TierProof, SDK_VERSION};
use db_core::{GrantAccess, GrantScope, Grantee, GranteeKind, VaultManager};
use serde::{Deserialize, Serialize};

use crate::plugin_host::{os_secret_store, OsSecretStore, PluginWorker, ShellHost, UiRequest};

/// Every first-party plugin built into this binary.
#[allow(unused_mut)]
pub fn first_party() -> Vec<Box<dyn Plugin>> {
    let mut out: Vec<Box<dyn Plugin>> = Vec::new();
    #[cfg(feature = "plugin-hello")]
    out.push(central_plugin_hello::central_plugin());
    #[cfg(feature = "plugin-finance")]
    out.push(central_plugin_finance::central_plugin());
    #[cfg(feature = "plugin-ai")]
    out.push(central_plugin_ai::central_plugin());
    out
}

/// `<config>/plugins.toml`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PluginPrefs {
    /// Plugin id → installed.
    pub installed: BTreeMap<String, bool>,
    /// Plugin id → setting key → value. Secrets only record whether they are set.
    pub settings: BTreeMap<String, BTreeMap<String, SettingValue>>,
}

impl PluginPrefs {
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|body| toml::from_str(&body).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let body = toml::to_string_pretty(self)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        std::fs::write(path, body)
    }

    pub fn is_installed(&self, id: &str) -> bool {
        self.installed.get(id).copied().unwrap_or(false)
    }

    pub fn setting(&self, plugin: &str, key: &str) -> Option<&SettingValue> {
        self.settings.get(plugin)?.get(key)
    }

    pub fn set_setting(&mut self, plugin: &str, key: &str, value: SettingValue) {
        self.settings
            .entry(plugin.to_string())
            .or_default()
            .insert(key.to_string(), value);
    }
}

/// `plugins.toml` under a config directory.
pub fn prefs_path(config_dir: &Path) -> PathBuf {
    config_dir.join("plugins.toml")
}

/// The registry, its backend, saved state and worker, as the shell uses them.
pub struct PluginRuntime {
    host: PluginHost,
    backend: Arc<ShellHost>,
    prefs: Arc<Mutex<PluginPrefs>>,
    prefs_path: PathBuf,
    worker: OnceLock<PluginWorker>,
}

impl PluginRuntime {
    /// Registers `plugins` as first-party builds and re-activates the ones `plugins.toml` marks
    /// installed. A plugin that fails to register or activate is logged and skipped.
    pub fn start(config_dir: &Path, plugins: Vec<Box<dyn Plugin>>) -> Self {
        Self::start_with(config_dir, plugins, None)
    }

    /// Like [`Self::start`], with plugin secrets in `secrets` (an OS secret store) instead of
    /// the vault seal.
    pub fn start_with(
        config_dir: &Path,
        plugins: Vec<Box<dyn Plugin>>,
        secrets: Option<OsSecretStore>,
    ) -> Self {
        let prefs_path = prefs_path(config_dir);
        let prefs = Arc::new(Mutex::new(PluginPrefs::load(&prefs_path)));
        let backend = Arc::new(ShellHost::new(prefs.clone()));
        if let Some(store) = secrets {
            backend.set_secret_store(store);
        }
        let sdk = Version::parse(SDK_VERSION).expect("SDK version is SemVer");
        let host = PluginHost::new(sdk);
        host.set_backend(backend.clone());
        for plugin in plugins {
            let id = plugin.manifest().plugin.id.clone();
            if let Err(e) = host.register(plugin, TierProof::FirstPartyBuild) {
                tracing::warn!("plugin {id} not registered: {e}");
            }
        }
        let installed: Vec<String> = prefs
            .lock()
            .expect("plugin prefs")
            .installed
            .iter()
            .filter(|(_, on)| **on)
            .map(|(id, _)| id.clone())
            .collect();
        for id in &installed {
            if let Err(e) = host.install(id) {
                tracing::warn!("plugin {id} not started: {e}");
            } else {
                bind_ai_voice_host(&host, id);
            }
        }
        Self {
            host,
            backend,
            prefs,
            prefs_path,
            worker: OnceLock::new(),
        }
    }

    pub fn host(&self) -> &PluginHost {
        &self.host
    }

    pub fn backend(&self) -> &Arc<ShellHost> {
        &self.backend
    }

    pub fn prefs(&self) -> PluginPrefs {
        self.prefs.lock().expect("plugin prefs").clone()
    }

    /// The plugin worker thread, started on first use.
    pub fn worker(&self) -> &PluginWorker {
        self.worker
            .get_or_init(|| PluginWorker::spawn(self.host.clone()))
    }

    pub fn connect_vault(&self, vault: Arc<Mutex<VaultManager>>) {
        self.backend.set_vault(vault);
        let installed: Vec<String> = self
            .prefs
            .lock()
            .expect("plugin prefs")
            .installed
            .iter()
            .filter(|(_, on)| **on)
            .map(|(id, _)| id.clone())
            .collect();
        for id in installed {
            if let Err(e) = self.sync_plugin_grants(&id, true) {
                tracing::warn!("plugin {id} grants not synced: {e}");
            }
            if let Err(e) = self.host.refresh_type_registration(&id) {
                tracing::warn!("plugin {id} types not synced: {e}");
            }
        }
    }

    pub fn on_ui_request(&self, listener: impl Fn(UiRequest) + Send + Sync + 'static) {
        self.backend.set_listener(listener);
    }

    pub fn install(&self, id: &str) -> Result<(), UseError> {
        self.host.install(id)?;
        bind_ai_voice_host(&self.host, id);
        self.sync_plugin_grants(id, true)?;
        self.set_installed(id, true);
        Ok(())
    }

    pub fn uninstall(&self, id: &str) -> Result<(), UseError> {
        self.host.uninstall(id)?;
        self.sync_plugin_grants(id, false)?;
        self.set_installed(id, false);
        Ok(())
    }

    /// Registers the plugin grantee and type-wide read grants from `[permissions] read_types`.
    fn sync_plugin_grants(&self, plugin_id: &str, install: bool) -> Result<(), UseError> {
        let vault = self.backend.connected_vault().ok_or_else(|| {
            UseError::Plugin(central_plugin_sdk::PluginError::msg("vault not open"))
        })?;
        let manifest = self
            .host
            .manifest(plugin_id)
            .ok_or_else(|| UseError::UnknownPlugin(plugin_id.to_string()))?;
        let grantee_key = format!("plugin:{plugin_id}");
        let mut vault = vault
            .lock()
            .map_err(|_| UseError::Plugin(central_plugin_sdk::PluginError::msg("vault lock")))?;
        let _ = vault.revoke_grantee(&grantee_key);
        if !install {
            return Ok(());
        }
        let grantee = Grantee {
            key: grantee_key.clone(),
            kind: GranteeKind::Plugin,
            label: manifest.plugin.name.clone(),
            tier: None,
        };
        for type_key in &manifest.permissions.read_types {
            for space in vault.list_spaces().map_err(vault_err)? {
                vault
                    .grant_access(
                        &grantee,
                        &GrantScope::Type {
                            space_id: Some(space.space_id.clone()),
                            type_key: type_key.clone(),
                        },
                        GrantAccess::Read,
                    )
                    .map_err(vault_err)?;
            }
        }
        Ok(())
    }

    /// Stores a non-secret setting, saves `plugins.toml`, then tells the plugin.
    pub fn set_setting(
        &self,
        plugin_id: &str,
        page_id: &str,
        key: &str,
        value: SettingValue,
    ) -> Result<(), UseError> {
        if matches!(value, SettingValue::Secret { .. }) {
            return Err(UseError::Plugin(central_plugin_sdk::PluginError::msg(
                "use set_secret_setting for secrets",
            )));
        }
        self.host.settings_page(plugin_id, page_id)?;
        {
            let mut prefs = self.prefs.lock().expect("plugin prefs");
            prefs.set_setting(plugin_id, key, value.clone());
        }
        self.save();
        self.host.setting_changed(plugin_id, page_id, key, value)
    }

    /// Seals a secret setting in the vault (empty clears it), saves `plugins.toml`, then tells the
    /// plugin. The plugin gets `Secret { set }`, never the value.
    pub fn set_secret_setting(
        &self,
        plugin_id: &str,
        page_id: &str,
        key: &str,
        plaintext: &str,
    ) -> Result<(), UseError> {
        use central_plugin_sdk::Host;
        self.host.settings_page(plugin_id, page_id)?;
        self.backend
            .set_secret(&format!("{plugin_id}/{key}"), plaintext)
            .map_err(central_plugin_sdk::PluginError::from)?;
        self.save();
        self.host.setting_changed(
            plugin_id,
            page_id,
            key,
            SettingValue::Secret {
                set: !plaintext.is_empty(),
            },
        )
    }

    fn set_installed(&self, id: &str, on: bool) {
        self.prefs
            .lock()
            .expect("plugin prefs")
            .installed
            .insert(id.to_string(), on);
        self.save();
    }

    fn save(&self) {
        let prefs = self.prefs();
        if let Err(e) = prefs.save(&self.prefs_path) {
            tracing::warn!("could not save {}: {e}", self.prefs_path.display());
        }
    }
}

fn vault_err(e: db_core::VaultError) -> UseError {
    UseError::Plugin(central_plugin_sdk::PluginError::msg(e.to_string()))
}

#[cfg(feature = "plugin-ai")]
fn bind_ai_voice_host(host: &PluginHost, plugin_id: &str) {
    if plugin_id == "central-plugin-ai" {
        central_plugin_ai::voice::app::host_ctx::bind_plugin_host(Arc::new(host.clone()));
    }
}

#[cfg(not(feature = "plugin-ai"))]
fn bind_ai_voice_host(_host: &PluginHost, _plugin_id: &str) {}

static RUNTIME: OnceLock<PluginRuntime> = OnceLock::new();

/// The app's plugin runtime, started on first use with the first-party plugins and the
/// config directory from `XDG_CONFIG_HOME`. Outside the app (tests), the config directory is an
/// empty temporary one.
pub fn runtime() -> &'static PluginRuntime {
    RUNTIME.get_or_init(|| {
        let config = if vault_keys::real_profile_in_use() {
            crate::app_dirs(&|key| std::env::var(key).ok()).config
        } else {
            vault_keys::isolated_profile_dir().join("config")
        };
        PluginRuntime::start_with(&config, first_party(), os_secret_store())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use central_plugin_sdk::{Host, ObjectQuery};
    use db_core::QueryCapability;

    fn hello() -> Vec<Box<dyn Plugin>> {
        vec![central_plugin_hello::central_plugin()]
    }

    const HELLO: &str = "central-plugin-hello";

    /// `CNTRL-B-009`: a test never gets the person's own plugin settings or secrets.
    #[test]
    fn cntrl_b_009_runtime_is_isolated_outside_the_app() {
        assert!(os_secret_store().is_none());
        let isolated = vault_keys::isolated_profile_dir();
        assert!(isolated.starts_with(std::env::temp_dir()));
        assert!(runtime().prefs_path.starts_with(&isolated));
    }

    #[test]
    fn install_and_settings_survive_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        // Install and uninstall sync plugin grants, which needs an open vault.
        let vault = Arc::new(Mutex::new(
            VaultManager::init_or_load(&dir.path().join("vault")).unwrap(),
        ));
        let rt = PluginRuntime::start(dir.path(), hello());
        rt.connect_vault(vault.clone());
        let entry = &rt.host().catalog()[0];
        assert_eq!(entry.id, HELLO);
        assert_eq!(entry.tier.key(), "central-verified");
        assert!(!entry.installed);

        rt.install(HELLO).unwrap();
        rt.set_setting(
            HELLO,
            central_plugin_hello::SETTINGS,
            central_plugin_hello::GREETING,
            SettingValue::Text("Howdy".into()),
        )
        .unwrap();
        let body = std::fs::read_to_string(prefs_path(dir.path())).unwrap();
        assert!(body.contains("[installed]"), "{body}");
        assert!(body.contains("Howdy"), "{body}");

        let again = PluginRuntime::start(dir.path(), hello());
        again.connect_vault(vault.clone());
        assert!(again.host().is_installed(HELLO));
        let out = again
            .host()
            .call_mcp("hello_greet", serde_json::json!({ "name": "Pat" }))
            .unwrap();
        assert_eq!(out["text"], "Howdy, Pat!");

        again.uninstall(HELLO).unwrap();
        let third = PluginRuntime::start(dir.path(), hello());
        assert!(!third.host().is_installed(HELLO));
    }

    #[test]
    fn shell_host_reads_vault_and_seals_secrets() {
        let dir = tempfile::tempdir().unwrap();
        let vault = Arc::new(Mutex::new(
            VaultManager::init_or_load(&dir.path().join("vault")).unwrap(),
        ));
        let rt = PluginRuntime::start(&dir.path().join("config"), hello());
        rt.connect_vault(vault.clone());
        rt.install(HELLO).unwrap();

        // The hello plugin may read notes only.
        let notes = rt
            .host()
            .host_for(HELLO)
            .query(&ObjectQuery::of_type("note"))
            .unwrap();
        let all = rt.backend().query(&ObjectQuery::of_type("note")).unwrap();
        assert_eq!(notes.len(), all.len());
        assert!(rt
            .host()
            .host_for(HELLO)
            .query(&ObjectQuery::of_type("task"))
            .unwrap()
            .is_empty());

        rt.set_secret_setting(HELLO, central_plugin_hello::SETTINGS, "token", "s3cret")
            .unwrap();
        assert_eq!(
            rt.backend()
                .secret(&format!("{HELLO}/token"))
                .unwrap()
                .as_deref(),
            Some("s3cret")
        );
        // Hello has `secrets = false`, so it can't read it back.
        assert!(rt.host().host_for(HELLO).secret("token").is_err());
        assert_eq!(
            rt.prefs().setting(HELLO, "token"),
            Some(&SettingValue::Secret { set: true })
        );
        let body = std::fs::read_to_string(prefs_path(&dir.path().join("config"))).unwrap();
        assert!(!body.contains("s3cret"), "{body}");
    }

    #[test]
    fn os_secret_store_keeps_plugin_secrets_out_of_the_vault() {
        let dir = tempfile::tempdir().unwrap();
        let vault = Arc::new(Mutex::new(
            VaultManager::init_or_load(&dir.path().join("vault")).unwrap(),
        ));
        let store = Arc::new(vault_keys::MemoryStore::new());
        let rt =
            PluginRuntime::start_with(&dir.path().join("config"), hello(), Some(store.clone()));
        rt.connect_vault(vault.clone());
        let key = format!("{HELLO}/token");
        rt.backend().set_secret(&key, "s3cret-os").unwrap();
        assert_eq!(
            rt.backend().secret(&key).unwrap().as_deref(),
            Some("s3cret-os")
        );
        let name = format!("central.plugin.{HELLO}.token");
        assert_eq!(
            vault_keys::SecretStore::get(store.as_ref(), &name).unwrap(),
            Some(b"s3cret-os".to_vec())
        );
        // Nothing went into the vault: no secrets object exists.
        let v = vault.lock().unwrap();
        for space in v.list_spaces().unwrap() {
            let docs = v
                .query_objects(&space.space_id, None, &[], Some(&QueryCapability::owner()))
                .unwrap();
            assert!(
                docs.iter().all(|d| d.title() != HELLO),
                "secret object made"
            );
        }
        drop(v);
        // An empty value deletes it from the store.
        rt.backend().set_secret(&key, "").unwrap();
        assert_eq!(rt.backend().secret(&key).unwrap(), None);
    }
}
