//! Tool definitions with JSON input schemas (`AGT.CMD.010.501.MCP`).

use central_plugin_sdk::{EffectClass, RegisteredMcpTool};
use serde_json::{json, Map, Value};

/// Effect a tool has. The approval gate (CNTRL-F-015) builds on this.
pub type ToolEffect = EffectClass;

/// One MCP tool.
#[derive(Debug, Clone)]
pub struct ToolDef {
    pub name: &'static str,
    pub description: &'static str,
    pub effect: ToolEffect,
    /// Scope the key must hold (see `db_core::LOCAL_API_SCOPES`).
    pub scope: &'static str,
    schema: fn() -> Value,
}

impl ToolDef {
    pub fn input_schema(&self) -> Value {
        (self.schema)()
    }

    /// Tool entry for `tools/list`.
    pub fn list_entry(&self) -> Value {
        json!({
            "name": self.name,
            "description": self.description,
            "inputSchema": self.input_schema(),
            "annotations": {
                "readOnlyHint": self.effect == ToolEffect::Read,
                "destructiveHint": self.effect == ToolEffect::OutsideDelete,
                "openWorldHint": matches!(
                    self.effect,
                    ToolEffect::Outside | ToolEffect::OutsideDelete | ToolEffect::Money
                ),
            },
        })
    }
}

/// Tool entry for a plugin-registered MCP tool in `tools/list`.
pub fn registry_list_entry(reg: &RegisteredMcpTool) -> Value {
    let effect = reg.tool.effective_effect();
    json!({
        "name": reg.qualified,
        "description": reg.tool.description,
        "inputSchema": reg.tool.input_schema,
        "annotations": {
            "readOnlyHint": effect == EffectClass::Read,
            "destructiveHint": effect == EffectClass::OutsideDelete,
            "openWorldHint": matches!(
                effect,
                EffectClass::Outside | EffectClass::OutsideDelete | EffectClass::Money
            ),
        },
        "_meta": {
            "central/effect": effect.as_str(),
            "central/plugin": reg.plugin_id,
        },
    })
}

fn object_schema(properties: Value, required: &[&str]) -> Value {
    json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false,
    })
}

fn s_list_spaces() -> Value {
    object_schema(
        json!({ "name_contains": { "type": "string", "description": "Only Spaces whose name contains this (case-insensitive). Empty lists every Space." } }),
        &[],
    )
}
fn s_search() -> Value {
    object_schema(
        json!({ "query": { "type": "string", "description": "Words to find in titles and bodies." } }),
        &["query"],
    )
}
fn s_get_object() -> Value {
    object_schema(json!({ "object_id": { "type": "string" } }), &["object_id"])
}
fn s_create_object() -> Value {
    object_schema(
        json!({
            "space_id": { "type": "string" },
            "object_type": { "type": "string", "description": "Type key, for example page, note or task. Default page." },
            "title": { "type": "string" },
            "status": { "type": "string", "description": "Starting Status, for example To do." }
        }),
        &["space_id", "title"],
    )
}
fn s_update_properties() -> Value {
    object_schema(
        json!({
            "object_id": { "type": "string" },
            "properties": { "type": "object", "description": "Property key to value. Strings are stored as text, numbers as numbers, true/false as checkboxes, string lists as tags." }
        }),
        &["object_id", "properties"],
    )
}
fn s_space_only() -> Value {
    object_schema(json!({ "space_id": { "type": "string" } }), &["space_id"])
}
fn s_query_view() -> Value {
    object_schema(json!({ "view_id": { "type": "string" } }), &["view_id"])
}
fn s_create_task() -> Value {
    object_schema(
        json!({
            "space_id": { "type": "string" },
            "title": { "type": "string" },
            "due": { "type": "string", "description": "Due date as YYYY-MM-DD or RFC 3339." },
            "done": { "type": "boolean" }
        }),
        &["space_id", "title"],
    )
}
fn s_complete_task() -> Value {
    object_schema(
        json!({
            "task_id": { "type": "string" },
            "done": { "type": "boolean", "description": "Default true. False reopens the task." }
        }),
        &["task_id"],
    )
}
fn s_link_objects() -> Value {
    object_schema(
        json!({
            "object_id": { "type": "string" },
            "property_key": { "type": "string", "description": "Key of an object property (format Objects)." },
            "target_ids": { "type": "array", "items": { "type": "string" }, "minItems": 1 }
        }),
        &["object_id", "property_key", "target_ids"],
    )
}
fn s_append_note() -> Value {
    object_schema(
        json!({
            "object_id": { "type": "string" },
            "text": { "type": "string" }
        }),
        &["object_id", "text"],
    )
}
fn s_delegate() -> Value {
    object_schema(
        json!({
            "space_id": { "type": "string" },
            "target_agent_id": { "type": "string", "description": "Agent object that should run the task." },
            "title": { "type": "string" },
            "body": { "type": "string", "description": "Task body / instructions." }
        }),
        &["space_id", "target_agent_id", "title"],
    )
}

