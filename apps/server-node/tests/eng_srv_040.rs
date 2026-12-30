//! Sprint 46 acceptance: ENG.SRV.040.*.SVR

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use db_core::{ObjectType, VaultManager};
use db_sync::{IdentityKeypair, IrohP2pNode, Replicator};
use server_node::{Node, NodeConfig, NodeStore};
use tempfile::tempdir;
use tokio::sync::Mutex;
use vault_keys::{MemoryStore, Phrase};

fn block_on<F: std::future::Future>(fut: F) -> F::Output {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(fut)
}

async fn free_listen() -> SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    addr
}

/// Dewey: `ENG.SRV.040.201.SVR`
#[test]
fn eng_srv_040_201_config_file_and_env_override() {
    block_on(async {
        let dir = tempdir().unwrap();
        let data = dir.path().join("node-data");
        let cfg_path = dir.path().join("node.toml");
        let listen = free_listen().await;
        std::fs::write(
            &cfg_path,
            format!(
                "data_dir = \"{}\"\nlisten = \"127.0.0.1:9\"\ndefault_quota_bytes = 12345\n",
                data.display()
            ),
        )
        .unwrap();

        // Env overrides listen from the file.
        std::env::set_var("CENTRAL_NODE_LISTEN", listen.to_string());
        let config = NodeConfig::load(Some(&cfg_path)).unwrap();
        assert_eq!(config.data_dir, data);
        assert_eq!(config.listen, listen);
        assert_eq!(config.default_quota_bytes, 12345);
        std::env::remove_var("CENTRAL_NODE_LISTEN");

        let node = Node::start(config).await.unwrap();
        assert!(node.store.data_dir.ends_with("node-data"));
        assert!(node.store.data_dir.join("node.sqlite").exists());
        node.shutdown().await;
    });
}

/// Dewey: `ENG.SRV.040.202.SVR`
#[test]
fn eng_srv_040_202_quota_refuses_overflow() {
    block_on(async {
        let dir = tempdir().unwrap();
        let listen = free_listen().await;
        let node = Node::start(NodeConfig {
            data_dir: dir.path().to_path_buf(),
            listen,
            public_addrs: vec![],
            default_quota_bytes: 64,
        })
        .await
        .unwrap();
        let account = [9u8; 32];
        node.enroll(account, Some(64)).unwrap();

        let phrase = Phrase::generate();
        let vault_dir = tempdir().unwrap();
        let store = MemoryStore::new();
        // Build a large sealed envelope via a real vault, then force-put many copies.
        let vault = VaultManager::init_with_phrase(vault_dir.path(), &phrase, &store).unwrap();
        // Use the enrolled account from this vault instead.
        let account = vault.account_public_bytes().unwrap();
        node.enroll(account, Some(200)).unwrap();
        let doc = vault
            .create_object(
                "space-personal-vault",
                ObjectType::Note,
                &"X".repeat(64),
                None,
            )
            .unwrap();
        let envs = vault
            .export_envelopes("space-personal-vault", &doc.id, &[])
            .unwrap();
        assert!(!envs.is_empty());
        // Keep putting until quota trips.
        let mut hit_quota = false;
        for _ in 0..50 {
            // Mutate hash so INSERT OR IGNORE accepts new rows.
            let mut batch = envs.clone();
            for env in &mut batch {
                env.hash[0] ^= 0x5a;
                env.hash[1] = env.hash[1].wrapping_add(1);
                // Keep sealed payload size; signature won't verify on clients, node only stores.
            }
            match node.store.put_envelopes(&account, &batch) {
                Ok(_) => {}
                Err(server_node::NodeError::QuotaExceeded { .. }) => {
                    hit_quota = true;
                    break;
                }
                Err(e) => panic!("unexpected error: {e}"),
            }
        }
        assert!(hit_quota, "quota must refuse overflow");
        node.shutdown().await;
    });
}

/// Dewey: `ENG.SRV.040.203.SVR`
#[test]
fn eng_srv_040_203_export_and_start_from_copy() {
    block_on(async {
        let dir = tempdir().unwrap();
        let listen = free_listen().await;
        let node = Node::start(NodeConfig {
            data_dir: dir.path().join("live"),
            listen,
            public_addrs: vec![],
            default_quota_bytes: 1024 * 1024,
        })
        .await
        .unwrap();
        let account = [3u8; 32];
        node.enroll(account, None).unwrap();
        let export_dir = dir.path().join("backup");
        node.export(&export_dir).unwrap();
        assert!(export_dir.join("node.sqlite").exists());
        node.shutdown().await;

        let listen2 = free_listen().await;
        let restored = Node::start(NodeConfig {
            data_dir: export_dir,
            listen: listen2,
            public_addrs: vec![],
            default_quota_bytes: 1024 * 1024,
        })
        .await
        .unwrap();
        assert!(restored.store.is_enrolled(&account).unwrap());
        restored.shutdown().await;
    });
}

