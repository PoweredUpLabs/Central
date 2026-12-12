//! Plugin setup modal (`CVS.PNL.030.001.DSK`, `CVS.PNL.030.201.DSK`, CNTRL-F-050, #263).
//!
//! Draws a plugin's `PanelView` in a centred modal and sends its node events back through the
//! plugin registry on the plugin worker thread. The step header and footer come from the SDK's
//! setup convention ([`central_plugin_sdk::setup`]): one step node and footer buttons.
//!
//! - Typed text is kept here and sent as `Submitted` before the next button or footer press,
//!   so the plugin has it when Next runs. Cancel sends nothing typed.
//! - Cancel always closes the modal. Done closes it unless the plugin opened another panel
//!   while handling the press (the bank setup opens the connected banks list).
//! - A plain panel (no step node) shows in the same frame until the Zone 4 panel host
//!   (`CVS.PNL.010`, #213) exists.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use central_plugin_sdk::setup::{parse_step, Footer, FOOTER, FRAME};
use central_plugin_sdk::{EventKind, NodeKind, PanelEvent, PanelView, Seam};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::plugin_host::UiRequest;
use crate::plugins::PluginRuntime;
use crate::{CentralShell, PluginUiBridge, UiPanelNode};

/// The open modal: which plugin panel, and text typed since the last press.
#[derive(Debug, Clone, Default)]
struct Modal {
    plugin: String,
    panel: String,
    edits: BTreeMap<String, String>,
    /// A plugin call for this modal is running on the worker.
    busy: bool,
    /// Footer buttons of the view on screen, for Esc.
    footer: Vec<Footer>,
}

static MODAL: Mutex<Option<Modal>> = Mutex::new(None);
/// Set when a plugin asks to open a panel while one of the modal's events runs.
static OPENED: AtomicBool = AtomicBool::new(false);

fn modal() -> std::sync::MutexGuard<'static, Option<Modal>> {
    MODAL.lock().unwrap_or_else(|e| e.into_inner())
}

/// What the setup modal shows: the panel split into step, body and footer.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SetupLayout {
    pub title: String,
    pub step: u32,
    pub steps: u32,
    pub step_name: String,
    pub body: Vec<ViewRow>,
    pub footer: Vec<ViewRow>,
}

/// One node, flattened for Slint.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ViewRow {
    pub id: String,
    pub code: String,
    pub value: String,
    pub kind: &'static str,
    pub text: String,
    pub detail: String,
    pub trailing: String,
    pub primary: bool,
    pub on: bool,
    pub options: Vec<String>,
    pub selected: String,
}

/// Splits a panel into the modal's header, body and footer.
pub fn layout(view: &PanelView) -> SetupLayout {
    let mut out = SetupLayout {
        title: view.title.clone(),
        ..SetupLayout::default()
    };
    for node in &view.nodes {
        if let Some((n, total)) = parse_step(&node.id) {
            out.step = n;
            out.steps = total;
            if let NodeKind::Text { text } = &node.kind {
                out.step_name = text.clone();
            }
            continue;
        }
        let (code, value) = node
            .id
            .split_once('@')
            .map(|(c, v)| (c.to_string(), v.to_string()))
            .unwrap_or_else(|| (node.id.clone(), String::new()));
        let mut row = ViewRow {
            id: node.id.clone(),
            code,
            value,
            ..ViewRow::default()
        };
        match &node.kind {
            NodeKind::Heading { text } => {
                row.kind = "heading";
                row.text = text.clone();
            }
            NodeKind::Text { text } => {
                row.kind = "text";
                row.text = text.clone();
            }
            NodeKind::Row {
                title,
                subtitle,
                trailing,
                ..
            } => {
                row.kind = "row";
                row.text = title.clone();
                row.detail = subtitle.clone();
                row.trailing = trailing.clone();
            }
            NodeKind::Button { label, primary } => {
                row.kind = "button";
                row.text = label.clone();
                row.primary = *primary;
            }
            NodeKind::TextInput { placeholder, value } => {
                row.kind = "text-input";
                row.text = value.clone();
                row.detail = placeholder.clone();
            }
            NodeKind::Toggle { label, on } => {
                row.kind = "toggle";
                row.text = label.clone();
                row.on = *on;
            }
            NodeKind::Select {
                label,
                options,
                value,
            } => {
                row.kind = "select";
                row.text = label.clone();
                row.options = options.clone();
                row.selected = value.clone();
            }
            NodeKind::Divider => row.kind = "divider",
            NodeKind::Message { text, .. } => {
                row.kind = "message";
                row.text = text.clone();
            }
            _ => continue,
        }
        if Footer::from_node_id(&node.id).is_some() && row.kind == "button" {
            out.footer.push(row);
        } else {
            out.body.push(row);
        }
    }
    out
}

