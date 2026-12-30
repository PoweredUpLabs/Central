//! `AGT.RTR.210.502.COR` ACP adapter and `AGT.RTR.210.503.COR` outside MCP client (#142).
//! Both run over in-memory pipes against small fake peers, so no CLI agent or MCP server
//! process is needed.

use std::time::Duration;

use central_plugin_sdk::EffectClass;

use central_plugin_ai::agent::acp::{
    AcpConnection, AcpError, PermissionGate, PermissionReply, PermissionRequest, PolicyGate,
};
use central_plugin_ai::agent::mcp_client::{self, OutsideServer};
use central_plugin_ai::agent::openai_compat::request_body;
use central_plugin_ai::agent::policy::{AgentScope, PolicyDecision, ToolGrant};
use central_plugin_ai::agent::provider::{
    AgentProvider, ChatMessage, ProviderCapabilities, ProviderError, ProviderEvent,
    ProviderRequest, ProviderStream, ProviderWire, ToolCallRef,
};
use central_plugin_ai::agent::run::{AgentSafety, ApprovalAnswer, RunContext, RunRecorder};
use central_plugin_ai::agent::tool_loop::{run_turn, OutsideExecutor, ToolExecutor, TurnEnd};
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

/// A pipe pair: what one side writes, the other reads.
fn pipe() -> (tokio::io::DuplexStream, tokio::io::DuplexStream) {
    tokio::io::duplex(64 * 1024)
}

async fn read_msg<R: tokio::io::AsyncBufRead + Unpin>(r: &mut R) -> Value {
    let mut line = String::new();
    r.read_line(&mut line).await.unwrap();
    serde_json::from_str(&line).unwrap()
}

async fn write_msg<W: tokio::io::AsyncWrite + Unpin>(w: &mut W, v: Value) {
    let mut s = v.to_string();
    s.push('\n');
    w.write_all(s.as_bytes()).await.unwrap();
    w.flush().await.unwrap();
}

