# Writing a Central plugin

A plugin is a Rust crate that implements the `Plugin` trait from `central-plugin-sdk`.
Central renders everything a plugin describes with its own components; a plugin never
draws UI itself. The manifest is `plugin.toml`; every id a plugin offers must be listed in
`[contributes]`, or the registry refuses it.

## Manifest

- `[plugin] default_installed = true` installs the plugin on first run. Only a first-party
  build with the `central-plugin-` id prefix honours it; anything else gets a warning and
  stays uninstalled (`ENG.XRT.010.103.COR`).
- `[contributes] widgets = ["…"]` lists the widget ids the plugin may draw
  (`ENG.XRT.010.202.COR`). Widget ids share one namespace with panels, commands and settings
  pages, so a duplicate is refused.
- `[permissions] notify = true` lets the plugin show notices (`ENG.XRT.010.203.COR`).

## Widgets

A widget is drawn on the canvas or in a header bar. Implement `Widgets` and return it from
`Plugin::widgets()`:

- `view(host, widget_id)` returns a `WidgetView`: a title, header and body nodes, and a
  `default_placement` (`Placement::Floating { x, y, w, h }` or `Placement::Header`).
- `on_event(host, event)` receives presses, toggles and the widget's row events
  (`Reordered`, `MenuPicked`).

Nodes added for widgets: `Countdown` (time left on a task, with a pause state), `IconButton`
and `Rows` (a list whose rows can be reordered and carry a menu).

## Host additions

- **Wake timers:** `host.wake_at(id, at_ms)` and `host.cancel_wake(id)`. Central calls
  `Plugin::on_wake(host, id)` when the timer fires. Timers are per plugin.
- **Notices:** `host.notify(Notice::new(title, body, tone).action(id, label))`, needs
  `notify = true`.
- **Own settings:** `host.set_setting(key, value)` saves a non-secret setting. Keys that start
  with `secret.` are refused; store secrets with `set_secret`.
- **Range queries:** `ObjectQuery::of_type("task").between("due_date", from_ms, to_ms)`. The
  plugin must be allowed to read the type.

Hosts that don't support an addition return `HostError::Unsupported`, so a plugin should
handle that result.