fn ui_row(row: &ViewRow) -> UiPanelNode {
    UiPanelNode {
        id: row.id.as_str().into(),
        code: row.code.as_str().into(),
        value: row.value.as_str().into(),
        kind: row.kind.into(),
        text: row.text.as_str().into(),
        detail: row.detail.as_str().into(),
        trailing: row.trailing.as_str().into(),
        primary: row.primary,
        on: row.on,
        options: ModelRc::new(VecModel::from(
            row.options
                .iter()
                .map(|o| SharedString::from(o.as_str()))
                .collect::<Vec<_>>(),
        )),
        selected: row.selected.as_str().into(),
    }
}

/// Shows `view` (or an error line) in the modal.
fn publish(window: &CentralShell, plugin: &str, panel: &str, view: Result<PanelView, String>) {
    let bridge = window.global::<PluginUiBridge>();
    let mut shown = match view {
        Ok(view) => layout(&view),
        Err(e) => SetupLayout {
            title: "Plugin".into(),
            body: vec![error_row(&e)],
            footer: vec![ViewRow {
                id: Footer::Cancel.node_id(),
                code: FOOTER.into(),
                value: "cancel".into(),
                kind: "button",
                text: "Close".into(),
                ..ViewRow::default()
            }],
            ..SetupLayout::default()
        },
    };
    if shown.footer.is_empty() {
        // Every modal can be closed with a button; Cancel always closes.
        shown.footer.push(ViewRow {
            id: Footer::Cancel.node_id(),
            code: FOOTER.into(),
            value: "cancel".into(),
            kind: "button",
            text: "Close".into(),
            ..ViewRow::default()
        });
    }
    if let Some(m) = modal().as_mut() {
        m.footer = shown
            .footer
            .iter()
            .filter_map(|r| Footer::from_node_id(&r.id))
            .collect();
    }
    bridge.set_setup_plugin_id(plugin.into());
    bridge.set_setup_panel_id(panel.into());
    bridge.set_setup_title(shown.title.as_str().into());
    bridge.set_setup_step_name(shown.step_name.as_str().into());
    bridge.set_setup_step(shown.step as i32);
    bridge.set_setup_steps(shown.steps as i32);
    bridge.set_setup_nodes(ModelRc::new(VecModel::from(
        shown.body.iter().map(ui_row).collect::<Vec<_>>(),
    )));
    bridge.set_setup_footer(ModelRc::new(VecModel::from(
        shown.footer.iter().map(ui_row).collect::<Vec<_>>(),
    )));
    bridge.set_setup_busy(false);
    bridge.set_setup_open(true);
}

fn error_row(e: &str) -> ViewRow {
    ViewRow {
        id: format!("{FRAME}@error"),
        code: FRAME.into(),
        value: "error".into(),
        kind: "message",
        text: format!("Something went wrong: {e}"),
        ..ViewRow::default()
    }
}

fn close(window: &CentralShell) {
    *modal() = None;
    let bridge = window.global::<PluginUiBridge>();
    bridge.set_setup_open(false);
    bridge.set_setup_busy(false);
    bridge.set_setup_nodes(ModelRc::default());
    bridge.set_setup_footer(ModelRc::default());
}

/// Opens `<plugin>/<panel>` in the modal: fetches its view on the worker, then shows it.
pub fn open(window: &CentralShell, runtime: &'static PluginRuntime, plugin: &str, panel: &str) {
    *modal() = Some(Modal {
        plugin: plugin.to_string(),
        panel: panel.to_string(),
        busy: true,
        ..Modal::default()
    });
    window.global::<PluginUiBridge>().set_setup_busy(true);
    refresh(window, runtime);
}