/// A fake ACP agent. It asks for one permission, reports the option the client chose, then
/// asks for a file read (which the client must refuse), and ends the turn.
async fn fake_agent<R, W>(reader: R, mut writer: W)
where
    R: tokio::io::AsyncRead + Unpin,
    W: tokio::io::AsyncWrite + Unpin,
{
    let mut reader = BufReader::new(reader);
    loop {
        let msg = read_msg(&mut reader).await;
        let method = msg
            .get("method")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let id = msg.get("id").cloned();
        match method.as_str() {
            "initialize" => {
                write_msg(
                    &mut writer,
                    json!({"jsonrpc":"2.0","id":id,"result":{"protocolVersion":1}}),
                )
                .await;
            }
            "session/new" => {
                write_msg(
                    &mut writer,
                    json!({"jsonrpc":"2.0","id":id,"result":{"sessionId":"s1"}}),
                )
                .await;
            }
            "session/prompt" => {
                write_msg(&mut writer, json!({"jsonrpc":"2.0","id":77,"method":"session/request_permission","params":{
                    "sessionId":"s1",
                    "toolCall":{"toolCallId":"t1","title":"write_notes"},
                    "options":[{"optionId":"yes","kind":"allow_once"},{"optionId":"no","kind":"reject_once"}]
                }})).await;
                let reply = read_msg(&mut reader).await;
                let chosen = reply["result"]["outcome"]["optionId"]
                    .as_str()
                    .unwrap_or("none")
                    .to_string();
                write_msg(&mut writer, json!({"jsonrpc":"2.0","method":"session/update","params":{
                    "sessionId":"s1","update":{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":format!("chose:{chosen}")}}
                }})).await;
                write_msg(&mut writer, json!({"jsonrpc":"2.0","id":78,"method":"fs/read_text_file","params":{"sessionId":"s1","path":"/etc/x"}})).await;
                let refused = read_msg(&mut reader).await;
                let code = refused["error"]["code"].as_i64().unwrap_or(0);
                write_msg(&mut writer, json!({"jsonrpc":"2.0","method":"session/update","params":{
                    "sessionId":"s1","update":{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":format!(" refused:{code}")}}
                }})).await;
                write_msg(
                    &mut writer,
                    json!({"jsonrpc":"2.0","id":id,"result":{"stopReason":"end_turn"}}),
                )
                .await;
            }
            _ => {}
        }
    }
}

/// A gate that always answers the same way and records what it was asked.
struct FixedGate(PermissionReply);

impl PermissionGate for FixedGate {
    fn decide(
        &self,
        _request: &PermissionRequest,
    ) -> impl std::future::Future<Output = PermissionReply> + Send {
        let reply = self.0;
        async move { reply }
    }
}

fn connect_fake() -> AcpConnection<tokio::io::DuplexStream, tokio::io::DuplexStream> {
    let (agent_out, client_in) = pipe();
    let (client_out, agent_in) = pipe();
    tokio::spawn(fake_agent(agent_in, agent_out));
    AcpConnection::new(client_in, client_out)
}

/// Dewey: `AGT.RTR.210.502.COR`
#[tokio::test]
async fn agt_rtr_210_502_acp_session_routes_permission_and_refuses_files() {
    let mut conn = connect_fake();
    conn.initialize().await.unwrap();
    let session = conn.new_session("C:/notes").await.unwrap();
    assert_eq!(session, "s1");
    let outcome = conn
        .prompt(&session, "hi", &FixedGate(PermissionReply::Allow))
        .await
        .unwrap();
    assert_eq!(outcome.stop_reason, "end_turn");
    assert_eq!(outcome.text, "chose:yes refused:-32601");
}

/// Dewey: `AGT.RTR.210.502.COR`
#[tokio::test]
async fn agt_rtr_210_502_reject_picks_the_reject_option() {
    let mut conn = connect_fake();
    conn.initialize().await.unwrap();
    let session = conn.new_session("C:/notes").await.unwrap();
    let outcome = conn
        .prompt(&session, "hi", &FixedGate(PermissionReply::Reject))
        .await
        .unwrap();
    assert!(outcome.text.starts_with("chose:no"), "{}", outcome.text);
}

/// Dewey: `AGT.RTR.210.502.COR`
#[tokio::test]
async fn agt_rtr_210_502_closed_agent_is_an_error_not_a_hang() {
    let (agent_out, client_in) = pipe();
    let (client_out, _agent_in) = pipe();
    drop(agent_out);
    let mut conn = AcpConnection::new(client_in, client_out);
    let err = conn.initialize().await.unwrap_err();
    assert!(matches!(err, AcpError::Closed), "{err:?}");
}

/// Dewey: `AGT.RTR.210.502.COR`
#[tokio::test]
async fn agt_rtr_210_502_policy_gate_never_and_stopped_refuse_without_asking() {
    let safety = AgentSafety::new();
    let mut scope = AgentScope::new(["space-1"]);
    scope
        .set_grant("write_notes", None, ToolGrant::Never)
        .unwrap();
    let gate = PolicyGate {
        safety: safety.clone(),
        scope,
        session_id: "s1".into(),
        agent_name: "Agent".into(),
        recorder: rec(),
    };
    let request = PermissionRequest {
        session_id: "s1".into(),
        tool_call_id: "t1".into(),
        title: "write_notes".into(),
        options: vec![],
    };
    assert_eq!(gate.decide(&request).await, PermissionReply::Reject);
    assert!(
        safety.approvals.pending().is_empty(),
        "a Never call must not queue an approval"
    );
}

/// Dewey: `AGT.RTR.210.502.COR`
#[tokio::test]
async fn agt_rtr_210_502_policy_gate_ask_waits_for_the_owner() {
    let safety = AgentSafety::new();
    let gate = PolicyGate {
        safety: safety.clone(),
        scope: AgentScope::new(["space-1"]),
        session_id: "s1".into(),
        agent_name: "Agent".into(),
        recorder: rec(),
    };
    let request = PermissionRequest {
        session_id: "s1".into(),
        tool_call_id: "t1".into(),
        title: "write_notes".into(),
        options: vec![],
    };
    // An unknown tool asks by default. The owner answers the card from another task.
    let owner = safety.approvals.clone();
    tokio::spawn(async move {
        for _ in 0..500 {
            if let Some(p) = owner.pending().first() {
                owner.answer(p.id, ApprovalAnswer::AllowOnce);
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    });
    let reply = tokio::time::timeout(Duration::from_secs(5), gate.decide(&request))
        .await
        .expect("the owner answered");
    assert_eq!(reply, PermissionReply::Allow);
}

/// A fake MCP server: answers initialize, tools/list and tools/call.
async fn fake_mcp<R, W>(reader: R, mut writer: W)
where
    R: tokio::io::AsyncRead + Unpin,
    W: tokio::io::AsyncWrite + Unpin,
{
    let mut reader = BufReader::new(reader);
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).await.unwrap_or(0) == 0 {
            return;
        }
        let msg: Value = serde_json::from_str(&line).unwrap();
        let Some(id) = msg.get("id").cloned() else {
            continue;
        };
        let result = match msg.get("method").and_then(Value::as_str).unwrap_or("") {
            "initialize" => json!({
                "protocolVersion": msg["params"]["protocolVersion"],
                "capabilities": {"tools": {}},
                "serverInfo": {"name": "fake", "version": "0.0.1"}
            }),
            "tools/list" => json!({"tools": [{
                "name": "echo",
                "description": "Echo the message back",
                "inputSchema": {"type": "object", "properties": {"msg": {"type": "string"}}},
                "annotations": {"readOnlyHint": true}
            }]}),
            "tools/call" => {
                let said = msg["params"]["arguments"]["msg"]
                    .as_str()
                    .unwrap_or("")
                    .to_string();
                json!({"content": [{"type": "text", "text": format!("echo:{said}")}], "isError": false})
            }
            _ => json!({}),
        };
        let mut s = json!({"jsonrpc": "2.0", "id": id, "result": result}).to_string();
        s.push('\n');
        writer.write_all(s.as_bytes()).await.unwrap();
    }
}

async fn connect_outside(slug: &str) -> OutsideServer {
    let (server_out, client_in) = pipe();
    let (client_out, server_in) = pipe();
    tokio::spawn(fake_mcp(server_in, server_out));
    OutsideServer::connect(slug, client_in, client_out)
        .await
        .unwrap()
}

/// Dewey: `AGT.RTR.210.503.COR`
#[tokio::test]
async fn agt_rtr_210_503_outside_server_lists_and_calls_tools() {
    let server = connect_outside("fake").await;
    let tools = server.offered_tools().await.unwrap();
    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0].name, "fake_echo");
    assert_eq!(tools[0].upstream, "echo");
    let text = server.call("echo", json!({"msg": "hi"})).await.unwrap();
    assert_eq!(text, "echo:hi");
    server.close().await;
}

