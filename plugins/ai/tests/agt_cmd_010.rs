//! Acceptance tests for `AGT.CMD.010.*.MCP` (#139): Central's MCP server and
//! its gate for outside agents.

use std::io::Write;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use axum::body::Body;
use axum::http::Request;
use axum::Router;
use central_plugin_ai::mcp::{self, McpRegistry, McpServer, PROTOCOL_VERSION, TOOLS};
use central_plugin_sdk::registry::PluginHost;
use central_plugin_sdk::{
    sdk_version, EffectClass, Host, Manifest, McpTool, McpTools, Plugin, PluginError,
    RegisteredMcpTool, TierProof,
};
use db_core::{
    AiTier, LocalApiKey, LocalApiKeyAccess, LocalApiKeyGrant, ObjectType, PropertyFormat,
    PropertyValue, VaultManager, SCOPE_OBJECTS_READ, SCOPE_OBJECTS_WRITE, SCOPE_TASKS_WRITE,
};
use http_body_util::BodyExt;
use local_api::{test_router, AuthState, LocalApiConfig, LocalApiServer};
use serde_json::{json, Value};
use tempfile::tempdir;
use tower::ServiceExt;

fn rt() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .unwrap()
}

fn vault() -> (tempfile::TempDir, Arc<Mutex<VaultManager>>) {
    let dir = tempdir().unwrap();
    let v = VaultManager::init_or_load(dir.path()).unwrap();
    (dir, Arc::new(Mutex::new(v)))
}

fn first_space(vault: &Arc<Mutex<VaultManager>>) -> String {
    vault.lock().unwrap().list_spaces().unwrap()[0]
        .space_id
        .clone()
}

/// Key with every scope (the owner's own local agent).
fn full_key(vault: &Arc<Mutex<VaultManager>>, space: &str) -> LocalApiKey {
    vault
        .lock()
        .unwrap()
        .create_local_api_key_with_grant(
            &[space.to_string()],
            LocalApiKeyAccess::ReadWrite,
            &LocalApiKeyGrant {
                label: Some("Luna".into()),
                tier: AiTier::Local,
                scopes: vec![
                    SCOPE_OBJECTS_READ.into(),
                    SCOPE_OBJECTS_WRITE.into(),
                    SCOPE_TASKS_WRITE.into(),
                ],
                allowed_types: vec![],
            },
        )
        .unwrap()
}

fn app(vault: &Arc<Mutex<VaultManager>>) -> Router {
    test_router(vault.clone(), AuthState::new()).merge(mcp::router(vault.clone()))
}

fn mcp_app(vault: &Arc<Mutex<VaultManager>>, registry: Arc<dyn McpRegistry>) -> Router {
    let server = McpServer::with_registry(vault.clone(), registry);
    test_router(vault.clone(), AuthState::new()).merge(mcp::http::router_for(server))
}

struct RegistryFake {
    manifest: Manifest,
    calls: Arc<AtomicUsize>,
}

impl RegistryFake {
    fn manifest(id: &str, tools: &[&str]) -> Manifest {
        let mcp_tools = tools
            .iter()
            .map(|t| format!("\"{t}\""))
            .collect::<Vec<_>>()
            .join(", ");
        let toml = format!(
            "[plugin]\nid = \"{id}\"\nname = \"{id}\"\nversion = \"0.1.0\"\nsdk = \"0.1\"\n\
             [permissions]\nserve_mcp = false\n[contributes]\nmcp_tools = [{mcp_tools}]\n"
        );
        Manifest::from_toml(&toml).unwrap().0
    }
}

impl Plugin for RegistryFake {
    fn manifest(&self) -> &Manifest {
        &self.manifest
    }
    fn mcp_tools(&self) -> Option<&dyn McpTools> {
        Some(self)
    }
}

