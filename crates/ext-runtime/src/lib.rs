use db_core::types::{
    Blake3Hash, ExtensionCapabilityManifest, ObjectDoc, ObjectType, PackManifest, PropertyValue,
    SpaceId, Visibility,
};
use hw_media_automation::{execute_media_command, MediaDaemonAck, MediaDaemonCommand};
use hw_solana_nfc::{NfcVerifyError, Ntag424TapAttestation};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;
use wasmtime::{Caller, Engine, Linker, Module, Store};

#[derive(Debug, Error)]
pub enum ExtensionHostError {
    #[error("wasmtime execution error: {0}")]
    Wasmtime(#[from] wasmtime::Error),
    #[error("extension '{extension_id}' is not installed")]
    ExtensionNotInstalled { extension_id: String },
    #[error("capability violation: extension '{extension_id}' attempted unauthorized read of object type '{object_type}'")]
    UnauthorizedReadType {
        extension_id: String,
        object_type: String,
    },
    #[error("capability violation: extension '{extension_id}' attempted unauthorized emit of object type '{object_type}'")]
    UnauthorizedEmitType {
        extension_id: String,
        object_type: String,
    },
    #[error("capability violation: extension '{extension_id}' attempted unauthorized network access to '{domain}'")]
    UnauthorizedDomain {
        extension_id: String,
        domain: String,
    },
    #[error("pack CID mismatch: expected {expected}, computed {actual}")]
    PackCidMismatch {
        expected: Blake3Hash,
        actual: Blake3Hash,
    },
    #[error("NFC hardware daemon verification error: {0}")]
    NfcDaemon(#[from] NfcVerifyError),
}

/// Numeric ABI codes used across the Host/Guest `.wasm` boundary for `ObjectType` checks.
pub fn abi_code_to_object_type(code: i32) -> ObjectType {
    match code {
        1 => ObjectType::Profile,
        2 => ObjectType::Task,
        3 => ObjectType::Note,
        4 => ObjectType::Project,
        5 => ObjectType::TimeBlock,
        6 => ObjectType::MediaFile,
        7 => ObjectType::Transaction,
        8 => ObjectType::Invoice,
        9 => ObjectType::Receipt,
        10 => ObjectType::User,
        11 => ObjectType::EventTicket,
        12 => ObjectType::ShowLog,
        13 => ObjectType::VotingTopic,
        _ => ObjectType::Custom(format!("abi_type_{code}")),
    }
}

pub fn object_type_to_abi_code(object_type: &ObjectType) -> i32 {
    match object_type {
        ObjectType::Profile => 1,
        ObjectType::Task => 2,
        ObjectType::Note => 3,
        ObjectType::Project => 4,
        ObjectType::TimeBlock => 5,
        ObjectType::MediaFile => 6,
        ObjectType::Transaction => 7,
        ObjectType::Invoice => 8,
        ObjectType::Receipt => 9,
        ObjectType::User => 10,
        ObjectType::EventTicket => 11,
        ObjectType::ShowLog => 12,
        ObjectType::VotingTopic => 13,
        _ => 99,
    }
}

// ============================================================================
// 1. Wasmtime Plugin Sandbox with UCAN/Pack Capability Enforcement
// ============================================================================

#[derive(Debug, Clone)]
pub struct SandboxHostState {
    pub space_id: SpaceId,
    pub manifest: ExtensionCapabilityManifest,
    pub emitted_objects: Vec<ObjectDoc>,
    pub audit_violations: Vec<String>,
}

pub struct WasmExtensionSandbox {
    engine: Engine,
    modules: HashMap<String, (ExtensionCapabilityManifest, Module)>,
}

impl Default for WasmExtensionSandbox {
    fn default() -> Self {
        Self::new()
    }
}

impl WasmExtensionSandbox {
    pub fn new() -> Self {
        let engine = Engine::default();
        Self {
            engine,
            modules: HashMap::new(),
        }
    }

    pub fn install_wasm_extension(
        &mut self,
        manifest: ExtensionCapabilityManifest,
        wasm_or_wat_bytes: &[u8],
    ) -> Result<(), ExtensionHostError> {
        let module = Module::new(&self.engine, wasm_or_wat_bytes)?;
        self.modules
            .insert(manifest.extension_id.clone(), (manifest, module));
        Ok(())
    }

    pub fn uninstall_wasm_extension(&mut self, extension_id: &str) -> bool {
        self.modules.remove(extension_id).is_some()
    }

    pub fn is_installed(&self, extension_id: &str) -> bool {
        self.modules.contains_key(extension_id)
    }

    /// Invokes `calculate_ledger_balance(debit_cents, credit_cents)` inside the `.wasm` guest.
    pub fn invoke_ledger_calculator(
        &self,
        extension_id: &str,
        space_id: &str,
        debit_cents: i64,
        credit_cents: i64,
    ) -> Result<(i64, SandboxHostState), ExtensionHostError> {
        let (manifest, module) = self.modules.get(extension_id).ok_or_else(|| {
            ExtensionHostError::ExtensionNotInstalled {
                extension_id: extension_id.to_string(),
            }
        })?;

        let (mut store, linker) = self.build_sandboxed_store(space_id, manifest.clone())?;
        let instance = linker.instantiate(&mut store, module)?;
        let func =
            instance.get_typed_func::<(i64, i64), i64>(&mut store, "calculate_ledger_balance")?;
        let net = func.call(&mut store, (debit_cents, credit_cents))?;

        Ok((net, store.into_data()))
    }

    /// Invokes `try_read_object(type_code)` inside the `.wasm` guest, enforcing `allowed_read_types`.
    pub fn invoke_guest_read_check(
        &self,
        extension_id: &str,
        space_id: &str,
        target_type: &ObjectType,
    ) -> Result<(), ExtensionHostError> {
        let (manifest, module) = self.modules.get(extension_id).ok_or_else(|| {
            ExtensionHostError::ExtensionNotInstalled {
                extension_id: extension_id.to_string(),
            }
        })?;

        let (mut store, linker) = self.build_sandboxed_store(space_id, manifest.clone())?;
        let instance = linker.instantiate(&mut store, module)?;
        let func = instance.get_typed_func::<i32, i32>(&mut store, "try_read_object")?;
        let code = object_type_to_abi_code(target_type);
        let status = func.call(&mut store, code)?;

        if status < 0 {
            return Err(ExtensionHostError::UnauthorizedReadType {
                extension_id: extension_id.to_string(),
                object_type: target_type.canonical_name().to_string(),
            });
        }
        Ok(())
    }

    /// Invokes `try_emit_object(type_code, amount_cents)` inside the `.wasm` guest, enforcing `allowed_emit_types`.
    pub fn invoke_guest_emit_object(
        &self,
        extension_id: &str,
        space_id: &str,
        target_type: &ObjectType,
        amount_cents: i64,
    ) -> Result<Vec<ObjectDoc>, ExtensionHostError> {
        let (manifest, module) = self.modules.get(extension_id).ok_or_else(|| {
            ExtensionHostError::ExtensionNotInstalled {
                extension_id: extension_id.to_string(),
            }
        })?;

        let (mut store, linker) = self.build_sandboxed_store(space_id, manifest.clone())?;
        let instance = linker.instantiate(&mut store, module)?;
        let func = instance.get_typed_func::<(i32, i64), i32>(&mut store, "try_emit_object")?;
        let code = object_type_to_abi_code(target_type);
        let status = func.call(&mut store, (code, amount_cents))?;

        if status < 0 {
            return Err(ExtensionHostError::UnauthorizedEmitType {
                extension_id: extension_id.to_string(),
                object_type: target_type.canonical_name().to_string(),
            });
        }
        Ok(store.into_data().emitted_objects)
    }

    fn build_sandboxed_store(
        &self,
        space_id: &str,
        manifest: ExtensionCapabilityManifest,
    ) -> Result<(Store<SandboxHostState>, Linker<SandboxHostState>), ExtensionHostError> {
        let state = SandboxHostState {
            space_id: space_id.to_string(),
            manifest,
            emitted_objects: Vec::new(),
            audit_violations: Vec::new(),
        };
        let store = Store::new(&self.engine, state);
        let mut linker = Linker::new(&self.engine);

        // Host ABI: `central_host::host_read_object_type(type_code: i32) -> i32`
        linker.func_wrap(
            "central_host",
            "host_read_object_type",
            |mut caller: Caller<'_, SandboxHostState>, type_code: i32| -> i32 {
                let requested_type = abi_code_to_object_type(type_code);
                let allowed = caller
                    .data()
                    .manifest
                    .allowed_read_types
                    .contains(&requested_type);
                if allowed {
                    1
                } else {
                    let msg = format!(
                        "denied read of {} by {}",
                        requested_type.canonical_name(),
                        caller.data().manifest.extension_id
                    );
                    caller.data_mut().audit_violations.push(msg);
                    -1
                }
            },
        )?;

        // Host ABI: `central_host::host_emit_object_type(type_code: i32, amount_cents: i64) -> i32`
        linker.func_wrap(
            "central_host",
            "host_emit_object_type",
            |mut caller: Caller<'_, SandboxHostState>, type_code: i32, amount_cents: i64| -> i32 {
                let emit_type = abi_code_to_object_type(type_code);
                let allowed = caller
                    .data()
                    .manifest
                    .allowed_emit_types
                    .contains(&emit_type);
                if !allowed {
                    let msg = format!(
                        "denied emit of {} by {}",
                        emit_type.canonical_name(),
                        caller.data().manifest.extension_id
                    );
                    caller.data_mut().audit_violations.push(msg);
                    return -1;
                }

                let space_id = caller.data().space_id.clone();
                let ext_id = caller.data().manifest.extension_id.clone();
                let mut doc = ObjectDoc::new(
                    format!(
                        "wasm-emitted-{ext_id}-{}",
                        caller.data().emitted_objects.len() + 1
                    ),
                    space_id,
                    emit_type,
                    Visibility::Private,
                );
                doc.public_properties.insert(
                    "amount_cents".to_string(),
                    PropertyValue::Number(amount_cents as f64),
                );
                caller.data_mut().emitted_objects.push(doc);
                1
            },
        )?;

        Ok((store, linker))
    }
}

