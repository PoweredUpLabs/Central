//! `ShellHost`: the shell's side of the plugin [`Host`] (`ENG.EXH.010.201.COR`), and the plugin
//! worker thread (#213 decision 13).
//!
//! The registry in `central-plugin-sdk` checks each plugin's permissions first, so every call
//! here is already allowed. Setting, secret and panel ids arrive qualified as
//! `<plugin-id>/<key>`.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};

use central_plugin_sdk::{
    registry::PluginHost,
    serde_json::{self, json, Value},
    ContributedGrantee, ContributedProperty, ContributedType, Host, HostError, ObjectQuery,
    ObjectSnapshot, RegisteredMcpTool, Seam, SettingValue,
};
use db_core::{
    parse_layout, parse_property_format, register_plugin_types, unregister_plugin_types,
    ContributedPropertySpec, ContributedTypeSpec, GrantAccess, GrantScope, Grantee, GranteeKind,
    ObjectDoc, ObjectType, PropertyValue, QueryCapability, Tier, VaultManager,
};
use installed_surfaces::{open_connector_secret, seal_connector_secret, SealedSecret};
use vault_keys::SecretStore;

use crate::plugins::PluginPrefs;

/// Purpose string for plugin secrets in the vault seal.
const SECRET_PURPOSE: &str = "central.plugin.secret";
/// `surface_key` prefix of the connector object that holds one plugin's sealed secrets.
const SECRET_OBJECT_PREFIX: &str = "plugin.secrets.";
const PERSONAL_SPACE: &str = installed_surfaces::PERSONAL_SPACE;

/// What a plugin asked the UI to do. The shell's listener runs on whatever thread the plugin
/// call ran on; it posts to the Slint loop itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiRequest {
    Refresh(Seam),
    /// Qualified panel id `<plugin-id>/<panel-id>`.
    OpenPanel(String),
}

type Listener = Arc<dyn Fn(UiRequest) + Send + Sync>;

/// An OS secret store plugins' secrets go to instead of the vault.
pub type OsSecretStore = Arc<dyn SecretStore + Send + Sync>;

/// The OS secret store for this platform (plugin secrets, not the vault key). `None` outside
/// the app, so tests never reach the real one.
pub fn os_secret_store() -> Option<OsSecretStore> {
    if !vault_keys::real_profile_in_use() {
        return None;
    }
    #[cfg(windows)]
    {
        return Some(Arc::new(vault_keys::WindowsCredentialStore::new()));
    }
    #[cfg(all(target_os = "linux", not(windows)))]
    {
        return Some(Arc::new(vault_keys::SecretServiceStore::new()));
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        None
    }
}

/// The OS store's name for a plugin secret.
fn os_secret_name(plugin: &str, key: &str) -> String {
    format!("central.plugin.{plugin}.{key}")
}

/// The shell's [`Host`]: vault reads and writes, settings from `plugins.toml`, secrets in the OS
/// secret store (or, where there is none, sealed in the vault), and UI requests passed to a
/// listener.
pub struct ShellHost {
    vault: Mutex<Option<Arc<Mutex<VaultManager>>>>,
    prefs: Arc<Mutex<PluginPrefs>>,
    listener: Mutex<Option<Listener>>,
    secrets: Mutex<Option<OsSecretStore>>,
    /// Keys of plugin properties registered as private (#141): stored in
    /// `private_properties` so core strips them on grantee reads.
    private_keys: Mutex<BTreeSet<String>>,
    /// Those same keys by the plugin and type they belong to, so the plugin that keeps them
    /// can read them back.
    own_private: Mutex<BTreeMap<(String, String), Vec<String>>>,
}

impl ShellHost {
    pub fn new(prefs: Arc<Mutex<PluginPrefs>>) -> Self {
        Self {
            vault: Mutex::new(None),
            prefs,
            listener: Mutex::new(None),
            secrets: Mutex::new(None),
            private_keys: Mutex::new(BTreeSet::new()),
            own_private: Mutex::new(BTreeMap::new()),
        }
    }

