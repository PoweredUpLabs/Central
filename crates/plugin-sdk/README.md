# central-plugin-sdk

The plugin SDK for Central. A plugin is one crate with a `plugin.toml` at its root and a
type that implements [`Plugin`]. It fills any of five seams (panel, command bar, status bar,
settings page, MCP tools) with plain data; Central renders it in its own look.

```rust
central_plugin_sdk::export_plugin!(MyPlugin::new);
```

See `docs/developers/plugins.md` in the Central repository for the full guide.
