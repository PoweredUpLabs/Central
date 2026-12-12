//! Phone agent ask relay (`ENG.SRV.040.206.SVR` proposed, CNTRL-F-019 Part B).

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::{mpsc, oneshot, Mutex};

const MAX_FRAME_BYTES: usize = 16 * 1024 * 1024;

pub const AGENT_ASK_ALPN: &[u8] = b"central/agent-ask/1";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentAskHttpRequest {
    pub agent: String,
    pub question: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentAskHttpResponse {
    pub answer: String,
}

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

type BoxAskHandler = Arc<
    dyn Fn(String, String) -> Pin<Box<dyn Future<Output = Result<String, String>> + Send>>
        + Send
        + Sync,
>;

#[derive(Clone, Default)]
pub struct AgentAskRelay {
    inner: Arc<Inner>,
}

struct Inner {
    test_handler: Mutex<Option<BoxAskHandler>>,
    desktop_account: Mutex<Option<String>>,
    desktop_tx: Mutex<Option<mpsc::Sender<DesktopJob>>>,
}

pub struct DesktopJob {
    request_id: String,
    agent: String,
    question: String,
    reply: oneshot::Sender<Result<String, String>>,
}

impl Default for Inner {
    fn default() -> Self {
        Self {
            test_handler: Mutex::new(None),
            desktop_account: Mutex::new(None),
            desktop_tx: Mutex::new(None),
        }
    }
}

impl AgentAskRelay {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn set_test_handler<F, Fut>(&self, handler: F)
    where
        F: Fn(String, String) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<String, String>> + Send + 'static,
    {
        let wrapped: BoxAskHandler =
            Arc::new(move |agent, question| Box::pin(handler(agent, question)));
        *self.inner.test_handler.lock().await = Some(wrapped);
    }

    pub async fn clear_test_handler(&self) {
        *self.inner.test_handler.lock().await = None;
    }

    pub async fn attach_desktop(&self, account_hex: String, tx: mpsc::Sender<DesktopJob>) {
        *self.inner.desktop_account.lock().await = Some(account_hex);
        *self.inner.desktop_tx.lock().await = Some(tx);
    }

    pub async fn ask(
        &self,
        account_hex: &str,
        agent: &str,
        question: &str,
    ) -> Result<String, String> {
        if let Some(handler) = self.inner.test_handler.lock().await.clone() {
            return handler(agent.to_string(), question.to_string()).await;
        }
        let bound = self.inner.desktop_account.lock().await.clone();
        let tx = self.inner.desktop_tx.lock().await.clone();
        let (Some(bound), Some(tx)) = (bound, tx) else {
            return Err(
                "No desktop is connected to run agents. Open Central on your computer.".into(),
            );
        };
        if bound != account_hex {
            return Err("This desktop is connected for a different account.".into());
        }
        let (reply_tx, reply_rx) = oneshot::channel();
        let request_id = uuid::Uuid::new_v4().to_string();
        tx.send(DesktopJob {
            request_id,
            agent: agent.to_string(),
            question: question.to_string(),
            reply: reply_tx,
        })
        .await
        .map_err(|_| "Desktop agent session ended.".to_string())?;
        reply_rx
            .await
            .map_err(|_| "Desktop agent session ended.".to_string())?
    }
}

/// Desktop loop on the vault machine (AI plugin or test harness).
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

/// Node-side: read hello and bridge framed asks to a local job channel.
pub async fn bridge_node_desktop<S, R>(
    relay: &AgentAskRelay,
    mut send: S,
    mut recv: R,
) -> Result<(), String>
where
    S: AsyncWriteExt + Unpin + Send + 'static,
    R: AsyncReadExt + Unpin + Send + 'static,
{
    let hello: AgentAskWire = framed_read_wire(&mut recv).await?;
    let account_hex = match hello {
        AgentAskWire::DesktopHello { account_hex } => account_hex,
        _ => return Err("expected DesktopHello".into()),
    };
    let (job_tx, mut job_rx) = mpsc::channel::<DesktopJob>(8);
    relay.attach_desktop(account_hex, job_tx).await;
    while let Some(job) = job_rx.recv().await {
        let wire = AgentAskWire::Ask {
            request_id: job.request_id.clone(),
            agent: job.agent,
            question: job.question,
        };
        framed_write_wire(&mut send, &wire).await?;
        let reply: AgentAskWire = framed_read_wire(&mut recv).await?;
        let result = match reply {
            AgentAskWire::Answer { request_id, answer } if request_id == job.request_id => {
                Ok(answer)
            }
            AgentAskWire::Error { message, .. } => Err(message),
            other => Err(format!("unexpected reply: {other:?}")),
        };
        let _ = job.reply.send(result);
    }
    Ok(())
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