/// Returns the WAT source for the first-party test/calculator ledger `.wasm` plugin.
pub const LEDGER_CALCULATOR_WAT: &str = r#"
(module
  (import "central_host" "host_read_object_type" (func $host_read (param i32) (result i32)))
  (import "central_host" "host_emit_object_type" (func $host_emit (param i32 i64) (result i32)))

  (func (export "calculate_ledger_balance") (param $debit i64) (param $credit i64) (result i64)
    local.get $debit
    local.get $credit
    i64.sub
  )

  (func (export "try_read_object") (param $type_code i32) (result i32)
    local.get $type_code
    call $host_read
  )

  (func (export "try_emit_object") (param $type_code i32) (param $amount i64) (result i32)
    local.get $type_code
    local.get $amount
    call $host_emit
  )
)
"#;

// ============================================================================
// 2. Local IPC Supervisor for Hardware & Media Daemons
// ============================================================================

#[derive(Default)]
pub struct LocalIpcSupervisor {
    nfc_daemon_online: bool,
    media_daemon_online: bool,
}

impl LocalIpcSupervisor {
    pub fn new() -> Self {
        Self {
            nfc_daemon_online: true,
            media_daemon_online: true,
        }
    }

    pub fn verify_ntag424_hardware_tap(
        &self,
        attestation: &Ntag424TapAttestation,
        required_role: Option<&str>,
    ) -> Result<(), ExtensionHostError> {
        attestation.verify(required_role)?;
        Ok(())
    }

