# Web app releases

**Dewey:** platform `WEB` · proposed `ENG.OPS.060.107.WEB`

**Status:** Stub. There is no web build yet.

## What goes here

Packaging for Central on the web. Per `docs/rules/agent-mandate.md` and
`docs/ARCHITECTURE.md`, public web surfaces are pure-Rust server-side rendering
(Axum + Askama) from the shared crates, with Slint compiled to WebAssembly only
for optional interactive islands. So this folder will hold the build and deploy
files for that server and its static assets.

## Release files (planned)

| File | What it is |
| --- | --- |
| `central-web-vYY.MM.DDbX-x86_64-linux.tar.gz` | Server binary plus static assets (CSS, Wasm islands) |

It may also ship inside the Docker image instead of on its own. Built files will
land in `releases/<stamp>/web/`. The name is a proposal until it is added to
`docs/versioning/versioning.md`.

## Next steps

- Decide whether the web app runs on its own or inside `apps/server-node`.
- Add the `tokens.css` output from `tokens.json` once that codegen exists.
