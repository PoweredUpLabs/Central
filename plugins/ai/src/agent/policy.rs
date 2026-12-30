//! Policy gate for agent tool calls (`AGT.RUN.510.401.COR`, CNTRL-F-015 / #141).
//!
//! Every tool call from the tool loop, ACP (#142) and delegation (#143) passes [`decide`]
//! before it runs. The answer is one of allow, ask or never, from the tool's effect class,
//! the agent's Space scope and its per-tool override in **Tool grants** (`AGT.PRF.110.404`).

use std::collections::BTreeMap;

pub use central_plugin_sdk::EffectClass;
use serde_json::Value;

/// Key of the Tool grants property on an Agent (#140).
pub const TOOL_GRANTS_KEY: &str = "mcp_tool_grants";

/// A per-tool choice in Tool grants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ToolGrant {
    Allow,
    Ask,
    Never,
}

impl ToolGrant {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Allow => "allow",
            Self::Ask => "ask",
            Self::Never => "never",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "allow" => Some(Self::Allow),
            "ask" => Some(Self::Ask),
            "never" => Some(Self::Never),
            _ => None,
        }
    }
}

/// What the gate tells the caller to do with one tool call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyDecision {
    /// Run it now. Writes are logged on the Agent run and can be undone.
    Allow,
    /// Hold it for an approval card (`AGT.PRF.310.201`).
    Ask,
    /// Refuse it; the model gets a refusal.
    Never,
}

impl From<ToolGrant> for PolicyDecision {
    fn from(g: ToolGrant) -> Self {
        match g {
            ToolGrant::Allow => Self::Allow,
            ToolGrant::Ask => Self::Ask,
            ToolGrant::Never => Self::Never,
        }
    }
}

/// Why an override in Tool grants was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PolicyError {
    #[error("{tool} leaves Central, so it can only ask or never run")]
    OutsideCannotAllow { tool: String },
    #[error("{tool} is locked to never")]
    Locked { tool: String },
}

/// The effect class a call is gated by: a tool with no class is gated as `Outside`.
pub fn effective(effect: Option<EffectClass>) -> EffectClass {
    effect.unwrap_or(EffectClass::Outside)
}

/// Default answer for an effect class inside the agent's scope.
pub fn default_grant(effect: EffectClass) -> ToolGrant {
    match effect {
        EffectClass::Read | EffectClass::Write => ToolGrant::Allow,
        EffectClass::OutsideDelete | EffectClass::Money => ToolGrant::Never,
        // `Outside` and any class added later ask every time.
        _ => ToolGrant::Ask,
    }
}

/// The choices the Tool grants picker offers for a class; the others are greyed.
pub fn allowed_grants(effect: EffectClass) -> &'static [ToolGrant] {
    match effect {
        EffectClass::Read | EffectClass::Write => {
            &[ToolGrant::Allow, ToolGrant::Ask, ToolGrant::Never]
        }
        EffectClass::OutsideDelete | EffectClass::Money => &[ToolGrant::Never],
        _ => &[ToolGrant::Ask, ToolGrant::Never],
    }
}

/// An override may only tighten: `Outside` can't be allow; `OutsideDelete` and `Money`
/// are locked to never.
pub fn validate_override(
    tool: &str,
    effect: Option<EffectClass>,
    grant: ToolGrant,
) -> Result<(), PolicyError> {
    let effect = effective(effect);
    if allowed_grants(effect).contains(&grant) {
        return Ok(());
    }
    match effect {
        EffectClass::OutsideDelete | EffectClass::Money => Err(PolicyError::Locked {
            tool: tool.to_string(),
        }),
        _ => Err(PolicyError::OutsideCannotAllow {
            tool: tool.to_string(),
        }),
    }
}

/// What the gate knows about one agent.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AgentScope {
    /// Space ids the agent may act in (#140 "Scoped Spaces").
    pub spaces: Vec<String>,
    /// Per-tool overrides from Tool grants.
    pub grants: BTreeMap<String, ToolGrant>,
}

impl AgentScope {
    pub fn new(spaces: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            spaces: spaces.into_iter().map(Into::into).collect(),
            grants: BTreeMap::new(),
        }
    }

    /// Set an override, refusing one that would loosen the default.
    pub fn set_grant(
        &mut self,
        tool: &str,
        effect: Option<EffectClass>,
        grant: ToolGrant,
    ) -> Result<(), PolicyError> {
        validate_override(tool, effect, grant)?;
        self.grants.insert(tool.to_string(), grant);
        Ok(())
    }

    /// Read Tool grants: a map tool to `allow`, `ask` or `never`; an old list entry reads
    /// as `allow`.
    pub fn with_grants_value(mut self, value: &Value) -> Self {
        self.grants = parse_tool_grants(value);
        self
    }

    /// Tool grants as stored on the Agent.
    pub fn grants_value(&self) -> Value {
        Value::Object(
            self.grants
                .iter()
                .map(|(k, g)| (k.clone(), Value::String(g.as_str().to_string())))
                .collect(),
        )
    }
}

/// Parse the Tool grants property (map form, or the older list of allowed tools).
pub fn parse_tool_grants(value: &Value) -> BTreeMap<String, ToolGrant> {
    match value {
        Value::Object(map) => map
            .iter()
            .filter_map(|(k, v)| {
                v.as_str()
                    .and_then(ToolGrant::parse)
                    .map(|g| (k.clone(), g))
            })
            .collect(),
        Value::Array(items) => items
            .iter()
            .filter_map(|v| v.as_str())
            .map(|k| (k.to_string(), ToolGrant::Allow))
            .collect(),
        // The shell keeps a map as JSON text.
        Value::String(text) => match serde_json::from_str(text) {
            Ok(value @ (Value::Object(_) | Value::Array(_))) => parse_tool_grants(&value),
            _ => BTreeMap::new(),
        },
        _ => BTreeMap::new(),
    }
}

/// The gate. `space` is the Space the call acts in, when it acts in one; a call outside
/// the agent's scoped Spaces is refused. A stored override that would loosen the default
/// (for example from an older build) is ignored.
pub fn decide(
    scope: &AgentScope,
    tool: &str,
    effect: Option<EffectClass>,
    space: Option<&str>,
) -> PolicyDecision {
    if let Some(space) = space {
        if !scope.spaces.iter().any(|s| s == space) {
            return PolicyDecision::Never;
        }
    }
    let effect = effective(effect);
    let grant = match scope.grants.get(tool) {
        Some(g) if allowed_grants(effect).contains(g) => *g,
        _ => default_grant(effect),
    };
    grant.into()
}