    /// Sends plugin secrets to an OS secret store from now on, so none is written into an
    /// object property (#212 decision 5).
    pub fn set_secret_store(&self, store: OsSecretStore) {
        *self.secrets.lock().expect("plugin secret store") = Some(store);
    }

    fn secret_store(&self) -> Option<OsSecretStore> {
        self.secrets.lock().expect("plugin secret store").clone()
    }

    /// Where there is no OS store: seals the secret into the plugin's Connector object.
    fn set_vault_secret(&self, plugin: &str, short: &str, value: &str) -> Result<(), HostError> {
        self.with_vault(|vault| {
            let id = match secret_object(vault, plugin)? {
                Some(doc) => doc.id,
                None => {
                    let doc = vault
                        .create_object(PERSONAL_SPACE, ObjectType::Connector, plugin, None)
                        .map_err(backend)?;
                    vault
                        .set_object_property(
                            &doc.id,
                            "surface_key",
                            "text",
                            &format!("{SECRET_OBJECT_PREFIX}{plugin}"),
                            true,
                        )
                        .map_err(backend)?;
                    doc.id
                }
            };
            // An empty value clears the secret.
            let packed = if value.is_empty() {
                String::new()
            } else {
                seal_connector_secret(vault.public_key_hex(), SECRET_PURPOSE, value)
                    .map_err(backend)?
                    .pack()
            };
            vault
                .set_object_property(&id, &secret_prop(short), "text", &packed, false)
                .map_err(backend)?;
            Ok(())
        })
    }

    /// Connects the open vault. Before this, vault calls fail with `Unsupported`.
    pub fn set_vault(&self, vault: Arc<Mutex<VaultManager>>) {
        *self.vault.lock().expect("plugin vault") = Some(vault);
    }

    /// The connected vault, if any (`EXT.MKT.212.203.DSK` checks a plugin's packs in it).
    pub fn connected_vault(&self) -> Option<Arc<Mutex<VaultManager>>> {
        self.vault.lock().expect("plugin vault").clone()
    }

    pub fn set_listener(&self, listener: impl Fn(UiRequest) + Send + Sync + 'static) {
        *self.listener.lock().expect("plugin listener") = Some(Arc::new(listener));
    }

    fn vault(&self) -> Result<Arc<Mutex<VaultManager>>, HostError> {
        self.vault
            .lock()
            .expect("plugin vault")
            .clone()
            .ok_or(HostError::Unsupported)
    }

    fn is_public(&self, key: &str) -> bool {
        self.private_keys
            .lock()
            .map(|keys| !keys.contains(key))
            .unwrap_or(true)
    }

    /// A plugin reads back the private properties it registered itself, such as the tool
    /// calls Undo needs. Every other private property stays out of its reads.
    fn add_own_private(
        &self,
        vault: &VaultManager,
        plugin_id: &str,
        rows: &mut [ObjectSnapshot],
    ) -> Result<(), HostError> {
        let own = self
            .own_private
            .lock()
            .map(|own| own.clone())
            .unwrap_or_default();
        for row in rows.iter_mut() {
            let Some(keys) = own.get(&(plugin_id.to_string(), row.type_key.clone())) else {
                continue;
            };
            let Some(doc) = vault.get_object(&row.id).map_err(backend)? else {
                continue;
            };
            for key in keys {
                if let Some(value) = doc.private_properties.get(key) {
                    row.properties.insert(key.clone(), property_to_json(value));
                }
            }
        }
        Ok(())
    }

    fn with_vault<T>(
        &self,
        f: impl FnOnce(&VaultManager) -> Result<T, HostError>,
    ) -> Result<T, HostError> {
        let vault = self.vault()?;
        let vault = vault.lock().map_err(|_| backend("vault lock poisoned"))?;
        f(&vault)
    }