    pub fn dispatch_media_automation(&self, cmd: &MediaDaemonCommand) -> MediaDaemonAck {
        execute_media_command(cmd)
    }

    pub fn daemon_health(&self) -> (bool, bool) {
        (self.nfc_daemon_online, self.media_daemon_online)
    }
}

// ============================================================================
// 3. 3-Tab Marketplace Engine (Community Hubs, Workspace Packs, A La Carte Extensions)
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommunityHubEntry {
    pub hub_id: String,
    pub display_name: String,
    pub relay_url: String,
    pub iroh_node_pubkey: String,
    pub joined_space_id: SpaceId,
}

pub struct MarketplaceEngine {
    pub sandbox: WasmExtensionSandbox,
    pub ipc_supervisor: LocalIpcSupervisor,
    /// Tab 1: Joined remote Community Hubs
    pub joined_hubs: HashMap<String, CommunityHubEntry>,
    /// Tab 2: Installed Workspace Packs keyed by `(SpaceId, pack_id)`
    pub installed_packs: HashMap<(SpaceId, String), PackManifest>,
    /// Tab 3: Installed A La Carte Extensions keyed by `extension_id`
    pub installed_extensions: HashMap<String, ExtensionCapabilityManifest>,
}

impl Default for MarketplaceEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl MarketplaceEngine {
    pub fn new() -> Self {
        Self {
            sandbox: WasmExtensionSandbox::new(),
            ipc_supervisor: LocalIpcSupervisor::new(),
            joined_hubs: HashMap::new(),
            installed_packs: HashMap::new(),
            installed_extensions: HashMap::new(),
        }
    }

    /// Tab 1: Joins a remote Community Hub relay.
    pub fn join_community_hub(&mut self, hub: CommunityHubEntry) {
        self.joined_hubs.insert(hub.hub_id.clone(), hub);
    }

