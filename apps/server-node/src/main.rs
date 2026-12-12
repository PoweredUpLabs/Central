//! `central-node` CLI: serve, enroll, client-config, usage, export.

use std::path::PathBuf;

mod agent_ask_cli;

use server_node::{Node, NodeConfig, NodeError};

fn print_usage() {
    eprintln!(
        "Central sync node\n\n\
         Usage:\n\
         central-node serve [--config <file>] [--data-dir <dir>] [--listen <addr>]\n\
         central-node enroll <account-public-hex> [--quota-gb N] [--data-dir <dir>]\n\
         central-node client-config [--data-dir <dir>] [--listen <addr>]\n\
         central-node usage <account-public-hex> [--data-dir <dir>]\n\
         central-node export <dir> [--data-dir <dir>]\n\
         central-node agent ask --account <hex> --device-cert <hex> --device-key <hex> --agent <name> \"<question>\" [--node <url>]\n"
    );
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        // Legacy default: serve with CENTRAL_BIND_ADDR / CENTRAL_CAS_DIR.
        args.push("serve".into());
    }

    match args[0].as_str() {
        "serve" => {
            let (config_path, overrides) = parse_serve_args(&args[1..])?;
            let mut config = NodeConfig::load(config_path.as_deref())?;
            apply_overrides(&mut config, &overrides);
            let node = Node::start(config).await?;
            tracing::info!(
                "Central node listening on http://{} (iroh {})",
                node.config.listen,
                node.endpoint.node_id()
            );
            // Block until Ctrl-C.
            tokio::signal::ctrl_c().await?;
            node.shutdown().await;
        }
        "enroll" => {
            let (account_hex, quota_gb, data_dir) = parse_enroll_args(&args[1..])?;
            let account = parse_account_hex(&account_hex)?;
            let mut config = NodeConfig::load(None)?;
            if let Some(dir) = data_dir {
                config.data_dir = dir;
            }
            let quota = quota_gb.map(|g| g.saturating_mul(1024 * 1024 * 1024));
            let store = server_node::NodeStore::open(&config.data_dir)?;
            let _ = server_node::NodeAuth::load_or_create(&config.data_dir)?;
            store.enroll(account, quota.unwrap_or(config.default_quota_bytes))?;
            println!("enrolled {}", account_hex);
        }
        "client-config" => {
            let mut config = NodeConfig::load(None)?;
            apply_overrides(&mut config, &parse_kv_overrides(&args[1..]));
            // Start briefly to bind Iroh and print config, then shut down.
            let node = Node::start(config).await?;
            print!("{}", node.client_config());
            node.shutdown().await;
        }
        "usage" => {
            let account_hex = args.get(1).ok_or("usage requires <account-public-hex>")?;
            let account = parse_account_hex(account_hex)?;
            let mut config = NodeConfig::load(None)?;
            apply_overrides(&mut config, &parse_kv_overrides(&args[2..]));
            let store = server_node::NodeStore::open(&config.data_dir)?;
            let usage = store.usage(&account)?;
            println!(
                "used={} quota={} envelopes={} blobs={}",
                usage.total(),
                usage.quota_bytes,
                usage.envelopes_bytes,
                usage.blobs_bytes
            );
        }
        "agent" => {
            let sub = args.get(1).map(String::as_str).unwrap_or("");
            if sub != "ask" {
                return Err("agent subcommand must be `ask`".into());
            }
            agent_ask_cli::run_agent_ask(&args[2..])?;
        }
        "export" => {
            let dest = args.get(1).ok_or("export requires <dir>")?;
            let mut config = NodeConfig::load(None)?;
            apply_overrides(&mut config, &parse_kv_overrides(&args[2..]));
            let store = server_node::NodeStore::open(&config.data_dir)?;
            store.export_consistent(PathBuf::from(dest).as_path())?;
            println!("exported to {dest}");
        }
        "help" | "-h" | "--help" => print_usage(),
        other => {
            print_usage();
            return Err(format!("unknown command: {other}").into());
        }
    }
    Ok(())
}

fn parse_account_hex(s: &str) -> Result<[u8; 32], NodeError> {
    let bytes = hex::decode(s).map_err(|e| NodeError::Config(e.to_string()))?;
    bytes
        .as_slice()
        .try_into()
        .map_err(|_| NodeError::Config("account public key must be 32 bytes hex".into()))
}

#[derive(Default)]
struct Overrides {
    data_dir: Option<PathBuf>,
    listen: Option<String>,
    public_addrs: Option<Vec<String>>,
}

fn parse_serve_args(args: &[String]) -> Result<(Option<PathBuf>, Overrides), NodeError> {
    let mut config_path = None;
    let mut overrides = Overrides::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--config" => {
                i += 1;
                config_path =
                    Some(PathBuf::from(args.get(i).ok_or_else(|| {
                        NodeError::Config("--config needs a path".into())
                    })?));
            }
            "--data-dir" => {
                i += 1;
                overrides.data_dir =
                    Some(PathBuf::from(args.get(i).ok_or_else(|| {
                        NodeError::Config("--data-dir needs a path".into())
                    })?));
            }
            "--listen" => {
                i += 1;
                overrides.listen = Some(
                    args.get(i)
                        .ok_or_else(|| NodeError::Config("--listen needs an addr".into()))?
                        .clone(),
                );
            }
            other => {
                return Err(NodeError::Config(format!("unknown serve flag: {other}")));
            }
        }
        i += 1;
    }
    Ok((config_path, overrides))
}

fn parse_enroll_args(args: &[String]) -> Result<(String, Option<u64>, Option<PathBuf>), NodeError> {
    let account = args
        .first()
        .cloned()
        .ok_or_else(|| NodeError::Config("enroll needs <account-public-hex>".into()))?;
    let mut quota_gb = None;
    let mut data_dir = None;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--quota-gb" => {
                i += 1;
                let n: u64 = args
                    .get(i)
                    .ok_or_else(|| NodeError::Config("--quota-gb needs N".into()))?
                    .parse()
                    .map_err(|e| NodeError::Config(format!("--quota-gb: {e}")))?;
                quota_gb = Some(n);
            }
            "--data-dir" => {
                i += 1;
                data_dir =
                    Some(PathBuf::from(args.get(i).ok_or_else(|| {
                        NodeError::Config("--data-dir needs a path".into())
                    })?));
            }
            other => {
                return Err(NodeError::Config(format!("unknown enroll flag: {other}")));
            }
        }
        i += 1;
    }
    Ok((account, quota_gb, data_dir))
}

fn parse_kv_overrides(args: &[String]) -> Overrides {
    let mut overrides = Overrides::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--data-dir" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    overrides.data_dir = Some(PathBuf::from(v));
                }
            }
            "--listen" => {
                i += 1;
                if let Some(v) = args.get(i) {
                    overrides.listen = Some(v.clone());
                }
            }
            _ => {}
        }
        i += 1;
    }
    overrides
}

fn apply_overrides(config: &mut NodeConfig, overrides: &Overrides) {
    if let Some(dir) = &overrides.data_dir {
        config.data_dir = dir.clone();
    }
    if let Some(listen) = &overrides.listen {
        if let Ok(addr) = listen.parse() {
            config.listen = addr;
        }
    }
    if let Some(addrs) = &overrides.public_addrs {
        config.public_addrs = addrs.clone();
    }
}
