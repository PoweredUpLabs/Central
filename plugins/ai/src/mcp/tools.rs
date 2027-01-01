//! Tool calls over the shared `*_for_key` helpers in `local-api`, so MCP and
//! HTTP return the same rows for the same key.

use std::collections::{BTreeMap, HashSet};

use central_plugin_sdk::RegisteredMcpTool;
use db_core::{LocalApiKey, VaultManager};
use local_api::routes;
use serde_json::{json, Value};

use super::schema::{self, ToolDef};

/// Outcome of one call. `Err` is a tool failure (shown to the model as
/// `isError: true`), not a protocol error. The status says whether the key
/// was refused (403) or the call failed for another reason.
pub type ToolResult = Result<Value, routes::KeyFailure>;

fn s<'a>(args: &'a Value, key: &str) -> &'a str {
    args.get(key).and_then(Value::as_str).unwrap_or("")
}

fn bad(detail: impl ToString) -> routes::KeyFailure {
    (axum::http::StatusCode::BAD_REQUEST, detail.to_string())
}

/// Object or Space the call targets, for the audit log.
pub fn target_of(args: &Value) -> Option<String> {
    ["object_id", "task_id", "view_id", "space_id"]
        .iter()
        .find_map(|k| args.get(*k).and_then(Value::as_str))
        .map(str::to_string)
}

/// Run a tool. The caller has already checked the name, schema and scope.
pub fn call(vault: &VaultManager, key: &LocalApiKey, def: &ToolDef, args: &Value) -> ToolResult {
    match def.name {
        "list_spaces" => {
            let needle = s(args, "name_contains").to_lowercase();
            let rows: Vec<Value> = routes::list_spaces_for_key(vault, key)?
                .into_iter()
                .filter(|row| {
                    needle.is_empty()
                        || row["name"]
                            .as_str()
                            .is_some_and(|n| n.to_lowercase().contains(&needle))
                })
                .collect();
            Ok(json!({ "spaces": rows }))
        }
        "search" => Ok(json!({ "hits": routes::search_for_key(vault, key, s(args, "query"))? })),
        "get_object" => routes::get_object_for_key(vault, key, s(args, "object_id")),
        "create_object" => {
            let ty = args
                .get("object_type")
                .and_then(Value::as_str)
                .filter(|t| !t.trim().is_empty())
                .unwrap_or("page");
            routes::create_object_for_key(
                vault,
                key,
                s(args, "space_id"),
                ty,
                s(args, "title"),
                args.get("status").and_then(Value::as_str),
            )
        }
        "update_properties" => {
            let map: BTreeMap<String, Value> =
                serde_json::from_value(args["properties"].clone()).map_err(bad)?;
            routes::update_properties_for_key(vault, key, s(args, "object_id"), &map)
        }
        "list_views" => {
            Ok(json!({ "views": routes::list_views_for_key(vault, key, s(args, "space_id"))? }))
        }
        "query_view" => routes::query_view_for_key(vault, key, s(args, "view_id")),
        "list_types" => {
            Ok(json!({ "types": routes::list_types_for_key(vault, key, s(args, "space_id"))? }))
        }
        "list_properties" => Ok(
            json!({ "properties": routes::list_properties_for_key(vault, key, s(args, "space_id"))? }),
        ),
        "create_task" => routes::create_task_for_key(
            vault,
            key,
            s(args, "space_id"),
            s(args, "title"),
            args.get("due"),
            args.get("done").and_then(Value::as_bool),
        ),
        "complete_task" => routes::complete_task_for_key(
            vault,
            key,
            s(args, "task_id"),
            args.get("done").and_then(Value::as_bool).unwrap_or(true),
        ),
        "link_objects" => {
            let targets: Vec<String> = args["target_ids"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect();
            routes::link_objects_for_key(
                vault,
                key,
                s(args, "object_id"),
                s(args, "property_key"),
                &targets,
            )
        }
        "append_note" => {
            routes::append_note_for_key(vault, key, s(args, "object_id"), s(args, "text"))
        }
        "delegate" => {
            let space = s(args, "space_id");
            let target = s(args, "target_agent_id");
            let title = s(args, "title");
            let body = s(args, "body");
            if target.is_empty() {
                return Err(bad("target_agent_id is required"));
            }
            if title.trim().is_empty() {
                return Err(bad("title is required"));
            }
            let created = routes::create_task_for_key(vault, key, space, title, None, Some(false))?;
            let task_id = created
                .get("object_id")
                .or_else(|| created.get("id"))
                .and_then(Value::as_str)
                .ok_or_else(|| bad("create_task returned no id"))?;
            let mut map: BTreeMap<String, Value> = BTreeMap::new();
            map.insert("task_agent".into(), json!(target));
            map.insert("status".into(), json!("To do"));
            if !body.is_empty() {
                map.insert("description".into(), json!(body));
            }
            routes::update_properties_for_key(vault, key, task_id, &map)?;
            Ok(json!({ "task_id": task_id }))
        }
        other => Err(bad(format!("unknown tool: {other}"))),
    }
}

/// `tools/list` result: built-ins first, then plugin registry tools.
pub fn list(registry: &[RegisteredMcpTool]) -> Value {
    let builtin_names: HashSet<&str> = schema::TOOLS.iter().map(|t| t.name).collect();
    let mut tools: Vec<Value> = schema::TOOLS.iter().map(ToolDef::list_entry).collect();
    for reg in registry {
        if builtin_names.contains(reg.qualified.as_str()) {
            tracing::warn!(
                qualified = %reg.qualified,
                plugin = %reg.plugin_id,
                "registry MCP tool name collides with a built-in; skipping"
            );
            continue;
        }
        tools.push(schema::registry_list_entry(reg));
    }
    json!({ "tools": tools })
}