    fn notify(&self, request: UiRequest) {
        let listener = self.listener.lock().expect("plugin listener").clone();
        if let Some(listener) = listener {
            listener(request);
        }
    }

    /// Vault-backed settings any plugin may read as `central/<key>`.
    fn central_vault_setting(&self, key: &str) -> Option<SettingValue> {
        match key {
            "account_public_hex" => self
                .with_vault(|vault| Ok(SettingValue::Text(vault.public_key_hex().to_string())))
                .ok(),
            "node_config_toml" => self
                .with_vault(|vault| {
                    let Some(doc) = vault.get_object("account-settings").map_err(backend)? else {
                        return Ok(SettingValue::Text(String::new()));
                    };
                    let toml = doc
                        .public_properties
                        .get("node_config")
                        .and_then(PropertyValue::as_text)
                        .unwrap_or("")
                        .to_string();
                    Ok(SettingValue::Text(toml))
                })
                .ok(),
            _ => None,
        }
    }
}

fn backend(e: impl ToString) -> HostError {
    HostError::Backend(e.to_string())
}

/// Splits `<plugin-id>/<key>`.
fn split(qualified: &str) -> Result<(&str, &str), HostError> {
    qualified
        .split_once('/')
        .ok_or_else(|| HostError::NotFound(qualified.to_string()))
}

fn plugin_grantee_key(plugin_id: &str) -> String {
    format!("plugin:{plugin_id}")
}

fn plugin_capability(vault: &VaultManager, plugin_id: &str) -> Result<QueryCapability, HostError> {
    vault
        .grantee_capability(&plugin_grantee_key(plugin_id))
        .map_err(backend)
}

fn query_with_capability(
    vault: &VaultManager,
    q: &ObjectQuery,
    cap: &QueryCapability,
) -> Result<Vec<ObjectSnapshot>, HostError> {
    let ty = q.type_key.as_deref().map(object_type);
    let spaces = match &q.space_id {
        Some(s) => vec![s.clone()],
        None => vault
            .list_spaces()
            .map_err(backend)?
            .into_iter()
            .map(|s| s.space_id)
            .collect(),
    };
    let mut out = Vec::new();
    for space in spaces {
        let docs = vault
            .query_objects(&space, ty.as_ref(), &[], Some(cap))
            .map_err(backend)?;
        for doc in docs {
            let snap = snapshot(&doc);
            if q.filters
                .iter()
                .all(|(k, v)| snap.properties.get(k) == Some(v))
            {
                out.push(snap);
            }
            if q.limit.is_some_and(|n| out.len() >= n) {
                return Ok(out);
            }
        }
    }
    Ok(out)
}

impl Host for ShellHost {
    fn query(&self, q: &ObjectQuery) -> Result<Vec<ObjectSnapshot>, HostError> {
        self.with_vault(|vault| query_with_capability(vault, q, &QueryCapability::owner()))
    }

    fn query_for_plugin(
        &self,
        plugin_id: &str,
        q: &ObjectQuery,
    ) -> Result<Vec<ObjectSnapshot>, HostError> {
        self.with_vault(|vault| {
            let cap = plugin_capability(vault, plugin_id)?;
            let mut rows = query_with_capability(vault, q, &cap)?;
            self.add_own_private(vault, plugin_id, &mut rows)?;
            Ok(rows)
        })
    }

    fn create_object(
        &self,
        space_id: &str,
        type_key: &str,
        mut props: BTreeMap<String, Value>,
    ) -> Result<String, HostError> {
        self.with_vault(|vault| {
            let title = match props.remove("title") {
                Some(Value::String(t)) => t,
                Some(other) => other.to_string(),
                None => String::new(),
            };
            let doc = vault
                .create_object(space_id, object_type(type_key), &title, None)
                .map_err(backend)?;
            for (key, value) in &props {
                vault
                    .set_property_value(&doc.id, key, value_to_property(value), self.is_public(key))
                    .map_err(backend)?;
            }
            Ok(doc.id)
        })
    }

