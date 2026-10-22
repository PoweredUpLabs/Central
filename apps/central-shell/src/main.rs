use tracing::info;
use ui_bridge::create_ui_bridge_channels;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let (_ui_handle, _backend_handle) = create_ui_bridge_channels(32);
    info!("central-shell headless stub initialized (Phase 8 Slint UI hold active)");
}
