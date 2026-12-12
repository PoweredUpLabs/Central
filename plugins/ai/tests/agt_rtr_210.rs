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

/// Dewey: `AGT.RTR.210.504.COR`
#[test]
#[cfg(unix)]
fn agt_rtr_210_504_one_shot_cli_returns_stdout_and_times_out() {
    use central_plugin_ai::agent::oneshot::{OneShotCli, DEFAULT_TIMEOUT};
    use central_plugin_ai::agent::provider::ChatMessage;
    use std::time::{Duration, Instant};

    fn ask(text: &str) -> ProviderRequest {
        ProviderRequest {
            messages: vec![
                ChatMessage {
                    role: "user".into(),
                    content: "earlier question".into(),
                },
                ChatMessage {
                    role: "assistant".into(),
                    content: "earlier answer".into(),
                },
                ChatMessage {
                    role: "user".into(),
                    content: text.into(),
                },
            ],
            // Tools offered by the caller are ignored: one-shot CLIs never call tools.
            tools: Some(vec![json!({"name": "create_object"})]),
        }
    }

    // `{prompt}` is one argument, never parsed by a shell.
    let cli = OneShotCli::from_template("echo {prompt}").expect("template");
    assert_eq!(cli.timeout(), DEFAULT_TIMEOUT);
    assert_eq!(DEFAULT_TIMEOUT, Duration::from_secs(120));
    assert_eq!(cli.wire(), ProviderWire::OneShotCli);
    assert!(!cli.capabilities().tools);
    let events = cli
        .start(ask("hi; rm -rf / $(whoami)"))
        .expect("start")
        .collect();
    assert!(
        matches!(&events[..], [ProviderEvent::TextDelta(t), ProviderEvent::Done { .. }] if t == "hi; rm -rf / $(whoami)"),
        "{events:?}"
    );
    assert!(!events
        .iter()
        .any(|e| matches!(e, ProviderEvent::ToolCall { .. })));

    // No `{prompt}`: the prompt goes to stdin.
    let stdin_cli = OneShotCli::from_template("cat").expect("template");
    let events = stdin_cli.start(ask("from stdin")).expect("start").collect();
    assert!(
        matches!(&events[..], [ProviderEvent::TextDelta(t), ProviderEvent::Done { .. }] if t == "from stdin"),
        "{events:?}"
    );

    // A failing CLI reports its first stderr line.
    let failing = OneShotCli::from_template("ls /central-no-such-dir-{prompt}").expect("template");
    let events = failing.start(ask("x")).expect("start").collect();
    assert!(
        matches!(&events[..], [ProviderEvent::Error(e)] if e.contains("exited with an error")),
        "{events:?}"
    );

    // Too slow: killed at the timeout and reported.
    let slow = OneShotCli::from_template("sleep {prompt}")
        .expect("template")
        .with_timeout(Duration::from_millis(300));
    let start = Instant::now();
    let events = slow.start(ask("30")).expect("start").collect();
    assert!(start.elapsed() < Duration::from_secs(3), "stopped in time");
    assert!(
        matches!(&events[..], [ProviderEvent::Error(e)] if e.contains("took longer")),
        "{events:?}"
    );

    // Cancel from another thread stops the run.
    let slow = std::sync::Arc::new(OneShotCli::from_template("sleep {prompt}").expect("template"));
    let canceller = std::sync::Arc::clone(&slow);
    let handle = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(200));
        canceller.cancel();
    });
    let start = Instant::now();
    let events = slow.start(ask("30")).expect("start").collect();
    handle.join().expect("join");
    assert!(
        start.elapsed() < Duration::from_secs(3),
        "cancelled in time"
    );
    assert!(
        matches!(&events[..], [ProviderEvent::Cancelled]),
        "{events:?}"
    );

    // An empty template is refused.
    assert!(OneShotCli::from_template("   ").is_err());
}