impl McpTools for RegistryFake {
    fn list(&self) -> Vec<McpTool> {
        vec![
            McpTool::new(
                "do_write",
                "Do write",
                "Counts a write.",
                json!({"type": "object"}),
            )
            .with_effect(EffectClass::Write),
            McpTool::new("ping", "Ping", "Outside ping.", json!({"type": "object"})),
        ]
    }
    fn call(&self, _host: &dyn Host, name: &str, _args: Value) -> Result<Value, PluginError> {
        match name {
            "do_write" | "ping" => {
                self.calls.fetch_add(1, Ordering::SeqCst);
                Ok(json!({"ok": true}))
            }
            other => Err(PluginError::msg(format!("unknown tool {other}"))),
        }
    }
}

struct AiServeMcp {
    manifest: Manifest,
}

impl Plugin for AiServeMcp {
    fn manifest(&self) -> &Manifest {
        &self.manifest
    }
}

fn registry_host() -> (Arc<PluginHost>, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let host = Arc::new(PluginHost::new(sdk_version()));
    host.register(
        Box::new(RegistryFake {
            manifest: RegistryFake::manifest("central-plugin-tooly", &["do_write", "ping"]),
            calls: calls.clone(),
        }),
        TierProof::FirstPartyBuild,
    )
    .unwrap();
    let ai_toml =
        "[plugin]\nid = \"central-plugin-ai\"\nname = \"ai\"\nversion = \"0.1.0\"\nsdk = \"0.1\"\n\
        [permissions]\nserve_mcp = true\n[contributes]\nmcp_tools = []\n";
    host.register(
        Box::new(AiServeMcp {
            manifest: Manifest::from_toml(ai_toml).unwrap().0,
        }),
        TierProof::FirstPartyBuild,
    )
    .unwrap();
    host.install("central-plugin-tooly").unwrap();
    host.install("central-plugin-ai").unwrap();
    (host, calls)
}

struct HostCatalog(Arc<PluginHost>);

impl McpRegistry for HostCatalog {
    fn catalog(&self) -> Vec<RegisteredMcpTool> {
        self.0
            .host_for("central-plugin-ai")
            .mcp_catalog()
            .unwrap_or_default()
    }

    fn call(&self, qualified: &str, args: Value) -> Result<Value, String> {
        self.0
            .host_for("central-plugin-ai")
            .call_mcp(qualified, args)
            .map_err(|e| e.to_string())
    }
}

async fn post(app: &Router, token: Option<&str>, body: &Value) -> (u16, Value) {
    let mut req = Request::builder()
        .method("POST")
        .uri("/mcp")
        .header("content-type", "application/json");
    if let Some(t) = token {
        req = req.header("authorization", format!("Bearer {t}"));
    }
    let res = app
        .clone()
        .oneshot(req.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let status = res.status().as_u16();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let v = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap()
    };
    (status, v)
}