const READ: &str = db_core::SCOPE_OBJECTS_READ;
const WRITE: &str = db_core::SCOPE_OBJECTS_WRITE;
const TASKS: &str = db_core::SCOPE_TASKS_WRITE;

/// The 14 tools, in `tools/list` order.
pub static TOOLS: &[ToolDef] = &[
    ToolDef {
        name: "list_spaces",
        description: "List the Spaces this key can see.",
        effect: ToolEffect::Read,
        scope: READ,
        schema: s_list_spaces,
    },
    ToolDef {
        name: "search",
        description: "Full-text search over objects in this key's Spaces.",
        effect: ToolEffect::Read,
        scope: READ,
        schema: s_search,
    },
    ToolDef {
        name: "get_object",
        description: "Read one object with its properties.",
        effect: ToolEffect::Read,
        scope: READ,
        schema: s_get_object,
    },
    ToolDef {
        name: "create_object",
        description: "Create an object of any type in a Space.",
        effect: ToolEffect::Write,
        scope: WRITE,
        schema: s_create_object,
    },
    ToolDef {
        name: "update_properties",
        description: "Set property values on an object.",
        effect: ToolEffect::Write,
        scope: WRITE,
        schema: s_update_properties,
    },
    ToolDef {
        name: "list_views",
        description: "List saved views in a Space.",
        effect: ToolEffect::Read,
        scope: READ,
        schema: s_space_only,
    },
    ToolDef {
        name: "query_view",
        description: "Return the objects a view shows.",
        effect: ToolEffect::Read,
        scope: READ,
        schema: s_query_view,
    },
    ToolDef {
        name: "list_types",
        description: "List the object types in a Space.",
        effect: ToolEffect::Read,
        scope: READ,
        schema: s_space_only,
    },
    ToolDef {
        name: "list_properties",
        description: "List the properties in a Space, with their formats.",
        effect: ToolEffect::Read,
        scope: READ,
        schema: s_space_only,
    },
    ToolDef {
        name: "create_task",
        description: "Create a task, optionally with a due date or already done.",
        effect: ToolEffect::Write,
        scope: TASKS,
        schema: s_create_task,
    },
    ToolDef {
        name: "complete_task",
        description: "Mark a task done (or not done). Status follows.",
        effect: ToolEffect::Write,
        scope: TASKS,
        schema: s_complete_task,
    },
    ToolDef {
        name: "link_objects",
        description: "Point an object property at one or more objects.",
        effect: ToolEffect::Write,
        scope: WRITE,
        schema: s_link_objects,
    },
    ToolDef {
        name: "append_note",
        description: "Add a paragraph to the end of an object's body.",
        effect: ToolEffect::Write,
        scope: WRITE,
        schema: s_append_note,
    },
    ToolDef {
        name: "delegate",
        description: "Create a Task for another agent to run (Agent Hub delegation).",
        effect: ToolEffect::Write,
        scope: TASKS,
        schema: s_delegate,
    },
];

pub fn tool(name: &str) -> Option<&'static ToolDef> {
    TOOLS.iter().find(|t| t.name == name)
}

pub fn tool_names() -> Vec<&'static str> {
    TOOLS.iter().map(|t| t.name).collect()
}

/// Check arguments against a tool's schema: object, required keys present,
/// no unknown keys, and simple type checks. Returns a readable message.
pub fn validate_arguments(def: &ToolDef, args: &Value) -> Result<(), String> {
    validate_arguments_for(&def.input_schema(), def.name, args)
}

/// Like [`validate_arguments`] but takes a raw JSON schema (plugin registry tools).
pub fn validate_arguments_for(schema: &Value, tool: &str, args: &Value) -> Result<(), String> {
    let empty = Map::new();
    let obj = match args {
        Value::Object(map) => map,
        Value::Null => &empty,
        _ => return Err("arguments must be an object".into()),
    };
    let props = schema["properties"]
        .as_object()
        .cloned()
        .unwrap_or_default();
    let reject_unknown = schema.get("additionalProperties") == Some(&json!(false));
    for key in obj.keys() {
        if !props.contains_key(key) && reject_unknown {
            return Err(format!("unknown argument {key:?} for {tool}"));
        }
    }
    for req in schema["required"].as_array().into_iter().flatten() {
        let req = req.as_str().unwrap_or_default();
        if !obj.contains_key(req) {
            return Err(format!("missing required argument {req:?}"));
        }
    }
    for (key, value) in obj {
        let Some(expected) = props.get(key).and_then(|p| p["type"].as_str()) else {
            continue;
        };
        let ok = match expected {
            "string" => value.is_string(),
            "boolean" => value.is_boolean(),
            "object" => value.is_object(),
            "array" => value
                .as_array()
                .is_some_and(|a| a.iter().all(Value::is_string)),
            _ => true,
        };
        if !ok {
            return Err(format!("argument {key:?} must be a {expected}"));
        }
    }
    Ok(())
}