/// Dewey: `ENG.SRV.040.204.SVR`
#[test]
fn eng_srv_040_204_compose_file_is_one_service() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let yaml = std::fs::read_to_string(root.join("docker-compose.nas.yml")).unwrap();
    // One service block under services:, one volume mount, no depends_on.
    assert!(yaml.contains("services:"));
    assert!(
        !yaml.contains("depends_on"),
        "compose must not declare depends_on"
    );
    let service_lines: Vec<_> = yaml
        .lines()
        .filter(|l| {
            let t = l.trim_start();
            t.ends_with(':')
                && !t.starts_with('#')
                && l.starts_with("  ")
                && !l.starts_with("    ")
                && *l != "services:\n"
                && !t.starts_with("version")
        })
        .collect();
    // Top-level keys under services / volumes — count service names.
    let mut in_services = false;
    let mut service_count = 0usize;
    let mut volume_mounts = 0usize;
    for line in yaml.lines() {
        let trimmed = line.trim();
        if trimmed == "services:" {
            in_services = true;
            continue;
        }
        if trimmed == "volumes:" && !line.starts_with(' ') {
            in_services = false;
            continue;
        }
        if in_services
            && line.starts_with("  ")
            && !line.starts_with("    ")
            && trimmed.ends_with(':')
        {
            service_count += 1;
        }
        if trimmed.starts_with("- ") && trimmed.contains(":/data") {
            volume_mounts += 1;
        }
    }
    assert_eq!(service_count, 1, "expected exactly one compose service");
    assert_eq!(volume_mounts, 1, "expected exactly one data volume mount");
    let _ = service_lines;
}

/// Dewey: `ENG.SRV.040.205.SVR`
#[test]
fn eng_srv_040_205_client_config_round_trip() {
    block_on(async {
        let dir = tempdir().unwrap();
        let listen = free_listen().await;
        let node = Node::start(NodeConfig {
            data_dir: dir.path().to_path_buf(),
            listen,
            public_addrs: vec![format!("127.0.0.1:{}", listen.port())],
            // A new vault alone is a little over 1 MiB of changes.
            default_quota_bytes: 16 * 1024 * 1024,
        })
        .await
        .unwrap();
        let phrase = Phrase::generate();
        let vault_dir = tempdir().unwrap();
        let store = MemoryStore::new();
        let vault = VaultManager::init_with_phrase(vault_dir.path(), &phrase, &store).unwrap();
        let account = vault.account_public_bytes().unwrap();
        node.enroll(account, None).unwrap();

        let toml_text = node.client_config();
        let parsed: toml::Value = toml::from_str(&toml_text).unwrap();
        assert!(parsed.get("node_id").and_then(|v| v.as_str()).is_some());
        assert!(parsed.get("public_key").and_then(|v| v.as_str()).is_some());
        assert!(parsed
            .get("addresses")
            .and_then(|v| v.as_array())
            .is_some_and(|a| !a.is_empty()));

        let addr = node.node_addr();
        let iroh = Arc::new(
            IrohP2pNode::spawn(IdentityKeypair::generate())
                .await
                .unwrap(),
        );
        let rep = Replicator::new(Arc::new(Mutex::new(vault)), iroh).await;
        let summary = rep.sync_with(addr).await.unwrap();
        assert!(!summary.spaces_synced.is_empty() || summary.envelopes_sent == 0);
        node.shutdown().await;
    });
}

/// Dewey: `ENG.SRV.040.101.SVR`
#[test]
fn eng_srv_040_101_health_reports_version() {
    block_on(async {
        let dir = tempdir().unwrap();
        let listen = free_listen().await;
        let node = Node::start(NodeConfig {
            data_dir: dir.path().to_path_buf(),
            listen,
            public_addrs: vec![],
            default_quota_bytes: 1024 * 1024,
        })
        .await
        .unwrap();
        tokio::time::sleep(Duration::from_millis(50)).await;
        let url = format!("http://{}/health", node.config.listen);
        let body = tokio::task::spawn_blocking(move || {
            // Minimal HTTP GET without extra deps.
            use std::io::{Read, Write};
            use std::net::TcpStream;
            let mut stream = TcpStream::connect(listen).unwrap();
            stream
                .write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
                .unwrap();
            let mut buf = String::new();
            stream.read_to_string(&mut buf).unwrap();
            buf
        })
        .await
        .unwrap();
        assert!(body.contains("HTTP/1.1 200"));
        assert!(body.contains("\"version\""));
        assert!(
            body.contains("\"service\":\"central\"") || body.contains("\"service\": \"central\"")
        );
        assert!(body.contains("uptime_secs") || body.contains("store_size_bytes"));
        let _ = url;
        node.shutdown().await;
    });
}

#[test]
fn eng_srv_store_open_creates_sqlite() {
    let dir = tempdir().unwrap();
    let store = NodeStore::open(dir.path()).unwrap();
    assert!(dir.path().join("node.sqlite").exists());
    let _ = store;
}
