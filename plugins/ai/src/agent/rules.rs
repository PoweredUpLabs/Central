//! Rules: plain-text instructions an owner keeps per Space (`PLG.AIX.510.501.COR`,
//! CNTRL-F-015 / #141).
//!
//! A **Rule** object holds one instruction in **Rule text** and, optionally, the Agent it is
//! for in **Rule agent**. A rule with no agent applies to every agent in its Space. Rules
//! are added to the system prompt after the agent's own prompt, oldest first.

use central_plugin_sdk::{Host, ObjectQuery, ObjectSnapshot};
use serde_json::Value;

/// Pack type key of a Rule.
pub const RULE_TYPE: &str = "system/rule";

/// Property keys on a Rule.
pub const RULE_PROPERTY_KEYS: [&str; 2] = ["rule_text", "rule_agent"];

/// Heading placed above the rules in the system prompt.
pub const RULES_HEADING: &str = "Rules from the owner (follow every one):";

/// The text of one rule: Rule text, or the title when Rule text is empty.
pub fn rule_body(rule: &ObjectSnapshot) -> Option<String> {
    let text = rule
        .properties
        .get("rule_text")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_string)
        .or_else(|| {
            let t = rule.title.trim();
            (!t.is_empty()).then(|| t.to_string())
        });
    text
}

/// True when the rule applies to this agent (no agent set, or this agent).
pub fn rule_applies(rule: &ObjectSnapshot, agent_id: &str) -> bool {
    match rule.properties.get("rule_agent") {
        None | Some(Value::Null) => true,
        Some(Value::String(s)) => {
            let s = s.trim();
            s.is_empty() || s == agent_id || s.trim_matches(['[', ']', '"']) == agent_id
        }
        Some(Value::Array(ids)) => {
            ids.is_empty() || ids.iter().any(|v| v.as_str() == Some(agent_id))
        }
        Some(_) => false,
    }
}

/// The rules for an agent in a Space, oldest first (the host returns objects in the order
/// they were made).
pub fn collect_rules(host: &dyn Host, space_id: &str, agent_id: &str) -> Vec<String> {
    let Ok(rules) = host.query(
        &ObjectQuery::of_type(RULE_TYPE)
            .in_space(space_id)
            .limit(500),
    ) else {
        return Vec::new();
    };
    rules
        .iter()
        .filter(|r| rule_applies(r, agent_id))
        .filter_map(rule_body)
        .collect()
}

/// The agent's prompt followed by its rules. With no rules the prompt is unchanged.
pub fn build_system_prompt(agent_prompt: &str, rules: &[String]) -> String {
    if rules.is_empty() {
        return agent_prompt.to_string();
    }
    let mut out = agent_prompt.trim_end().to_string();
    if !out.is_empty() {
        out.push_str("\n\n");
    }
    out.push_str(RULES_HEADING);
    for rule in rules {
        out.push_str("\n- ");
        out.push_str(rule);
    }
    out
}
