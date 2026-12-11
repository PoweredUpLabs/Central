//! `AGT.RTR.210.202.COR` / `AGT.RTR.210.203.COR` — provider layer and local runtimes.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::routing::get;
use axum::Router;
use central_plugin_ai::agent::{
    anthropic::AnthropicAdapter,
    build_provider,
    gemini::GeminiAdapter,
    openai_compat::OpenAiCompatAdapter,
    presets::{validate_all_presets, AuthHeaderStyle},
    provider::{
        AgentProvider, ProviderConnection, ProviderEvent, ProviderRegistry, ProviderRequest,
        ProviderWire,
    },
    runtime::{LlamaCppRuntime, LocalRuntime, PluginLocalRuntimeAdapter, RuntimeRegistry},
};
use central_plugin_sdk::{
    ContributedLocalRuntime, ContributedModel, ContributedProviderApi, ContributedRuntimeEndpoint,
    ContributedRuntimeHealth,
};
use http_body_util::BodyExt;
use serde_json::json;
use tower::ServiceExt;

struct StubPluginRuntime {
    endpoint: ContributedRuntimeEndpoint,
}

impl ContributedLocalRuntime for StubPluginRuntime {
    fn id(&self) -> &str {
        "stub-plugin"
    }
    fn display_name(&self) -> &str {
        "Stub Plugin Runtime"
    }
    fn detect(&self) -> bool {
        true
    }
    fn health(&self) -> ContributedRuntimeHealth {
        ContributedRuntimeHealth::Healthy
    }
    fn list_models(&self) -> Result<Vec<ContributedModel>, String> {
        Ok(vec![ContributedModel {
            id: "stub-model".into(),
            display_name: Some("Stub".into()),
        }])
    }
    fn endpoint(&self) -> ContributedRuntimeEndpoint {
        self.endpoint.clone()
    }
}

fn mock_llama_router() -> Router {
    Router::new().route(
        "/v1/models",
        get(|| async {
            axum::Json(json!({
                "data": [{ "id": "llama-test" }]
            }))
        }),
    )
}

async fn spawn_mock(base_path: &str) -> (SocketAddr, tokio::task::JoinHandle<()>) {
    let app = mock_llama_router();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    let _ = base_path;
    (addr, handle)
}

/// Dewey: `AGT.RTR.210.202.COR`
#[test]
fn agt_rtr_210_202_provider_layer() {
    let validation = validate_all_presets();
    assert!(
        validation.is_empty(),
        "preset validation failed: {validation:?}"
    );

    for preset in central_plugin_ai::agent::all_cloud_presets() {
        assert!(!preset.id.is_empty());
        assert!(!preset.display_name.is_empty());
        if preset.id != "custom" && preset.id != "azure-openai" {
            assert!(
                preset.base_url.starts_with("https://")
                    || preset.base_url.starts_with("http://127.0.0.1"),
                "bad base for {}: {}",
                preset.id,
                preset.base_url
            );
        }
    }

    let openai_fixture = concat!(
        "data: ",
        "{\"choices\":[{\"delta\":{\"content\":\"Hi\"}}]}\n\n",
        "data: ",
        "{\"usage\":{\"prompt_tokens\":1,\"completion_tokens\":2}}\n\n"
    );
    let events = OpenAiCompatAdapter::parse_fixture_sse(openai_fixture).unwrap();
    assert!(events
        .iter()
        .any(|e| matches!(e, ProviderEvent::TextDelta(s) if s == "Hi")));

    let anthropic_fixture = concat!(
        "data: ",
        "{\"type\":\"content_block_delta\",\"delta\":{\"text\":\"Yo\"}}\n\n",
        "data: ",
        "{\"type\":\"message_delta\",\"usage\":{\"input_tokens\":3,\"output_tokens\":4}}\n\n"
    );
    let a_events = AnthropicAdapter::parse_fixture_sse(anthropic_fixture).unwrap();
    assert!(a_events
        .iter()
        .any(|e| matches!(e, ProviderEvent::TextDelta(s) if s == "Yo")));

    let gemini_fixture = "{\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"Hey\"}]}}]}";
    let g_events = GeminiAdapter::parse_fixture_lines(gemini_fixture).unwrap();
    assert!(g_events
        .iter()
        .any(|e| matches!(e, ProviderEvent::TextDelta(s) if s == "Hey")));

    let entry = ProviderRegistry::entry_for_preset("openai").expect("openai preset");
    assert_eq!(entry.wire, ProviderWire::OpenAiCompat);
    let conn = ProviderConnection {
        entry,
        api_key: Some("sk-test".into()),
        model: "gpt-4o".into(),
    };
    let provider = build_provider(&conn).expect("build");
    assert_eq!(provider.wire(), ProviderWire::OpenAiCompat);
}