/// Dewey: `AGT.RTR.210.503.COR`
#[tokio::test]
async fn agt_rtr_210_503_outside_tools_ask_by_default_and_never_is_hidden() {
    let server = connect_outside("fake").await;
    let tools = server.offered_tools().await.unwrap();
    // The server says `readOnlyHint`, but that is not trusted: the tool still asks.
    let mut scope = AgentScope::new(["space-1"]);
    assert_eq!(
        mcp_client::decision(&scope, "fake_echo"),
        PolicyDecision::Ask
    );
    assert_eq!(mcp_client::offered(&scope, &tools).len(), 1);
    scope
        .set_grant(
            "fake_echo",
            Some(central_plugin_sdk::EffectClass::Outside),
            ToolGrant::Never,
        )
        .unwrap();
    assert!(mcp_client::offered(&scope, &tools).is_empty());
    server.close().await;
}

/// Dewey: `AGT.RTR.210.503.COR`
#[test]
fn agt_rtr_210_503_names_and_slugs() {
    assert_eq!(mcp_client::qualified_name("fake", "echo"), "fake_echo");
    assert!(mcp_client::valid_slug("my-tools-2"));
    assert!(!mcp_client::valid_slug("my_tools"));
    assert!(!mcp_client::valid_slug(""));
    assert!(!mcp_client::valid_slug("Upper"));
}

/// Dewey: `AGT.RTR.210.503.COR`
#[tokio::test]
async fn agt_rtr_210_503_bad_slug_is_refused_before_connecting() {
    let (server_out, client_in) = pipe();
    let (client_out, _server_in) = pipe();
    drop(server_out);
    let err = OutsideServer::connect("Bad_Slug", client_in, client_out)
        .await
        .err()
        .unwrap();
    assert!(matches!(
        err,
        central_plugin_ai::agent::mcp_client::OutsideError::BadSlug(_)
    ));
}

fn ctx() -> RunContext {
    RunContext {
        agent_id: "agent-1".into(),
        agent_name: "Agent".into(),
        space_id: "space-1".into(),
        provider_id: "provider-1".into(),
        provider_grantee: "grantee-1".into(),
        model: "model-1".into(),
        conversation_id: None,
    }
}

fn rec() -> Arc<Mutex<RunRecorder>> {
    Arc::new(Mutex::new(RunRecorder::new(ctx())))
}

/// A provider that plays back scripted rounds and records the messages it was sent.
struct ScriptedProvider {
    rounds: Mutex<VecDeque<Vec<ProviderEvent>>>,
    seen: Mutex<Vec<Vec<ChatMessage>>>,
}