    fn update_properties(
        &self,
        object_id: &str,
        props: BTreeMap<String, Value>,
    ) -> Result<(), HostError> {
        self.with_vault(|vault| {
            for (key, value) in &props {
                vault
                    .set_property_value(
                        object_id,
                        key,
                        value_to_property(value),
                        self.is_public(key),
                    )
                    .map_err(backend)?;
            }
            Ok(())
        })
    }

    fn move_to_bin(&self, object_id: &str) -> Result<(), HostError> {
        self.with_vault(|vault| {
            vault.move_object_to_bin(object_id).map_err(backend)?;
            Ok(())
        })
    }

    fn object_type(&self, object_id: &str) -> Result<Option<String>, HostError> {
        self.object_type_for_plugin("", object_id)
    }

    fn object_type_for_plugin(
        &self,
        plugin_id: &str,
        object_id: &str,
    ) -> Result<Option<String>, HostError> {
        self.with_vault(|vault| {
            let cap = if plugin_id.is_empty() {
                QueryCapability::owner()
            } else {
                plugin_capability(vault, plugin_id)?
            };
            Ok(vault
                .get_object_with_capability(object_id, &cap)
                .map_err(backend)?
                .map(|d| d.object_type.canonical_name().to_string()))
        })
    }

    fn setting(&self, key: &str) -> Option<SettingValue> {
        let (plugin, subkey) = split(key).ok()?;
        if plugin == "central" {
            return self.central_vault_setting(subkey);
        }
        self.prefs
            .lock()
            .expect("plugin prefs")
            .setting(plugin, subkey)
            .cloned()
    }

    fn secret(&self, key: &str) -> Result<Option<String>, HostError> {
        let (plugin, key) = split(key)?;
        if let Some(store) = self.secret_store() {
            return store
                .get(&os_secret_name(plugin, key))
                .map_err(backend)?
                .map(|bytes| String::from_utf8(bytes).map_err(backend))
                .transpose();
        }
        self.with_vault(|vault| {
            let Some(doc) = secret_object(vault, plugin)? else {
                return Ok(None);
            };
            let Some(packed) = doc
                .private_properties
                .get(&secret_prop(key))
                .and_then(PropertyValue::as_text)
            else {
                return Ok(None);
            };
            let sealed = SealedSecret::unpack(packed).map_err(backend)?;
            open_connector_secret(vault.public_key_hex(), SECRET_PURPOSE, &sealed)
                .map(Some)
                .map_err(backend)
        })
    }

    fn set_secret(&self, key: &str, value: &str) -> Result<(), HostError> {
        let (plugin, short) = split(key)?;
        if let Some(store) = self.secret_store() {
            let name = os_secret_name(plugin, short);
            if value.is_empty() {
                store.delete(&name).map_err(backend)?;
            } else {
                store.put(&name, value.as_bytes()).map_err(backend)?;
            }
        } else {
            self.set_vault_secret(plugin, short, value)?;
        }
        self.prefs.lock().expect("plugin prefs").set_setting(
            plugin,
            short,
            SettingValue::Secret {
                set: !value.is_empty(),
            },
        );
        Ok(())
    }

    fn refresh(&self, seam: Seam) {
        self.notify(UiRequest::Refresh(seam));
    }

    fn open_panel(&self, panel_id: &str) {
        self.notify(UiRequest::OpenPanel(panel_id.to_string()));
    }

    // The registry answers MCP calls itself; they never reach the shell.
    fn mcp_catalog(&self) -> Result<Vec<RegisteredMcpTool>, HostError> {
        Err(HostError::Unsupported)
    }

    fn call_mcp(&self, _qualified: &str, _args: Value) -> Result<Value, HostError> {
        Err(HostError::Unsupported)
    }

