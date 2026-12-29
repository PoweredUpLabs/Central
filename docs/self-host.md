# Self-host a Central sync node

Central's sync node is **one process** with **one data directory**. It stores sealed change envelopes and sealed file chunks, speaks the same Iroh replication protocol as desktop peers (`central/sync/1`), and admits only enrolled accounts. It never holds a space read key and never sees object plaintext (decision D1: behaviour parity, no any-sync wire).

Package / binary names:

- Arch desktop package: `central-desktop` (binary `central`)
- Sync node binary: `central-node` (this document)

## Start

```bash
# From a release image or a local build:
cargo build --release -p server-node --bin central-node

./target/release/central-node serve --data-dir /var/lib/central-node --listen 0.0.0.0:8080
```

Environment overrides (also accepted from a TOML config file via `--config`):

| Variable | Meaning |
|----------|---------|
| `CENTRAL_NODE_DATA_DIR` | Data directory (`node.sqlite`, `blobs/`, `node.key`) |
| `CENTRAL_NODE_LISTEN` / `CENTRAL_BIND_ADDR` | HTTP listen address (default `0.0.0.0:8080`; `127.0.0.1:8080` in dev and test builds, see `CENTRAL_BIND_LOOPBACK`) |
| `CENTRAL_NODE_PUBLIC_ADDRS` | Comma-separated addresses printed into client config |
| `CENTRAL_NODE_QUOTA_BYTES` | Default per-account quota |
| `CENTRAL_CAS_DIR` | Legacy; if it ends with `/cas`, the parent becomes the data dir |

Legacy HTTP routes (blind relay, push notices, reminder wake pings, CAS, intake, NTAG) stay **in memory** for this release and are documented here so operators do not expect them on disk. Persistent state for MVP sync is envelopes, heads, accounts, spaces, and blobs under the data directory. `/health` stays open; other HTTP routes require a signed challenge when the node was started with enrolment auth configured.

## Enroll an account

The node never needs the recovery phrase. Enroll the account public key (32-byte hex from the vault):

```bash
central-node enroll <account-public-hex> --quota-gb 10 --data-dir /var/lib/central-node
```

A device proves itself by signing the node's random challenge with its device key and presenting its account-signed device certificate.

## Hand the client config to the app

```bash
central-node client-config --data-dir /var/lib/central-node
```

Prints a small TOML file with the Iroh node id, addresses, and node public key. Import that file in the desktop app under Settings → Network → Self-hosted (sprint 50).

## Docker Compose

```bash
docker compose -f docker-compose.nas.yml up -d --build
```

One service (`central-node`), one volume (`central_node_data` → `/data`), no MongoDB/Redis/S3, no nginx or tunnel by default.

## Back up

```bash
central-node export /backup/central-node-$(date +%F) --data-dir /var/lib/central-node
```

The export holds a consistent copy of `node.sqlite` (and WAL companions when present) plus `blobs/`. Restore by pointing a new node at that directory as `--data-dir`.

## Upgrade

1. Stop the node.
2. Take an `export` (or snapshot the volume).
3. Replace the `central-node` binary / image.
4. Start with the same data directory. Schema migrations are numbered and apply once on open.

## Health

`GET /health` returns JSON with `status`, `service` (`central`), `version`, and when the persistent store is attached, `uptime_secs` and `store_size_bytes`.
