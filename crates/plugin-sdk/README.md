# central-plugin-sdk

The plugin SDK for Central. A plugin is one crate with a `plugin.toml` at its root and a
type that implements [`Plugin`]. It fills any of five seams (panel, command bar, status bar,
settings page, MCP tools) with plain data; Central renders it in its own look.

```rust
central_plugin_sdk::export_plugin!(MyPlugin::new);
```

See [`docs/developers/sdk/extension-types.md`](../../docs/developers/sdk/extension-types.md)
for extension types (App, Plugin, Connector, Extension), ownership tiers, and Dewey placement.

## MCP tools

Each [`McpTool`] may set an [`EffectClass`] (`Read`, `Write`, `Outside`, `OutsideDelete`,
`Money`) with [`McpTool::with_effect`]. Omitted or `None` is treated as `Outside`
([`McpTool::effective_effect`]). The AI plugin's MCP server exposes registry tools and
maps `Read` / `Write` to API-key scopes; other classes are refused to keys until the
approval gate lands (#141).

## Setup modals

A plugin that needs a setup (a bank, an account, a key) returns an ordinary panel and
Central shows it in a centred modal (`CVS.PNL.030.001`, CNTRL-F-050). Mark the step with
[`PanelView::step`] and add footer buttons with [`PanelView::footer`]
([`setup::Footer`]: Back, Next, Cancel, Done). Before a footer press Central sends each
changed text field as `Submitted`, so the plugin has what was typed when Next runs. Cancel
always closes the modal; Done closes it unless the plugin opened another panel while
handling it. Open the modal from a command by returning `CommandOutcome::OpenPanel`; the
command shows in Ctrl+K. The Finance plugin's bank setup is the worked example.