    /// Tab 2: Installs a signed Workspace Pack bundle into a target `Space`.
    pub fn install_pack_into_space(
        &mut self,
        space_id: impl Into<SpaceId>,
        pack: PackManifest,
    ) -> Result<(), ExtensionHostError> {
        let space_id = space_id.into();
        for tool in &pack.tools {
            self.installed_extensions
                .insert(tool.extension_id.clone(), tool.clone());
        }
        for conn in &pack.connectors {
            self.installed_extensions
                .insert(conn.extension_id.clone(), conn.clone());
        }
        self.installed_packs
            .insert((space_id, pack.pack_id.clone()), pack);
        Ok(())
    }

    /// Tab 3: Installs an individual `.wasm` Tool or Connector into the sandboxed host.
    pub fn install_a_la_carte_wasm(
        &mut self,
        manifest: ExtensionCapabilityManifest,
        wasm_or_wat_bytes: &[u8],
    ) -> Result<(), ExtensionHostError> {
        self.sandbox
            .install_wasm_extension(manifest.clone(), wasm_or_wat_bytes)?;
        self.installed_extensions
            .insert(manifest.extension_id.clone(), manifest);
        Ok(())
    }

    /// Tab 3: Cleanly uninstalls an extension and removes its `.wasm` module & capabilities.
    pub fn uninstall_a_la_carte_wasm(&mut self, extension_id: &str) -> bool {
        self.installed_extensions.remove(extension_id);
        self.sandbox.uninstall_wasm_extension(extension_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dewey: `ENG.EXH.210.201.COR` — Wasmtime sandbox + capability IPC.
    #[test]
    fn eng_exh_210_201_wasmtime_capability_enforcement_and_uninstall() {
        let mut marketplace = MarketplaceEngine::new();

        // Install `tool-ledger-finance` Wasm plugin (allowed_read: [Transaction, Receipt], allowed_emit: [Transaction])
        let manifest = tool_ledger_finance::capability_manifest();
        marketplace
            .install_a_la_carte_wasm(manifest, LEDGER_CALCULATOR_WAT.as_bytes())
            .unwrap();

        assert!(marketplace.sandbox.is_installed("tool-ledger-finance"));

        // 1. Verify calculator logic inside Wasmtime
        let (balance, _) = marketplace
            .sandbox
            .invoke_ledger_calculator("tool-ledger-finance", "space-personal", 25_000, 10_000)
            .unwrap();
        assert_eq!(balance, 15_000);

        // 2. Verify authorized read of ObjectType::Transaction succeeds
        marketplace
            .sandbox
            .invoke_guest_read_check(
                "tool-ledger-finance",
                "space-personal",
                &ObjectType::Transaction,
            )
            .unwrap();

        // 3. Verify unauthorized read of ObjectType::Profile (contains private SSN/phone) is strictly blocked!
        let unauthorized_read = marketplace.sandbox.invoke_guest_read_check(
            "tool-ledger-finance",
            "space-personal",
            &ObjectType::Profile,
        );
        assert!(matches!(
            unauthorized_read,
            Err(ExtensionHostError::UnauthorizedReadType { .. })
        ));

        // 4. Verify authorized emit of ObjectType::Transaction succeeds, while unauthorized emit of EventTicket fails
        let emitted = marketplace
            .sandbox
            .invoke_guest_emit_object(
                "tool-ledger-finance",
                "space-personal",
                &ObjectType::Transaction,
                49_99,
            )
            .unwrap();
        assert_eq!(emitted.len(), 1);
        assert_eq!(emitted[0].object_type, ObjectType::Transaction);

        let unauthorized_emit = marketplace.sandbox.invoke_guest_emit_object(
            "tool-ledger-finance",
            "space-personal",
            &ObjectType::EventTicket,
            10_00,
        );
        assert!(matches!(
            unauthorized_emit,
            Err(ExtensionHostError::UnauthorizedEmitType { .. })
        ));

        // 5. Cleanly uninstall the extension and verify subsequent invocation fails with ExtensionNotInstalled
        let removed = marketplace.uninstall_a_la_carte_wasm("tool-ledger-finance");
        assert!(removed);
        assert!(!marketplace.sandbox.is_installed("tool-ledger-finance"));

        let after_uninstall = marketplace.sandbox.invoke_ledger_calculator(
            "tool-ledger-finance",
            "space-personal",
            100,
            50,
        );
        assert!(matches!(
            after_uninstall,
            Err(ExtensionHostError::ExtensionNotInstalled { .. })
        ));
    }
}
