use server_node::{build_router, ServerNodeState};
use std::net::SocketAddr;
use storage_cas::BlobStore;
use tracing::info;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let cas_dir = std::env::var("CENTRAL_CAS_DIR").unwrap_or_else(|_| "./data/cas".to_string());
    let bind_addr: SocketAddr = std::env::var("CENTRAL_BIND_ADDR")
        .unwrap_or_else(|_| "0.0.0.0:8080".to_string())
        .parse()?;

    let cas_store = BlobStore::new(&cas_dir).await?;
    let state = ServerNodeState::new(cas_store);
    let app = build_router(state);

    info!("Central server-node listening on {}", bind_addr);
    let listener = tokio::net::TcpListener::bind(bind_addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
