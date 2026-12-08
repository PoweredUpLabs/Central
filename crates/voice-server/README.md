# voice-server

Thin binary crate around `voice-core`. Serves an OpenAI-Realtime-compatible
WebSocket at `/v1/realtime` for **hermes-talk** with `TALK_PROVIDER=local`.

This crate is **scaffolding only**. The route exists; the protocol is not
implemented.

Copy `.env.example` to `.env` and fill in placeholders. Default bind is
`127.0.0.1:8787`.

```sh
cargo run -p voice-server
```

## Dewey codes

- `VC.LX.AG.010.001` — `/v1/realtime` WebSocket server
- `VC.LX.AG.010.002` — hermes-talk binding (`TALK_PROVIDER=local`)

See [`../README.md`](../README.md) for the full draft address list.