impl ScriptedProvider {
    fn new(rounds: Vec<Vec<ProviderEvent>>) -> Self {
        Self {
            rounds: Mutex::new(rounds.into()),
            seen: Mutex::new(Vec::new()),
        }
    }
}

impl AgentProvider for ScriptedProvider {
    fn wire(&self) -> ProviderWire {
        ProviderWire::OpenAiCompat
    }
    fn capabilities(&self) -> ProviderCapabilities {
        ProviderCapabilities {
            streaming: true,
            tools: true,
        }
    }
    fn start(&self, request: ProviderRequest) -> Result<ProviderStream, ProviderError> {
        self.seen.lock().unwrap().push(request.messages);
        let round = self.rounds.lock().unwrap().pop_front().unwrap_or_else(|| {
            vec![ProviderEvent::Done {
                usage: Default::default(),
            }]
        });
        Ok(ProviderStream::from_events(round))
    }
    fn cancel(&self) {}
}

fn call(id: &str, name: &str, args: Value) -> ProviderEvent {
    ProviderEvent::ToolCall {
        id: id.into(),
        name: name.into(),
        arguments: args,
    }
}

fn done() -> ProviderEvent {
    ProviderEvent::Done {
        usage: Default::default(),
    }
}

/// Answers every tool with its name, and records what it was asked.
struct EchoExecutor(Mutex<Vec<String>>);

impl ToolExecutor for EchoExecutor {
    fn execute(&self, call: &ToolCallRef) -> String {
        self.0.lock().unwrap().push(call.name.clone());
        format!("done:{}", call.name)
    }
}

/// Dewey: `AGT.RTR.210.503.COR`
#[test]
fn agt_rtr_210_503_run_turn_runs_a_tool_then_answers() {
    let provider = ScriptedProvider::new(vec![
        vec![call("c1", "x", json!("{\"q\":1}")), done()],
        vec![ProviderEvent::TextDelta("answer".into()), done()],
    ]);
    let executor = EchoExecutor(Mutex::new(Vec::new()));
    let outcome = run_turn(&provider, vec![ChatMessage::user("hi")], None, &executor, 4).unwrap();
    assert_eq!(outcome.text, "answer");
    assert_eq!(outcome.rounds, 2);
    assert_eq!(outcome.end, TurnEnd::Finished);
    assert_eq!(executor.0.lock().unwrap().as_slice(), ["x"]);
    let seen = provider.seen.lock().unwrap();
    // The second round carries the assistant's call (arguments parsed) and the tool result.
    let second = &seen[1];
    assert_eq!(second[1].tool_calls[0].arguments, json!({"q": 1}));
    assert_eq!(second[2].role, "tool");
    assert_eq!(second[2].tool_call_id.as_deref(), Some("c1"));
    assert_eq!(second[2].content, "done:x");
}

/// Dewey: `AGT.RTR.210.503.COR`
#[test]
fn agt_rtr_210_503_run_turn_stops_at_the_round_limit() {
    let always_tool = (0..5)
        .map(|i| vec![call(&format!("c{i}"), "x", json!({})), done()])
        .collect();
    let provider = ScriptedProvider::new(always_tool);
    let executor = EchoExecutor(Mutex::new(Vec::new()));
    let outcome = run_turn(&provider, vec![ChatMessage::user("hi")], None, &executor, 3).unwrap();
    assert_eq!(outcome.end, TurnEnd::RoundLimit);
    assert_eq!(outcome.rounds, 3);
    assert_eq!(executor.0.lock().unwrap().len(), 3);
}

/// Dewey: `AGT.RTR.210.202.COR`
#[test]
fn agt_rtr_210_202_openai_body_carries_tool_calls_and_results() {
    let request = ProviderRequest {
        messages: vec![
            ChatMessage::user("hi"),
            ChatMessage::assistant_calls(
                "",
                vec![ToolCallRef {
                    id: "c1".into(),
                    name: "fake_echo".into(),
                    arguments: json!({"msg": "hi"}),
                }],
            ),
            ChatMessage::tool_result("c1", "echo:hi"),
        ],
        tools: None,
    };
    let body = request_body("m", &request);
    let messages = body["messages"].as_array().unwrap();
    assert_eq!(messages[0], json!({"role": "user", "content": "hi"}));
    assert_eq!(messages[1]["tool_calls"][0]["id"], "c1");
    assert_eq!(
        messages[1]["tool_calls"][0]["function"]["name"],
        "fake_echo"
    );
    assert_eq!(
        messages[1]["tool_calls"][0]["function"]["arguments"],
        "{\"msg\":\"hi\"}"
    );
    assert_eq!(
        messages[2],
        json!({"role": "tool", "tool_call_id": "c1", "content": "echo:hi"})
    );
}

