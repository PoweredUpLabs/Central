//! Acceptance tests for `AGT.MCP.010.*`.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};

use axum::body::Body;
use axum::http::Request;
use db_core::{LocalApiKeyAccess, ObjectType, PropertyValue, VaultManager};
use http_body_util::BodyExt;
use local_api::{test_router, AuthState, LocalApiConfig, LocalApiServer, MCP_TOOL_NAMES};
use serde_json::{json, Value};
use tempfile::tempdir;
use tower::ServiceExt;

fn block_on<F: std::future::Future>(fut: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(fut)
}

fn vault() -> (tempfile::TempDir, Arc<Mutex<VaultManager>>) {
    let dir = tempdir().unwrap();
    let v = VaultManager::init_or_load(dir.path()).unwrap();
    (dir, Arc::new(Mutex::new(v)))
}

async fn json_body(res: axum::response::Response) -> Value {
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

#[test]
fn agt_mcp_010_201_tools_match_http() {
    block_on(async {
        let (_dir, vault) = vault();
        let space = {
            let v = vault.lock().unwrap();
            let space = v.list_spaces().unwrap()[0].space_id.clone();
            let _ = v
                .create_object(&space, ObjectType::Page, "MCP Match", None)
                .unwrap();
            space
        };
        let auth = AuthState::new();
        let challenge = auth.current_challenge();
        let app = test_router(vault.clone(), auth);
        let pair = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/auth/pair")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "challenge": challenge,
                            "space_ids": [space.clone()],
                            "access": "read-write"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let token = json_body(pair).await["token"].as_str().unwrap().to_string();
        let http = app
            .oneshot(
                Request::builder()
                    .uri("/v1/spaces")
                    .header("authorization", format!("Bearer {token}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let http_spaces = json_body(http).await;

        let mcp = LocalApiServer::mcp_stdio(vault.clone());
        let stored = {
            let v = vault.lock().unwrap();
            let keys = v.list_local_api_keys().unwrap();
            keys.into_iter().next().unwrap()
        };
        mcp.set_session_key(stored);
        let mcp_spaces = mcp.call_tool("list_spaces", json!({})).unwrap();
        assert_eq!(
            http_spaces["spaces"].as_array().unwrap().len(),
            mcp_spaces["spaces"].as_array().unwrap().len()
        );

        let http_search = {
            let app = test_router(vault.clone(), AuthState::new());
            let res = app
                .oneshot(
                    Request::builder()
                        .uri("/v1/search?q=MCP")
                        .header("authorization", format!("Bearer {token}"))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            json_body(res).await
        };
        let mcp_search = mcp.call_tool("search", json!({ "query": "MCP" })).unwrap();
        assert_eq!(
            http_search["hits"].as_array().unwrap().len(),
            mcp_search["hits"].as_array().unwrap().len()
        );
    });
}

#[test]
fn agt_mcp_010_202_writes_visible_in_vault() {
    block_on(async {
        let (_dir, vault) = vault();
        let space = {
            let v = vault.lock().unwrap();
            v.list_spaces().unwrap()[0].space_id.clone()
        };
        let mcp = LocalApiServer::mcp_stdio(vault.clone());
        let key = {
            let v = vault.lock().unwrap();
            let issued = v
                .create_local_api_key(&[space.clone()], LocalApiKeyAccess::ReadWrite)
                .unwrap();
            v.get_local_api_key(&issued.key_id).unwrap().unwrap()
        };
        mcp.set_session_key(key);
        let created = mcp
            .call_tool(
                "create_object",
                json!({
                    "space_id": space,
                    "object_type": "page",
                    "title": "From MCP"
                }),
            )
            .unwrap();
        let id = created["id"].as_str().unwrap().to_string();
        let _ = mcp
            .call_tool(
                "update_properties",
                json!({
                    "object_id": id,
                    "properties": { "status": "Done" }
                }),
            )
            .unwrap();
        let doc = {
            let v = vault.lock().unwrap();
            v.get_object(&id).unwrap().unwrap()
        };
        assert_eq!(doc.title(), "From MCP");
        assert_eq!(
            doc.public_properties
                .get("status")
                .and_then(PropertyValue::as_text),
            Some("Done")
        );
    });
}

#[test]
fn agt_mcp_010_101_same_process_config() {
    block_on(async {
        let (_dir, vault) = vault();
        let cfg = LocalApiConfig {
            bind: SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0),
            enabled: true,
        };
        let server = LocalApiServer::start(vault.clone(), cfg.clone())
            .await
            .unwrap();
        let mcp = LocalApiServer::mcp_stdio(vault);
        let listed = mcp.tools_list_json();
        let names: Vec<&str> = listed["tools"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|t| t["name"].as_str())
            .collect();
        assert_eq!(names, MCP_TOOL_NAMES);
        assert_eq!(MCP_TOOL_NAMES.len(), 7);
        assert_eq!(server.cfg.enabled, cfg.enabled);
        assert!(server.local_addr.ip().is_loopback());
        server.stop().await;
    });
}