async fn get(app: &Router, token: &str, uri: &str) -> Value {
    let res = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(uri)
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

fn call(id: u64, name: &str, args: Value) -> Value {
    json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":name,"arguments":args}})
}

async fn tool(app: &Router, token: &str, name: &str, args: Value) -> Value {
    let (status, v) = post(app, Some(token), &call(1, name, args)).await;
    assert_eq!(status, 200, "{v}");
    v["result"].clone()
}

#[test]
fn agt_cmd_010_501_initialize_and_tool_list() {
    rt().block_on(async {
        let (_dir, vault) = vault();
        let space = first_space(&vault);
        let key = full_key(&vault, &space);
        let app = app(&vault);

        let (_, init) = post(
            &app,
            Some(&key.token),
            &json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":PROTOCOL_VERSION,"capabilities":{},"clientInfo":{"name":"test","version":"0"}}}),
        )
        .await;
        assert_eq!(init["result"]["protocolVersion"], PROTOCOL_VERSION);
        assert_eq!(init["result"]["serverInfo"]["name"], "central");
        assert!(init["result"]["capabilities"]["tools"].is_object());

        // Notifications get 202 and no body.
        let (status, body) = post(
            &app,
            Some(&key.token),
            &json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        )
        .await;
        assert_eq!(status, 202);
        assert!(body.is_null());

        let (_, list) = post(&app, Some(&key.token), &json!({"jsonrpc":"2.0","id":2,"method":"tools/list"})).await;
        let tools = list["result"]["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 14);
        let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();
        assert_eq!(names, mcp::tool_names());
        for t in tools {
            let schema = &t["inputSchema"];
            assert!(!schema["properties"].as_object().unwrap().is_empty(), "{t}");
            assert!(schema["required"].is_array(), "{t}");
            assert_eq!(schema["additionalProperties"], false, "{t}");
        }
        assert_eq!(TOOLS.len(), 14);

        let (phost, _calls) = registry_host();
        let reg_app = mcp_app(&vault, Arc::new(HostCatalog(phost.clone())));
        let (_, list_reg) = post(
            &reg_app,
            Some(&key.token),
            &json!({"jsonrpc":"2.0","id":3,"method":"tools/list"}),
        )
        .await;
        let reg_tools = list_reg["result"]["tools"].as_array().unwrap();
        assert_eq!(reg_tools.len(), 16);
        assert_eq!(reg_tools[14]["name"], "tooly_do_write");
        assert_eq!(
            reg_tools[14]["_meta"]["central/effect"].as_str(),
            Some("write")
        );
        assert_eq!(reg_tools[15]["name"], "tooly_ping");
        assert_eq!(
            reg_tools[15]["_meta"]["central/effect"].as_str(),
            Some("outside")
        );

        phost.uninstall("central-plugin-tooly").unwrap();
        let (_, list_after) = post(
            &reg_app,
            Some(&key.token),
            &json!({"jsonrpc":"2.0","id":4,"method":"tools/list"}),
        )
        .await;
        assert_eq!(
            list_after["result"]["tools"].as_array().unwrap().len(),
            14
        );
    });
}

#[test]
fn agt_cmd_010_101_reads_match_http() {
    rt().block_on(async {
        let (_dir, vault) = vault();
        let space = first_space(&vault);
        let obj = vault
            .lock()
            .unwrap()
            .create_object(&space, ObjectType::Page, "MCP Match", None)
            .unwrap();
        let key = full_key(&vault, &space);
        let app = app(&vault);

        let http = get(&app, &key.token, "/v1/spaces").await;
        let m = tool(&app, &key.token, "list_spaces", json!({})).await;
        assert_eq!(m["structuredContent"]["spaces"], http["spaces"]);
        assert_eq!(m["isError"], false);

        let http = get(&app, &key.token, "/v1/search?q=MCP").await;
        let m = tool(&app, &key.token, "search", json!({"query":"MCP"})).await;
        assert_eq!(m["structuredContent"]["hits"], http["hits"]);
        assert!(!http["hits"].as_array().unwrap().is_empty());

        let http = get(&app, &key.token, &format!("/v1/objects/{}", obj.id)).await;
        let m = tool(&app, &key.token, "get_object", json!({"object_id": obj.id})).await;
        assert_eq!(m["structuredContent"], http);

        let types = tool(&app, &key.token, "list_types", json!({"space_id": space})).await;
        assert!(!types["structuredContent"]["types"]
            .as_array()
            .unwrap()
            .is_empty());
        let props = tool(
            &app,
            &key.token,
            "list_properties",
            json!({"space_id": space}),
        )
        .await;
        assert!(!props["structuredContent"]["properties"]
            .as_array()
            .unwrap()
            .is_empty());
    });
}

#[test]
fn agt_cmd_010_201_writes_through_vault() {
    rt().block_on(async {
        let (_dir, vault) = vault();
        let space = first_space(&vault);
        {
            let v = vault.lock().unwrap();
            for i in 0..1_000 {
                v.create_object(&space, ObjectType::Page, &format!("Note {i}"), None)
                    .unwrap();
            }
            v.create_property_object(&space, "related", "Related", PropertyFormat::Objects)
                .unwrap();
        }
        let key = full_key(&vault, &space);
        let app = app(&vault);

        let t0 = Instant::now();
        let (_, list) = post(
            &app,
            Some(&key.token),
            &json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),
        )
        .await;
        let list_ms = t0.elapsed().as_millis();
        assert_eq!(list["result"]["tools"].as_array().unwrap().len(), 14);

        let t0 = Instant::now();
        let task = tool(
            &app,
            &key.token,
            "create_task",
            json!({"space_id": space, "title": "Call Deandra", "due": "2026-12-12"}),
        )
        .await;
        let create_ms = t0.elapsed().as_millis();
        println!("timing (1,000 objects): tools/list {list_ms} ms, create_task {create_ms} ms");
        assert_eq!(task["isError"], false, "{task}");
        let task_id = task["structuredContent"]["id"]
            .as_str()
            .unwrap()
            .to_string();

        let done = tool(
            &app,
            &key.token,
            "complete_task",
            json!({"task_id": task_id}),
        )
        .await;
        assert_eq!(done["isError"], false, "{done}");

        let note = tool(
            &app,
            &key.token,
            "create_object",
            json!({"space_id": space, "title": "Deandra notes"}),
        )
        .await;
        let note_id = note["structuredContent"]["id"]
            .as_str()
            .unwrap()
            .to_string();
        let link = tool(
            &app,
            &key.token,
            "link_objects",
            json!({"object_id": task_id, "property_key": "related", "target_ids": [note_id]}),
        )
        .await;
        assert_eq!(link["isError"], false, "{link}");
        let appended = tool(
            &app,
            &key.token,
            "append_note",
            json!({"object_id": note_id, "text": "Check the NAS fans."}),
        )
        .await;
        assert_eq!(appended["isError"], false, "{appended}");

        // `delegate` (PLG.AIX.510.502, the 14th tool) makes an agent Task.
        let agent_id = vault
            .lock()
            .unwrap()
            .create_object(&space, ObjectType::Agent, "Research", None)
            .unwrap()
            .id;
        let not_agent = tool(
            &app,
            &key.token,
            "delegate",
            json!({"space_id": space, "target_agent_id": note_id, "title": "Nope"}),
        )
        .await;
        assert_eq!(not_agent["isError"], true, "{not_agent}");
        let delegated = tool(
            &app,
            &key.token,
            "delegate",
            json!({"space_id": space, "target_agent_id": agent_id, "title": "Summarise open tasks", "body": "Short list"}),
        )
        .await;
        assert_eq!(delegated["isError"], false, "{delegated}");
        let delegated_id = delegated["structuredContent"]["id"].as_str().unwrap().to_string();

        let v = vault.lock().unwrap();
        let dtask = v.get_object(&delegated_id).unwrap().unwrap();
        assert_eq!(dtask.object_type, ObjectType::Task);
        assert_eq!(
            dtask.public_properties.get("agent"),
            Some(&PropertyValue::Objects(vec![agent_id.clone()]))
        );
        assert_eq!(
            dtask.public_properties.get("status").and_then(PropertyValue::as_text),
            Some("To do")
        );
        let doc = v.get_object(&task_id).unwrap().unwrap();
        assert_eq!(doc.object_type, ObjectType::Task);
        assert_eq!(
            v.list_space_objects(
                &space,
                Some(&ObjectType::Task),
                Some(&db_core::QueryCapability::owner())
            )
            .unwrap()
            .len(),
            2,
            "task count sees MCP writes"
        );
        assert_eq!(
            doc.public_properties.get("done"),
            Some(&PropertyValue::Boolean(true))
        );
        let status = doc
            .public_properties
            .get("status")
            .and_then(PropertyValue::as_text)
            .unwrap_or("");
        assert!(status.eq_ignore_ascii_case("done"), "status {status}");
        assert_eq!(
            doc.public_properties.get("related"),
            Some(&PropertyValue::Objects(vec![note_id.clone()]))
        );
        assert!(doc.public_properties.contains_key("due_date"));
        let audit = v.list_local_api_audit(50).unwrap();
        assert!(audit
            .iter()
            .any(|e| e.action == "create_task" && e.outcome == "ok"));
        assert!(audit.iter().all(|e| e.label.as_deref() == Some("Luna")));
    });
}

#[test]
fn agt_cmd_010_401_gate_refuses_and_changes_nothing() {
    rt().block_on(async {
        let (_dir, vault) = vault();
        let space = first_space(&vault);
        let other = vault
            .lock()
            .unwrap()
            .create_space("Elsewhere", false)
            .unwrap()
            .space_id;
        let target_elsewhere = vault
            .lock()
            .unwrap()
            .create_object(&other, ObjectType::Page, "Hidden", None)
            .unwrap();
        let key = full_key(&vault, &space);
        let app = app(&vault);
        let before: usize = vault.lock().unwrap().list_space_objects(&space, Some(&ObjectType::Task), Some(&db_core::QueryCapability::owner())).unwrap().len();
        let create = call(9, "create_task", json!({"space_id": space, "title": "nope"}));

        // No key.
        let (status, v) = post(&app, None, &create).await;
        assert_eq!(status, 401);
        assert_eq!(v["error"]["code"], mcp::codes::UNAUTHORIZED);

        // Key for another Space.
        let res = tool(
            &app,
            &key.token,
            "create_task",
            json!({"space_id": other, "title": "nope"}),
        )
        .await;
        assert_eq!(res["isError"], true);

        // Default cloud grant: Public remote, read only.
        let cloud = vault
            .lock()
            .unwrap()
            .create_local_api_key_with_grant(
                &[space.clone()],
                LocalApiKeyAccess::Read,
                &LocalApiKeyGrant {
                    label: Some("Claude".into()),
                    ..LocalApiKeyGrant::default()
                },
            )
            .unwrap();
        let (_, v) = post(&app, Some(&cloud.token), &create).await;
        assert_eq!(v["error"]["code"], mcp::codes::FORBIDDEN, "{v}");
        let ok = tool(&app, &cloud.token, "list_spaces", json!({})).await;
        assert_eq!(ok["isError"], false);

        // Bad arguments are refused before any write.
        let (_, v) = post(&app, Some(&key.token), &call(3, "create_task", json!({"space_id": space}))).await;
        assert_eq!(v["error"]["code"], mcp::codes::INVALID_PARAMS);
        let (_, v) = post(&app, Some(&key.token), &call(3, "create_task", json!({"space_id": space, "title": "x", "evil": 1}))).await;
        assert_eq!(v["error"]["code"], mcp::codes::INVALID_PARAMS);

        // link_objects refusals.
        let a = vault
            .lock()
            .unwrap()
            .create_object(&space, ObjectType::Page, "A", None)
            .unwrap();
        let res = tool(
            &app,
            &key.token,
            "link_objects",
            json!({"object_id": a.id, "property_key": "tag", "target_ids": [a.id]}),
        )
        .await;
        assert_eq!(res["isError"], true, "non-Objects property: {res}");
        vault
            .lock()
            .unwrap()
            .create_property_object(&space, "related", "Related", PropertyFormat::Objects)
            .unwrap();
        let res = tool(
            &app,
            &key.token,
            "link_objects",
            json!({"object_id": a.id, "property_key": "related", "target_ids": [target_elsewhere.id]}),
        )
        .await;
        assert_eq!(res["isError"], true, "outside target: {res}");

        let (phost, calls) = registry_host();
        let reg_app = mcp_app(&vault, Arc::new(HostCatalog(phost)));
        let (_, v) = post(
            &reg_app,
            Some(&cloud.token),
            &call(10, "tooly_do_write", json!({})),
        )
        .await;
        assert_eq!(v["error"]["code"], mcp::codes::FORBIDDEN, "{v}");
        let (_, v) = post(
            &reg_app,
            Some(&key.token),
            &call(11, "tooly_ping", json!({})),
        )
        .await;
        assert_eq!(v["error"]["code"], mcp::codes::FORBIDDEN, "{v}");
        assert_eq!(calls.load(Ordering::SeqCst), 0, "registry tools did not run");
        let audit_reg = vault.lock().unwrap().list_local_api_audit(50).unwrap();
        assert!(
            audit_reg
                .iter()
                .any(|e| e.action == "tooly_do_write" && e.outcome == "denied")
        );
        assert!(
            audit_reg
                .iter()
                .any(|e| e.action == "tooly_ping" && e.outcome == "denied")
        );

        // Revoked key.
        vault.lock().unwrap().revoke_local_api_key(&key.key_id).unwrap();
        let (status, v) = post(&app, Some(&key.token), &create).await;
        assert_eq!(status, 401);
        assert_eq!(v["error"]["code"], mcp::codes::UNAUTHORIZED);

        let after: usize = vault.lock().unwrap().list_space_objects(&space, Some(&ObjectType::Task), Some(&db_core::QueryCapability::owner())).unwrap().len();
        assert_eq!(before, after, "no task was created");
        let a_doc = vault.lock().unwrap().get_object(&a.id).unwrap().unwrap();
        assert!(!a_doc.public_properties.contains_key("related"));
        let audit = vault.lock().unwrap().list_local_api_audit(50).unwrap();
        assert!(audit.iter().any(|e| e.outcome == "denied"));
    });
}

#[test]
fn agt_cmd_010_402_rate_limit_per_key() {
    rt().block_on(async {
        let (_dir, vault) = vault();
        let space = first_space(&vault);
        let key = full_key(&vault, &space);
        let app = mcp::http::router_for(McpServer::new(vault.clone()).with_rate_limit(3));
        for _ in 0..3 {
            let (_, v) = post(&app, Some(&key.token), &call(1, "list_spaces", json!({}))).await;
            assert!(v["result"].is_object(), "{v}");
        }
        let (_, v) = post(&app, Some(&key.token), &call(1, "list_spaces", json!({}))).await;
        assert_eq!(v["error"]["code"], mcp::codes::RATE_LIMITED);
        let audit = vault.lock().unwrap().list_local_api_audit(10).unwrap();
        assert_eq!(audit[0].outcome, "rate-limited");
    });
}

#[test]
fn agt_cmd_010_403_private_properties_hidden_from_public_remote() {
    rt().block_on(async {
        let (_dir, vault) = vault();
        let space = first_space(&vault);
        let obj = vault
            .lock()
            .unwrap()
            .create_object(&space, ObjectType::Page, "Secret", None)
            .unwrap();
        let cloud = vault
            .lock()
            .unwrap()
            .create_local_api_key_with_grant(
                &[space.clone()],
                LocalApiKeyAccess::Read,
                &LocalApiKeyGrant {
                    label: Some("Grok".into()),
                    tier: AiTier::PublicRemote,
                    scopes: vec![
                        SCOPE_OBJECTS_READ.into(),
                        db_core::SCOPE_PRIVATE_READ.into(),
                    ],
                    allowed_types: vec![],
                },
            )
            .unwrap();
        assert!(!cloud.has_scope(db_core::SCOPE_PRIVATE_READ));
        let app = app(&vault);
        let res = tool(
            &app,
            &cloud.token,
            "get_object",
            json!({"object_id": obj.id}),
        )
        .await;
        let private = &res["structuredContent"]["private_properties"];
        assert!(
            private.is_null() || private.as_object().is_some_and(|m| m.is_empty()),
            "{res}"
        );
    });
}

#[test]
fn agt_cmd_010_502_bridge_matches_http() {
    let rt = rt();
    let (_dir, vault) = vault();
    let space = first_space(&vault);
    let key = full_key(&vault, &space);
    let server = rt
        .block_on(LocalApiServer::start_with_routes(
            vault.clone(),
            LocalApiConfig {
                bind: SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0),
                enabled: true,
            },
            mcp::router(vault.clone()),
        ))
        .unwrap();
    let port = server.local_addr.port();
    let requests = [
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),
        call(3, "list_spaces", json!({})),
        call(4, "list_types", json!({"space_id": space})),
    ];
    let mut child = Command::new(env!("CARGO_BIN_EXE_central-mcp"))
        .env("CENTRAL_API_KEY", &key.token)
        .env("CENTRAL_API_PORT", port.to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let mut stdin = child.stdin.take().unwrap();
        for r in &requests {
            writeln!(stdin, "{r}").unwrap();
        }
    }
    let out = child.wait_with_output().unwrap();
    let lines: Vec<Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 4, "notification gets no line");

    let app = app(&vault);
    let direct: Vec<Value> = rt.block_on(async {
        let mut v = Vec::new();
        for r in &requests {
            let (_, body) = post(&app, Some(&key.token), r).await;
            if !body.is_null() {
                v.push(body);
            }
        }
        v
    });
    assert_eq!(lines, direct);
    rt.block_on(server.stop());
}
