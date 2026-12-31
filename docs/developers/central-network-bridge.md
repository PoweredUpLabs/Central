# Central Network bridge (client)

Central Network is the opt-in online identity for marketplace publishing, community
hubs, and future network services. It is **not** a sign-in to Central itself.

## User-facing copy

- First-time: **Join Central Network**
- Return visits: **Connect to Central Network**
- Never: "Log in to Central", "marketplace account", or similar.

## Shell integration (#1137)

Use `ui_bridge::central_network`:

| Need | API |
| --- | --- |
| Has this vault joined? | `CentralNetworkBridge::status(vault)` → `NotJoined` or `Joined { username }` |
| Show vault ID in the dialog | `CentralNetworkBridge::vault_id(vault)` (hex, derived from the key; phrase never sent) |
| Live username check | `bridge.check_username(input)` before submit |
| Submit Join | `bridge.join(vault, username, issued_at_ms)` |
| Persisted username property | `central_network_username` on `system/account-settings` |

Construct the bridge with `CentralNetworkBridge::new(registry)`. Until Bedrock exposes a
production registry URL, use `MockCentralNetworkRegistry` in tests and wire a future
`HttpCentralNetworkRegistry` when the endpoint exists.

## Registry contract (Bedrock)

`POST` body shape: `CentralNetworkRegisterPayload` (JSON), signed with the network
signing key derived from the vault key (`ENG.NET.110.201.COR`). The server binds
`username` → `vault_id` and rejects duplicates. Verification uses the same message
layout as `verify_register_payload` in `crates/ui-bridge/src/central_network.rs`.

No production base URL is defined in this repo yet.