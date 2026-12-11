//! Embedded Central Talk: in-process `voice-server` (same path as `CENTRAL_VOICE_EMBEDDED=1`).

use std::time::Duration;

use central_plugin_ai::voice::ui::spawn_embedded_voice_server;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::Mutex;

/// One global embedded slot in the library — tests must not spawn in parallel.
static EMBEDDED_TEST_LOCK: Mutex<()> = Mutex::const_new(());

#[tokio::test]
async fn embedded_voice_serves_healthz() {
    let _guard = EMBEDDED_TEST_LOCK.lock().await;
    std::env::set_var("VOICE_BIND_ADDR", "127.0.0.1:0");
    let (addr, _handle) = spawn_embedded_voice_server().await.expect("spawn");
    let mut stream = tokio::net::TcpStream::connect(addr).await.expect("connect");
    stream
        .write_all(b"GET /healthz HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
        .await
        .expect("write");
    let mut buf = Vec::new();
    tokio::time::timeout(Duration::from_secs(5), stream.read_to_end(&mut buf))
        .await
        .expect("read timeout")
        .expect("read");
    let text = String::from_utf8_lossy(&buf);
    assert!(text.contains("200"), "expected HTTP 200, got: {text}");
    assert!(text.contains("ok"), "expected health body");
}

#[tokio::test]
async fn embedded_voice_status_includes_connection() {
    let _guard = EMBEDDED_TEST_LOCK.lock().await;
    std::env::set_var("VOICE_BIND_ADDR", "127.0.0.1:0");
    let (addr, _handle) = spawn_embedded_voice_server().await.expect("spawn");
    let json = central_plugin_ai::voice::ui::fetch_voice_status_http(addr)
        .await
        .expect("status");
    assert!(json.get("connection").is_some());
    assert_eq!(
        json["connection"]["how"]["realtime_protocol"].as_str(),
        Some("ws")
    );
    let conn = &json["connection"]["integrations"]["hermes_talk"];
    assert_eq!(conn["talk_provider"].as_str(), Some("unknown"));
}