    fn ensure_contributed_grantee_for_plugin(
        &self,
        plugin_id: &str,
        contributed: ContributedGrantee,
    ) -> Result<(), HostError> {
        self.with_vault(|vault| {
            let tier = Tier::parse(&contributed.tier)
                .ok_or_else(|| backend(format!("unknown grantee tier `{}`", contributed.tier)))?;
            let grantee = Grantee {
                key: contributed.key.clone(),
                kind: GranteeKind::Ai,
                label: contributed.label,
                tier: Some(tier),
            };
            let source = format!("plugin:{plugin_id}/grantee:{}", contributed.key);
            let spaces = vault.list_spaces().map_err(backend)?;
            for space in spaces {
                let space_id = space.space_id;
                let already = vault
                    .list_access_grants(Some(&grantee.key))
                    .map_err(backend)?
                    .into_iter()
                    .any(|g| {
                        g.is_active()
                            && matches!(
                                &g.scope,
                                GrantScope::Space { space_id: sid } if sid == &space_id
                            )
                    });
                if already {
                    continue;
                }
                vault
                    .grant_access_with_source(
                        &grantee,
                        &GrantScope::Space {
                            space_id: space_id.clone(),
                        },
                        GrantAccess::Read,
                        Some(&source),
                    )
                    .map_err(backend)?;
            }
            Ok(())
        })
    }

    fn contributed_grantee_enabled(&self, key: &str) -> Result<bool, HostError> {
        self.with_vault(|vault| {
            Ok(vault
                .list_access_grants(Some(key))
                .map_err(backend)?
                .into_iter()
                .any(|g| g.is_active()))
        })
    }

    fn register_types(
        &self,
        plugin_id: &str,
        types: &[ContributedType],
        properties: &[ContributedProperty],
    ) -> Result<(), HostError> {
        if let Ok(mut keys) = self.private_keys.lock() {
            keys.extend(
                properties
                    .iter()
                    .filter(|p| p.private)
                    .map(|p| p.key.clone()),
            );
        }
        if let Ok(mut own) = self.own_private.lock() {
            for ty in types {
                let keys: Vec<String> = properties
                    .iter()
                    .filter(|p| p.private && ty.property_keys.contains(&p.key))
                    .map(|p| p.key.clone())
                    .collect();
                if !keys.is_empty() {
                    own.insert((plugin_id.to_string(), ty.key.clone()), keys);
                }
            }
        }
        self.with_vault(|vault| {
            let types: Vec<ContributedTypeSpec> = types
                .iter()
                .map(|ty| ContributedTypeSpec {
                    key: ty.key.clone(),
                    name: ty.name.clone(),
                    plural: ty.plural.clone(),
                    icon: ty.icon.clone(),
                    layout: parse_layout(&ty.layout),
                    property_keys: ty.property_keys.clone(),
                })
                .collect();
            let properties: Vec<ContributedPropertySpec> = properties
                .iter()
                .map(|prop| {
                    let type_keys: Vec<String> = types
                        .iter()
                        .filter(|t| t.property_keys.iter().any(|k| k == &prop.key))
                        .map(|t| t.key.clone())
                        .collect();
                    ContributedPropertySpec {
                        key: prop.key.clone(),
                        name: prop.name.clone(),
                        format: parse_property_format(&prop.format),
                        options: prop.options.clone(),
                        type_keys,
                    }
                })
                .collect();
            register_plugin_types(vault, plugin_id, &types, &properties).map_err(backend)
        })
    }

    fn unregister_types(&self, plugin_id: &str, type_keys: &[String]) -> Result<(), HostError> {
        self.with_vault(|vault| {
            unregister_plugin_types(vault, plugin_id, type_keys).map_err(backend)
        })
    }
}

fn secret_prop(key: &str) -> String {
    format!("secret.{key}")
}

