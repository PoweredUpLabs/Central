//! Phone agent ask relay (`ENG.SRV.040.206.SVR` proposed, CNTRL-F-019 Part B).

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use db_sync::{framed_read_wire, framed_write_wire, AgentAskWire};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::{mpsc, oneshot, Mutex};

pub use db_sync::AGENT_ASK_ALPN;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentAskHttpRequest {
    pub agent: String,
    pub question: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentAskHttpResponse {
    pub answer: String,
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
