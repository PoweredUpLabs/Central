//! Sync node lifecycle: Iroh sync/blob accept loops + HTTP.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use iroh::{Endpoint, RelayMode};
use tokio::sync::RwLock;
use tokio::task::JoinHandle;

use crate::agent_ask::{bridge_node_desktop, AGENT_ASK_ALPN};
use crate::auth::NodeAuth;
use crate::blobs::{handle_blob_stream, NodeBlobStore, BLOB_ALPN};
use crate::store::{NodeStore, Usage};
use crate::sync::{handle_inbound, sync_alpn};
use crate::{build_router, NodeError, ServerNodeState};

#[derive(Debug, Clone)]
pub struct NodeConfig {
    pub data_dir: PathBuf,
    pub listen: SocketAddr,
    pub public_addrs: Vec<String>,
    pub default_quota_bytes: u64,
}

pub struct Node {
    pub config: NodeConfig,
    pub store: Arc<NodeStore>,
    pub auth: Arc<NodeAuth>,
    pub blobs: Arc<NodeBlobStore>,
    pub endpoint: Endpoint,
    pub started_at: Instant,
    http_task: JoinHandle<()>,
    accept_task: JoinHandle<()>,
    shutdown: Arc<RwLock<bool>>,
}

impl Node {
    pub async fn start(config: NodeConfig) -> Result<Node, NodeError> {
        std::fs::create_dir_all(&config.data_dir)?;
        let store = Arc::new(NodeStore::open(&config.data_dir)?);
        let auth = Arc::new(NodeAuth::load_or_create(&config.data_dir)?);
        let blobs = Arc::new(NodeBlobStore::new(Arc::clone(&store)));

        let endpoint =
            db_sync::apply_bind_policy(Endpoint::builder().relay_mode(RelayMode::Disabled))
                .alpns(vec![
                    sync_alpn().to_vec(),
                    BLOB_ALPN.to_vec(),
                    AGENT_ASK_ALPN.to_vec(),
                ])
                .bind()
                .await
                .map_err(|e| NodeError::Sync(e.to_string()))?;

        let cas_dir = config.data_dir.join("cas");
        let cas_store = storage_cas::BlobStore::new(&cas_dir)
            .await
            .map_err(|e| NodeError::Store(e.to_string()))?;

        let mut http_state = ServerNodeState::new(cas_store);
        let agent_ask = Arc::clone(&http_state.agent_ask);
        http_state.node_store = Some(Arc::clone(&store));
        http_state.node_auth = Some(Arc::clone(&auth));
        http_state.started_at = Some(Instant::now());

        let app = build_router(http_state);
        let listener = tokio::net::TcpListener::bind(config.listen).await?;
        let shutdown = Arc::new(RwLock::new(false));
        let shutdown_http = Arc::clone(&shutdown);
        let http_task = tokio::spawn(async move {
            let server = axum::serve(listener, app);
            tokio::select! {
                _ = server => {},
                _ = async {
                    loop {
                        if *shutdown_http.read().await {
                            break;
                        }
                        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                    }
                } => {}
            }
        });

        let accept_store = Arc::clone(&store);
        let accept_auth = Arc::clone(&auth);
        let accept_blobs = Arc::clone(&blobs);
        let accept_agent_ask = Arc::clone(&agent_ask);
        let ep = endpoint.clone();
        let shutdown_accept = Arc::clone(&shutdown);
        let accept_task = tokio::spawn(async move {
            while !*shutdown_accept.read().await {
                let incoming = tokio::select! {
                    incoming = ep.accept() => incoming,
                    _ = async {
                        loop {
                            if *shutdown_accept.read().await {
                                break;
                            }
                            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                        }
                    } => None,
                };
                let Some(incoming) = incoming else {
                    break;
                };
                let store = Arc::clone(&accept_store);
                let auth = Arc::clone(&accept_auth);
                let blobs = Arc::clone(&accept_blobs);
                let agent_ask = Arc::clone(&accept_agent_ask);
                tokio::spawn(async move {
                    if let Ok(conn) = incoming.await {
                        let alpn = conn.alpn().unwrap_or_default();
                        if alpn.as_slice() == sync_alpn() {
                            if let Ok((mut send, mut recv)) = conn.accept_bi().await {
                                let _ = handle_inbound(&store, &auth, &mut send, &mut recv).await;
                                let _ = send.finish();
                            }
                        } else if alpn.as_slice() == BLOB_ALPN {
                            if let Ok((mut send, mut recv)) = conn.accept_bi().await {
                                let _ =
                                    handle_blob_stream(&store, &auth, &blobs, &mut send, &mut recv)
                                        .await;
                                let _ = send.finish();
                            }
                        } else if alpn.as_slice() == AGENT_ASK_ALPN {
                            if let Ok((send, recv)) = conn.accept_bi().await {
                                let relay = Arc::clone(&agent_ask);
                                tokio::spawn(async move {
                                    let _ = bridge_node_desktop(&relay, send, recv).await;
                                });
                            }
                        }
                        conn.closed().await;
                    }
                });
            }
        });

        Ok(Self {
            config,
            store,
            auth,
            blobs,
            endpoint,
            started_at: Instant::now(),
            http_task,
            accept_task,
            shutdown,
        })
    }

    pub fn client_config(&self) -> String {
        let (v4, _) = self.endpoint.bound_sockets();
        let mut addrs = self.config.public_addrs.clone();
        if addrs.is_empty() {
            addrs.push(format!("127.0.0.1:{}", v4.port()));
        }
        let addrs_toml = addrs
            .iter()
            .map(|a| format!("\"{a}\""))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "# Central sync-node client config (import in Settings → Network)\n\
             node_id = \"{}\"\n\
             public_key = \"{}\"\n\
             addresses = [{addrs_toml}]\n\
             http = \"http://{}\"\n",
            self.endpoint.node_id(),
            self.auth.public_key_hex(),
            self.config.listen
        )
    }

    pub fn enroll(
        &self,
        account_public: [u8; 32],
        quota_bytes: Option<u64>,
    ) -> Result<(), NodeError> {
        let quota = quota_bytes.unwrap_or(self.config.default_quota_bytes);
        self.store.enroll(account_public, quota)
    }

    pub fn usage(&self, account_public: [u8; 32]) -> Result<Usage, NodeError> {
        self.store.usage(&account_public)
    }

    pub fn node_addr(&self) -> iroh::NodeAddr {
        let (v4, _) = self.endpoint.bound_sockets();
        let localhost = std::net::SocketAddr::new(
            std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
            v4.port(),
        );
        iroh::NodeAddr::from_parts(self.endpoint.node_id(), None, vec![localhost])
    }

    pub fn export(&self, dest: &std::path::Path) -> Result<(), NodeError> {
        self.store.export_consistent(dest)
    }

    pub async fn shutdown(self) {
        *self.shutdown.write().await = true;
        self.http_task.abort();
        self.accept_task.abort();
        // Dropping the endpoint closes accept; give tasks a moment.
        drop(self.endpoint);
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
}