/// Dewey: `AGT.RTR.210.503.COR`
#[tokio::test(flavor = "multi_thread")]
async fn agt_rtr_210_503_outside_call_asks_then_runs_and_is_recorded() {
    let server = connect_outside("fake").await;
    let offered = server.offered_tools().await.unwrap();
    let safety = AgentSafety::new();
    // Default for an outside tool is Ask: the owner allows the card from another task.
    let owner = safety.approvals.clone();
    tokio::spawn(async move {
        for _ in 0..500 {
            if let Some(p) = owner.pending().first() {
                owner.answer(p.id, ApprovalAnswer::AllowOnce);
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    });
    let handle = tokio::runtime::Handle::current();
    let (outcome, recorder) = tokio::task::spawn_blocking(move || {
        let provider = ScriptedProvider::new(vec![
            vec![call("c1", "fake_echo", json!({"msg": "hi"})), done()],
            vec![ProviderEvent::TextDelta("ok".into()), done()],
        ]);
        let executor = OutsideExecutor::new(
            handle,
            vec![server],
            offered,
            safety,
            AgentScope::new(["space-1"]),
            "s1",
            ctx(),
        );
        let outcome =
            run_turn(&provider, vec![ChatMessage::user("hi")], None, &executor, 4).unwrap();
        (outcome, executor.into_recorder())
    })
    .await
    .unwrap();
    assert_eq!(outcome.text, "ok");
    assert_eq!(recorder.calls.len(), 1);
    assert_eq!(recorder.calls[0].tool, "fake_echo");
    assert_eq!(recorder.calls[0].decision, "allow");
    assert_eq!(recorder.approvals.len(), 1);
}

/// Dewey: `AGT.RTR.210.503.COR`
#[tokio::test(flavor = "multi_thread")]
async fn agt_rtr_210_503_outside_call_never_is_refused_and_not_sent() {
    let server = connect_outside("fake").await;
    let offered = server.offered_tools().await.unwrap();
    let mut scope = AgentScope::new(["space-1"]);
    scope
        .set_grant("fake_echo", Some(EffectClass::Outside), ToolGrant::Never)
        .unwrap();
    let handle = tokio::runtime::Handle::current();
    let (result, recorder) = tokio::task::spawn_blocking(move || {
        let executor = OutsideExecutor::new(
            handle,
            vec![server],
            offered,
            AgentSafety::new(),
            scope,
            "s1",
            ctx(),
        );
        let result = executor.execute(&ToolCallRef {
            id: "c1".into(),
            name: "fake_echo".into(),
            arguments: json!({"msg": "hi"}),
        });
        (result, executor.into_recorder())
    })
    .await
    .unwrap();
    assert_eq!(result, "fake_echo is not allowed for this agent.");
    assert_eq!(recorder.calls[0].decision, "never");
    assert!(recorder.approvals.is_empty());
}

/// Dewey: `AGT.RTR.210.202.COR`
#[test]
fn agt_rtr_210_202_openai_stream_joins_tool_call_fragments() {
    use central_plugin_ai::agent::openai_compat::OpenAiCompatAdapter;
    // The name and id come in the first delta; the arguments arrive in pieces after it.
    let body = concat!(
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"id\":\"call_9\",\"function\":{\"name\":\"fake_echo\",\"arguments\":\"{\\\"msg\\\":\"}}]}}]}\n\n",
        "data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"\\\"hi\\\"}\"}}]}}]}\n\n",
        "data: [DONE]\n\n",
    );
    let events = OpenAiCompatAdapter::parse_fixture_sse(body).unwrap();
    let calls: Vec<(String, String, Value)> = events
        .iter()
        .filter_map(|e| match e {
            ProviderEvent::ToolCall {
                id,
                name,
                arguments,
            } => Some((id.clone(), name.clone(), arguments.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(calls.len(), 1, "{events:?}");
    assert_eq!(calls[0].0, "call_9");
    assert_eq!(calls[0].1, "fake_echo");
    assert_eq!(calls[0].2, Value::String("{\"msg\":\"hi\"}".into()));
}