/// Dewey: `AGT.RTR.210.203.COR`
#[test]
fn agt_rtr_210_203_local_runtime_registry() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    rt.block_on(async {
        let llama_defaults = LlamaCppRuntime::default();
        assert_eq!(llama_defaults.id(), "llama-cpp");
        assert_eq!(
            llama_defaults.endpoint().provider_api,
            ProviderWire::OpenAiCompat
        );

        let (addr, _handle) = spawn_mock("").await;
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        let base = format!("http://{addr}/v1");

        let mut registry = RuntimeRegistry::with_builtins();
        let stub = PluginLocalRuntimeAdapter::new(Box::new(StubPluginRuntime {
            endpoint: ContributedRuntimeEndpoint {
                base_url: "http://127.0.0.1:9/v1".into(),
                provider_api: ContributedProviderApi::OpenAiCompat,
            },
        }));
        registry.register(Arc::new(stub));
        assert!(registry.get("stub-plugin").is_some());

        let mut providers = ProviderRegistry::new();
        providers.register_runtime(Arc::new(LlamaCppRuntime::new(&base)));
        assert!(providers.runtime_registry_mut().get("llama-cpp").is_some());

        let app = mock_llama_router();
        let res = app
            .oneshot(
                Request::builder()
                    .uri("/v1/models")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = res.into_body().collect().await.unwrap().to_bytes();
        let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(v["data"][0]["id"], "llama-test");

        let detected = tokio::task::spawn_blocking({
            let base = base.clone();
            move || {
                LlamaCppRuntime::new(&base).detect()
                    && LlamaCppRuntime::new(&base)
                        .list_models()
                        .map(|m| m.first().map(|x| x.id.as_str()) == Some("llama-test"))
                        .unwrap_or(false)
            }
        })
        .await
        .unwrap();
        assert!(detected, "ureq probe of mock llama-server at {base}");
    });
}

/// Dewey: `AGT.RTR.210.202.COR` — offline mock server stream for OpenAI-compatible wire.
#[tokio::test]
async fn agt_rtr_210_202_openai_compat_mock_http() {
    let app = Router::new().route(
        "/v1/chat/completions",
        axum::routing::post(|| async move {
            let sse = "data: {\"choices\":[{\"delta\":{\"content\":\"stream\"}}]}\n\ndata: {\"usage\":{\"prompt_tokens\":1,\"completion_tokens\":1}}\n\n";
            ([(axum::http::header::CONTENT_TYPE, "text/event-stream")], sse)
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;

    let base = format!("http://{addr}/v1");
    let adapter = OpenAiCompatAdapter::new(&base, None, "m", AuthHeaderStyle::Bearer);
    let request = ProviderRequest {
        messages: vec![central_plugin_ai::agent::provider::ChatMessage {
            role: "user".into(),
            content: "ping".into(),
        }],
        tools: None,
    };
    let events = tokio::task::spawn_blocking(move || adapter.start(request).unwrap().collect())
        .await
        .unwrap();
    assert!(events
        .iter()
        .any(|e| matches!(e, ProviderEvent::TextDelta(s) if s == "stream")));
}