/// Fetches the open panel's view again and shows it.
fn refresh(window: &CentralShell, runtime: &'static PluginRuntime) {
    let Some(m) = modal().clone() else { return };
    let weak = window.as_weak();
    let (plugin, panel) = (m.plugin.clone(), m.panel.clone());
    runtime.worker().run_then(
        move |host| {
            host.panel_view(&m.plugin, &m.panel)
                .map_err(|e| e.to_string())
        },
        move |view| {
            let still_open = {
                let mut guard = modal();
                match guard.as_mut() {
                    Some(m) if m.plugin == plugin && m.panel == panel => {
                        m.busy = false;
                        true
                    }
                    _ => false,
                }
            };
            if let (true, Some(window)) = (still_open, weak.upgrade()) {
                publish(&window, &plugin, &panel, view);
            }
        },
    );
}

/// Sends one node event, and first the text typed since the last press when it is a press
/// other than Cancel. Then closes the modal or shows the panel the plugin is on now.
pub fn send(
    window: &CentralShell,
    runtime: &'static PluginRuntime,
    node_id: &str,
    kind: EventKind,
) {
    let footer = Footer::from_node_id(node_id);
    let (plugin, panel, typed) = {
        let mut guard = modal();
        let Some(m) = guard.as_mut() else { return };
        if m.busy {
            return;
        }
        let typed = match (&kind, footer) {
            (_, Some(Footer::Cancel)) => {
                m.edits.clear();
                Vec::new()
            }
            (EventKind::Pressed, _) => std::mem::take(&mut m.edits).into_iter().collect(),
            _ => Vec::new(),
        };
        m.busy = true;
        (m.plugin.clone(), m.panel.clone(), typed)
    };
    window.global::<PluginUiBridge>().set_setup_busy(true);
    let mut events: Vec<PanelEvent> = typed
        .into_iter()
        .map(|(id, text)| PanelEvent::new(panel.clone(), id, EventKind::Submitted(text)))
        .collect();
    events.push(PanelEvent::new(panel.clone(), node_id, kind));

    let weak = window.as_weak();
    runtime.worker().run_then(
        move |host| {
            OPENED.store(false, Ordering::SeqCst);
            let mut error = None;
            for event in events {
                if let Err(e) = host.panel_event(&plugin, event) {
                    error = Some(e.to_string());
                }
            }
            let opened = OPENED.swap(false, Ordering::SeqCst);
            let close = match footer {
                Some(Footer::Cancel) => true,
                Some(Footer::Done) => !opened && error.is_none(),
                _ => false,
            };
            if close {
                return (true, String::new(), String::new(), Ok(PanelView::new("")));
            }
            // The plugin may have opened another panel while handling the press.
            let (plugin, panel) = modal()
                .as_ref()
                .map(|m| (m.plugin.clone(), m.panel.clone()))
                .unwrap_or((plugin, panel));
            let view = host.panel_view(&plugin, &panel).map_err(|e| e.to_string());
            let view = match (view, error) {
                (Ok(mut v), Some(e)) => {
                    v = v.node(
                        format!("{FRAME}@error"),
                        NodeKind::Message {
                            author: String::new(),
                            text: format!("Something went wrong: {e}"),
                        },
                    );
                    Ok(v)
                }
                (view, _) => view,
            };
            (false, plugin, panel, view)
        },
        move |(close_it, plugin, panel, view)| {
            let Some(window) = weak.upgrade() else { return };
            if close_it {
                close(&window);
                return;
            }
            if let Some(m) = modal().as_mut() {
                m.busy = false;
            }
            publish(&window, &plugin, &panel, view);
        },
    );
}

/// Esc or a click outside: Cancel when the panel has one, else Done, else just close.
pub fn dismiss(window: &CentralShell, runtime: &'static PluginRuntime) {
    let footer = modal().as_ref().map(|m| m.footer.clone());
    let Some(footer) = footer else {
        close(window);
        return;
    };
    let button = [Footer::Cancel, Footer::Done]
        .into_iter()
        .find(|b| footer.contains(b));
    match button {
        Some(b) => send(window, runtime, &b.node_id(), EventKind::Pressed),
        None => close(window),
    }
}

