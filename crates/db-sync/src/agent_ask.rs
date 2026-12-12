//! Agent ask wire protocol over Iroh (`central/agent-ask/1`, CNTRL-F-019 Part B).

use std::future::Future;

use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

const MAX_FRAME_BYTES: usize = 16 * 1024 * 1024;

pub const AGENT_ASK_ALPN: &[u8] = b"central/agent-ask/1";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AgentAskWire {
    DesktopHello {
        account_hex: String,
    },
    Ask {
        request_id: String,
        agent: String,
        question: String,
    },
    Answer {
        request_id: String,
        answer: String,
    },
    Error {
        request_id: String,
        message: String,
    },
}

/// Desktop loop on the vault machine (AI plugin).
pub async fn run_desktop_session<S, R, F, Fut>(
    account_hex: String,
    send: &mut S,
    recv: &mut R,
    answer: F,
) -> Result<(), String>
where
    S: AsyncWriteExt + Unpin,
    R: AsyncReadExt + Unpin,
    F: Fn(String, String) -> Fut,
    Fut: Future<Output = Result<String, String>>,
{
    framed_write_wire(
        send,
        &AgentAskWire::DesktopHello {
            account_hex: account_hex.clone(),
        },
    )
    .await?;
    loop {
        let msg: AgentAskWire = framed_read_wire(recv).await?;
        match msg {
            AgentAskWire::Ask {
                request_id,
                agent,
                question,
            } => match answer(agent, question).await {
                Ok(answer) => {
                    framed_write_wire(send, &AgentAskWire::Answer { request_id, answer }).await?;
                }
                Err(message) => {
                    framed_write_wire(
                        send,
                        &AgentAskWire::Error {
                            request_id,
                            message,
                        },
                    )
                    .await?;
                }
            },
            _ => return Err("unexpected wire message on desktop session".into()),
        }
    }
}

pub async fn framed_write_wire<W: AsyncWriteExt + Unpin>(
    writer: &mut W,
    msg: &AgentAskWire,
) -> Result<(), String> {
    let bytes = serde_json::to_vec(msg).map_err(|e| e.to_string())?;
    if bytes.len() > MAX_FRAME_BYTES {
        return Err("frame too large".into());
    }
    let len = (bytes.len() as u32).to_be_bytes();
    writer.write_all(&len).await.map_err(|e| e.to_string())?;
    writer.write_all(&bytes).await.map_err(|e| e.to_string())?;
    writer.flush().await.map_err(|e| e.to_string())?;
    Ok(())
}

pub async fn framed_read_wire<R: AsyncReadExt + Unpin>(
    reader: &mut R,
) -> Result<AgentAskWire, String> {
    let mut len_buf = [0u8; 4];
    reader
        .read_exact(&mut len_buf)
        .await
        .map_err(|e| e.to_string())?;
    let len = u32::from_be_bytes(len_buf) as usize;
    if len > MAX_FRAME_BYTES {
        return Err("frame too large".into());
    }
    let mut buf = vec![0u8; len];
    reader
        .read_exact(&mut buf)
        .await
        .map_err(|e| e.to_string())?;
    serde_json::from_slice(&buf).map_err(|e| e.to_string())
}