fn secret_object(vault: &VaultManager, plugin: &str) -> Result<Option<ObjectDoc>, HostError> {
    let surface = format!("{SECRET_OBJECT_PREFIX}{plugin}");
    let docs = vault
        .query_objects(
            PERSONAL_SPACE,
            Some(&ObjectType::Connector),
            &[],
            Some(&QueryCapability::owner()),
        )
        .map_err(backend)?;
    Ok(docs.into_iter().find(|d| {
        d.public_properties
            .get("surface_key")
            .and_then(PropertyValue::as_text)
            == Some(surface.as_str())
    }))
}

fn object_type(key: &str) -> ObjectType {
    ObjectType::from_canonical_name(key).unwrap_or_else(|| ObjectType::Custom(key.to_string()))
}

/// Public properties only: plugins never see private ones but their own (`add_own_private`).
fn snapshot(doc: &ObjectDoc) -> ObjectSnapshot {
    let mut snap = ObjectSnapshot::new(
        doc.id.clone(),
        doc.space_id.clone(),
        doc.object_type.canonical_name(),
        doc.title(),
    );
    snap.properties = doc
        .public_properties
        .iter()
        .map(|(k, v)| (k.clone(), property_to_json(v)))
        .collect();
    snap
}

// Same mapping as `local-api/src/routes.rs`.
fn property_to_json(value: &PropertyValue) -> Value {
    match value {
        PropertyValue::Text(t)
        | PropertyValue::Select(t)
        | PropertyValue::Url(t)
        | PropertyValue::Email(t)
        | PropertyValue::Phone(t)
        | PropertyValue::Object(t) => json!(t),
        PropertyValue::Number(n) => json!(n),
        PropertyValue::Boolean(b) => json!(b),
        PropertyValue::DateTime(d) => json!(d),
        PropertyValue::MultiSelect(items)
        | PropertyValue::Objects(items)
        | PropertyValue::Files(items) => json!(items),
        PropertyValue::CidAttachment(cid) => json!(cid.to_string()),
        PropertyValue::MultiValueConflict(items) => {
            json!(items.iter().map(property_to_json).collect::<Vec<_>>())
        }
    }
}

fn value_to_property(value: &Value) -> PropertyValue {
    match value {
        Value::Bool(b) => PropertyValue::Boolean(*b),
        Value::Number(n) => PropertyValue::Number(n.as_f64().unwrap_or(0.0)),
        Value::String(s) => PropertyValue::Text(s.clone()),
        // Any other list, such as a run's tool calls, is kept whole as JSON text below.
        Value::Array(items) if items.iter().all(Value::is_string) => PropertyValue::MultiSelect(
            items
                .iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect(),
        ),
        other => PropertyValue::Text(serde_json::to_string(other).unwrap_or_default()),
    }
}

type Job = Box<dyn FnOnce(&PluginHost) + Send>;

/// One background thread that runs every plugin call, so a slow plugin never freezes the
/// window. Results go back to the UI with `slint::invoke_from_event_loop`.
#[derive(Clone)]
pub struct PluginWorker {
    tx: mpsc::Sender<Job>,
}

impl PluginWorker {
    pub fn spawn(host: PluginHost) -> Self {
        let (tx, rx) = mpsc::channel::<Job>();
        std::thread::Builder::new()
            .name("central-plugins".into())
            .spawn(move || {
                for job in rx {
                    job(&host);
                }
            })
            .expect("spawn plugin worker");
        Self { tx }
    }

    /// Runs `job` on the worker thread.
    pub fn run(&self, job: impl FnOnce(&PluginHost) + Send + 'static) {
        let _ = self.tx.send(Box::new(job));
    }

    /// Runs `job` on the worker thread, then `then` with its result on the Slint UI thread.
    pub fn run_then<T: Send + 'static>(
        &self,
        job: impl FnOnce(&PluginHost) -> T + Send + 'static,
        then: impl FnOnce(T) + Send + 'static,
    ) {
        self.run(move |host| {
            let out = job(host);
            let _ = slint::invoke_from_event_loop(move || then(out));
        });
    }
}