/// Plugin UI requests that concern the modal. Runs on whatever thread the plugin call ran
/// on, so it only touches the window through the event loop.
pub fn on_request(
    window: slint::Weak<CentralShell>,
    runtime: &'static PluginRuntime,
    req: &UiRequest,
) {
    match req {
        UiRequest::OpenPanel(qualified) => {
            let Some((plugin, panel)) = qualified.split_once('/') else {
                return;
            };
            let during_event = {
                let mut guard = modal();
                match guard.as_mut() {
                    Some(m) if m.busy => {
                        // The event that is running picks the new panel up when it ends.
                        m.plugin = plugin.to_string();
                        m.panel = panel.to_string();
                        m.edits.clear();
                        true
                    }
                    _ => false,
                }
            };
            if during_event {
                OPENED.store(true, Ordering::SeqCst);
                return;
            }
            let (plugin, panel) = (plugin.to_string(), panel.to_string());
            let _ = window.upgrade_in_event_loop(move |w| open(&w, runtime, &plugin, &panel));
        }
        UiRequest::Refresh(Seam::Panel(qualified)) => {
            let matches = modal().as_ref().is_some_and(|m| {
                !m.busy && qualified.split_once('/') == Some((m.plugin.as_str(), m.panel.as_str()))
            });
            if matches {
                let _ = window.upgrade_in_event_loop(move |w| refresh(&w, runtime));
            }
        }
        _ => {}
    }
}

/// Wires the modal's callbacks and the Ctrl+K plugin command rows.
pub fn wire(window: &CentralShell, runtime: &'static PluginRuntime) {
    let bridge = window.global::<PluginUiBridge>();

    let weak = window.as_weak();
    bridge.on_setup_pressed(move |id| {
        if let Some(w) = weak.upgrade() {
            send(&w, runtime, &id, EventKind::Pressed);
        }
    });
    bridge.on_setup_edited(move |id, text| {
        if let Some(m) = modal().as_mut() {
            m.edits.insert(id.to_string(), text.to_string());
        }
    });
    let weak = window.as_weak();
    bridge.on_setup_toggled(move |id, on| {
        if let Some(w) = weak.upgrade() {
            send(&w, runtime, &id, EventKind::Toggled(on));
        }
    });
    let weak = window.as_weak();
    bridge.on_setup_selected(move |id, value| {
        if let Some(w) = weak.upgrade() {
            send(&w, runtime, &id, EventKind::Selected(value.to_string()));
        }
    });
    let weak = window.as_weak();
    bridge.on_setup_dismissed(move || {
        if let Some(w) = weak.upgrade() {
            dismiss(&w, runtime);
        }
    });
    let weak = window.as_weak();
    bridge.on_run_palette_command(move |row| {
        let Some((plugin, command)) = row
            .strip_prefix("cmd:")
            .and_then(|rest| rest.split_once('/'))
        else {
            return;
        };
        if let Some(w) = weak.upgrade() {
            w.global::<PluginUiBridge>()
                .invoke_run_plugin_command(plugin.into(), command.into());
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use central_plugin_sdk::setup::Footer;

    #[test]
    fn layout_splits_step_body_and_footer() {
        let view = PanelView::new("Connect")
            .step(2, 3, "Log in")
            .node("PLG.X.1@a", NodeKind::Text { text: "hi".into() })
            .node("plain", NodeKind::Divider)
            .footer(Footer::Back, "Back", false)
            .footer(Footer::Next, "Next", true);
        let l = layout(&view);
        assert_eq!((l.step, l.steps, l.step_name.as_str()), (2, 3, "Log in"));
        assert_eq!(l.body.len(), 2);
        assert_eq!(
            (l.body[0].code.as_str(), l.body[0].value.as_str()),
            ("PLG.X.1", "a")
        );
        assert_eq!(
            (l.body[1].code.as_str(), l.body[1].value.as_str()),
            ("plain", "")
        );
        let footer: Vec<_> = l.footer.iter().map(|r| r.value.as_str()).collect();
        assert_eq!(footer, ["back", "next"]);
    }
}