/// A tiny outside MCP server on one end of an in-memory pipe: answers `initialize`,
/// `tools/list` (one normal and one destructive tool) and `tools/call`.
async fn mock_outside_mcp_server(stream: tokio::io::DuplexStream) {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    let (read, mut write) = tokio::io::split(stream);
    let mut lines = BufReader::new(read).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        let Ok(req) = serde_json::from_str::<serde_json::Value>(&line) else {
            continue;
        };
        let Some(id) = req.get("id").cloned() else {
            continue; // notification
        };
        let result = match req["method"].as_str().unwrap_or("") {
            "initialize" => json!({
                "protocolVersion": req["params"]["protocolVersion"],
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "mock-github", "version": "1.0.0" }
            }),
            "tools/list" => json!({ "tools": [
                { "name": "create_issue", "description": "Open an issue",
                  "inputSchema": { "type": "object", "properties": { "title": { "type": "string" } } } },
                { "name": "delete_repo", "description": "Delete a repository",
                  "inputSchema": { "type": "object" },
                  "annotations": { "destructiveHint": true } }
            ]}),
            "tools/call" => json!({
                "content": [ { "type": "text",
                    "text": format!("created issue: {}", req["params"]["arguments"]["title"].as_str().unwrap_or("")) } ]
            }),
            other => {
                let resp = json!({ "jsonrpc": "2.0", "id": id,
                    "error": { "code": -32601, "message": format!("no method {other}") } });
                let _ = write.write_all(format!("{resp}\n").as_bytes()).await;
                continue;
            }
        };
        let resp = json!({ "jsonrpc": "2.0", "id": id, "result": result });
        if write
            .write_all(format!("{resp}\n").as_bytes())
            .await
            .is_err()
        {
            break;
        }
    }
}

/// Dewey: `AGT.RTR.210.503.COR`
#[test]
fn agt_rtr_210_503_outside_mcp_tools_are_prefixed_granted_and_classed() {
    use central_plugin_ai::agent::mcp_client::{McpClientError, OutsideTools};
    use central_plugin_sdk::EffectClass;
    use std::collections::BTreeSet;

    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(async {
            let (client_end, server_end) = tokio::io::duplex(64 * 1024);
            tokio::spawn(mock_outside_mcp_server(server_end));
            let (read, write) = tokio::io::split(client_end);

            let outside = OutsideTools::new();
            let tools = tokio::time::timeout(
                std::time::Duration::from_secs(2),
                outside.connect_rw("github", read, write),
            )
            .await
            .expect("connect plus tool list under 2 s")
            .expect("connect");
            let names: Vec<_> = tools.iter().map(|t| t.name.as_str()).collect();
            assert_eq!(names, ["github__create_issue", "github__delete_repo"]);
            assert_eq!(tools[0].effect, EffectClass::Outside);
            assert_eq!(tools[1].effect, EffectClass::OutsideDelete);

            // Bad and duplicate server ids are refused before connecting.
            let (a, _b) = tokio::io::duplex(64);
            let (r, w) = tokio::io::split(a);
            assert!(matches!(
                outside.connect_rw("git__hub", r, w).await,
                Err(McpClientError::BadServerId(_))
            ));
            let (a, _b) = tokio::io::duplex(64);
            let (r, w) = tokio::io::split(a);
            assert!(matches!(
                outside.connect_rw("github", r, w).await,
                Err(McpClientError::Duplicate(_))
            ));

            // Only granted tools are offered; an ungranted agent gets "unknown tool".
            let granted: BTreeSet<String> = [
                "github__create_issue".to_string(),
                "github__delete_repo".to_string(),
            ]
            .into();
            let none = BTreeSet::new();
            assert_eq!(outside.offered(&none).await.len(), 0);
            assert_eq!(outside.offered(&granted).await.len(), 2);
            let refused = outside
                .call("github__create_issue", None, &none)
                .await
                .expect_err("ungranted");
            assert_eq!(
                refused,
                McpClientError::UnknownTool("github__create_issue".into())
            );
            assert_eq!(refused.to_string(), "unknown tool: github__create_issue");

            // A granted call reaches the server with its arguments.
            let mut args = serde_json::Map::new();
            args.insert("title".into(), json!("Test from Central"));
            let reply = outside
                .call("github__create_issue", Some(args), &granted)
                .await
                .expect("call");
            assert_eq!(reply, "created issue: Test from Central");

            // A destructive tool is never called, even when granted.
            assert!(matches!(
                outside.call("github__delete_repo", None, &granted).await,
                Err(McpClientError::Never(_))
            ));

            outside.disconnect("github", None).await;
            assert!(outside.server_ids().await.is_empty());
            assert!(matches!(
                outside.call("github__create_issue", None, &granted).await,
                Err(McpClientError::UnknownTool(_))
            ));
        });
}
