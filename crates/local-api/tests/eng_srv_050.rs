//! Acceptance tests for `ENG.SRV.050.*` local HTTP API.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::{Arc, Mutex};

use axum::body::Body;
use axum::http::{Request, StatusCode};
use db_core::{LocalApiKeyAccess, ObjectType, VaultManager};
use http_body_util::BodyExt;
use local_api::{
    loopback_bind, test_router, AuthState, LocalApiConfig, LocalApiServer, DEFAULT_BIND, PORT_RANGE,
};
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
    serde_json::from_slice(&bytes)
        .unwrap_or_else(|_| json!({ "raw": String::from_utf8_lossy(&bytes) }))
}

#[test]
fn eng_srv_050_201_bind_loopback_only() {
    block_on(async {
        let (_dir, vault) = vault();
        let bad = LocalApiConfig {
            bind: SocketAddr::new(IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8)), 31009),
            enabled: true,
        };
        let err = LocalApiServer::start(vault.clone(), bad).await.unwrap_err();
        assert!(
            matches!(err, local_api::ApiError::NonLoopback(_)),
            "expected non-loopback refusal, got {err}"
        );

        let ok = LocalApiConfig {
            bind: SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0),
            enabled: true,
        };
        let server = LocalApiServer::start(vault, ok).await.unwrap();
        assert!(server.local_addr.ip().is_loopback());
        assert_eq!(DEFAULT_BIND.port(), 47231);
        assert_eq!(DEFAULT_BIND.ip(), IpAddr::V4(Ipv4Addr::LOCALHOST));
        server.stop().await;
    });
}

#[test]
fn eng_srv_050_202_pairing_issues_key() {
    block_on(async {
        let (_dir, vault) = vault();
        let auth = AuthState::new();
        let challenge = auth.current_challenge();
        let app = test_router(vault.clone(), auth);
        let space_id = {
            let v = vault.lock().unwrap();
            v.list_spaces().unwrap()[0].space_id.clone()
        };
        let res = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/auth/pair")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "challenge": challenge,
                            "space_ids": [space_id],
                            "access": "read-write"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = json_body(res).await;
        assert!(body["token"].as_str().unwrap().starts_with("ck_"));
        assert!(!body["key_id"].as_str().unwrap().is_empty());
        assert!(!body["prefix"].as_str().unwrap().is_empty());
    });
}

#[test]
fn eng_srv_050_203_routes_use_capability() {
    block_on(async {
        let (_dir, vault) = vault();
        let auth = AuthState::new();
        let challenge = auth.current_challenge();
        let space_a = {
            let v = vault.lock().unwrap();
            let space = v.list_spaces().unwrap()[0].space_id.clone();
            let _ = v
                .create_object(&space, ObjectType::Page, "Capability Page", None)
                .unwrap();
            space
        };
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
                            "space_ids": [space_a],
                            "access": "read"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let token = json_body(pair).await["token"].as_str().unwrap().to_string();
        let list = app
            .oneshot(
                Request::builder()
                    .uri("/v1/spaces")
                    .header("authorization", format!("Bearer {token}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(list.status(), StatusCode::OK);
        let spaces = json_body(list).await;
        assert!(spaces["spaces"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["id"].as_str() == Some(space_a.as_str())));
    });
}

#[test]
fn eng_srv_050_204_space_scope_enforced() {
    block_on(async {
        let (_dir, vault) = vault();
        let (alpha, beta) = {
            let v = vault.lock().unwrap();
            let spaces = v.list_spaces().unwrap();
            let alpha = spaces[0].space_id.clone();
            let beta = if spaces.len() > 1 {
                spaces[1].space_id.clone()
            } else {
                v.create_space("Beta Scope", false).unwrap().space_id
            };
            let _ = v
                .create_object(&beta, ObjectType::Page, "Secret Beta", None)
                .unwrap();
            (alpha, beta)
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
                            "space_ids": [alpha],
                            "access": "read"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let token = json_body(pair).await["token"].as_str().unwrap().to_string();
        let denied = app
            .oneshot(
                Request::builder()
                    .uri(format!("/v1/spaces/{beta}/objects"))
                    .header("authorization", format!("Bearer {token}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(denied.status(), StatusCode::FORBIDDEN);
    });
}

#[test]
fn eng_srv_050_101_key_not_stored_raw() {
    block_on(async {
        let (_dir, vault) = vault();
        let (key_id, raw) = {
            let v = vault.lock().unwrap();
            let space = v.list_spaces().unwrap()[0].space_id.clone();
            let issued = v
                .create_local_api_key(&[space], LocalApiKeyAccess::Read)
                .unwrap();
            (issued.key_id.clone(), issued.token.clone())
        };
        assert!(raw.starts_with("ck_"));
        let stored = {
            let v = vault.lock().unwrap();
            v.get_local_api_key(&key_id).unwrap().unwrap()
        };
        assert!(
            stored.is_hashed_at_rest(),
            "stored token should be hashed, got {}",
            stored.token
        );
        assert!(!stored.token.contains(&raw));
        assert!(!stored.display_prefix().is_empty());
        assert_ne!(stored.display_prefix(), raw);
    });
}

#[test]
fn eng_srv_050_reading_order_via_local_api_route() {
    block_on(async {
        let (_dir, vault) = vault();
        let (space, object_id) = {
            let v = vault.lock().unwrap();
            let space = v.list_spaces().unwrap()[0].space_id.clone();
            let page = v
                .create_object(&space, ObjectType::Page, "Reading Order", None)
                .unwrap();
            (space, page.id)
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
                            "space_ids": [space],
                            "access": "read"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let token = json_body(pair).await["token"].as_str().unwrap().to_string();
        let res = app
            .oneshot(
                Request::builder()
                    .uri(format!("/v1/objects/{object_id}/reading-order"))
                    .header("authorization", format!("Bearer {token}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = res.status();
        let body = json_body(res).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert!(
            body.get("format").is_some() || body.get("title").is_some(),
            "{body}"
        );
    });
}

/// `ENG.SRV.050.205.SVR`: the port is a setting, extra routes ride on the same
/// listener, and a port already in use is an error (no silent fallback).
#[test]
fn eng_srv_050_205_port_setting_and_extra_routes() {
    block_on(async {
        let (_dir, vault) = vault();
        assert!(PORT_RANGE.contains(&1024) && PORT_RANGE.contains(&65535));
        assert!(!PORT_RANGE.contains(&80));
        assert_eq!(loopback_bind(48123).port(), 48123);
        assert!(loopback_bind(48123).ip().is_loopback());

        let extra = axum::Router::new().route("/extra", axum::routing::get(|| async { "extra" }));
        let first = LocalApiServer::start_with_routes(
            vault.clone(),
            LocalApiConfig {
                bind: loopback_bind(0),
                enabled: true,
            },
            extra,
        )
        .await
        .unwrap();
        let port = first.local_addr.port();
        let res = tokio::task::spawn_blocking(move || {
            let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
            use std::io::{Read, Write};
            write!(
                s,
                "GET /extra HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
            )
            .unwrap();
            let mut out = String::new();
            s.read_to_string(&mut out).unwrap();
            out
        })
        .await
        .unwrap();
        assert!(res.contains("200 OK") && res.ends_with("extra"), "{res}");

        // Same port again: refused with an IO error, never moved elsewhere.
        let err = LocalApiServer::start(
            vault.clone(),
            LocalApiConfig {
                bind: loopback_bind(port),
                enabled: true,
            },
        )
        .await
        .unwrap_err();
        assert!(matches!(err, local_api::ApiError::Io(_)), "{err}");
        first.stop().await;
    });
}
