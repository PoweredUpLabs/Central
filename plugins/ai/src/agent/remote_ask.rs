//! Phone agent ask handling in the AI plugin (#145 Part B).

use central_plugin_sdk::{ContributedGrantee, Host, HostError, ObjectQuery};

use super::hub::dispatch::TaskDispatcher;

pub const GRANTEE_PHONE: &str = "phone:remote";

pub fn register_phone_grantee(host: &dyn Host) -> Result<(), HostError> {
    host.ensure_contributed_grantee(ContributedGrantee::new(
        GRANTEE_PHONE,
        "Phone",
        "private-remote",
    ))
}

/// Answer a single question from the phone relay. Honors Privacy & sharing for the phone grantee.
pub fn answer_agent_ask(
    host: &dyn Host,
    agent_name: &str,
    question: &str,
) -> Result<String, String> {
    if !host
        .contributed_grantee_enabled(GRANTEE_PHONE)
        .map_err(|e| e.to_string())?
    {
        return Err("Phone access is off on Privacy & sharing.".into());
    }
    let agents = host
        .query(&ObjectQuery::of_type("system/agent"))
        .map_err(|e| e.to_string())?;
    let Some(agent) = agents
        .iter()
        .find(|a| a.title.eq_ignore_ascii_case(agent_name.trim()) || a.id == agent_name)
    else {
        return Err(format!("No agent named {agent_name}."));
    };
    let dispatcher = TaskDispatcher::new();
    let run_id = dispatcher
        .run_scheduled(host, &agent.space_id, &agent.id, question)
        .map_err(|e| e.to_string())?;
    Ok(match run_id {
        Some(id) if !id.is_empty() => format!("Run {id} finished."),
        _ => "The agent had nothing to add.".into(),
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Mutex;

    use central_plugin_sdk::{
        serde_json::{json, Value},
        Host, HostError, ObjectQuery, ObjectSnapshot, Seam, SettingValue,
    };

    use super::*;

    struct HostStub {
        grantee_on: AtomicBool,
        objects: Mutex<Vec<ObjectSnapshot>>,
    }

    impl HostStub {
        fn with_agent(title: &str) -> Self {
            let mut snap = ObjectSnapshot::new("agent-1", "home", "system/agent", title);
            snap.properties.insert("title".into(), json!(title));
            Self {
                grantee_on: AtomicBool::new(true),
                objects: Mutex::new(vec![snap]),
            }
        }
    }

    impl Host for HostStub {
        fn query(&self, q: &ObjectQuery) -> Result<Vec<ObjectSnapshot>, HostError> {
            Ok(self
                .objects
                .lock()
                .unwrap()
                .iter()
                .filter(|o| q.type_key.as_deref().is_none_or(|t| t == o.type_key))
                .cloned()
                .collect())
        }

        fn create_object(
            &self,
            space_id: &str,
            type_key: &str,
            mut props: BTreeMap<String, Value>,
        ) -> Result<String, HostError> {
            let title = props
                .remove("title")
                .and_then(|v| v.as_str().map(str::to_string))
                .unwrap_or_default();
            let id = format!("run-{}", self.objects.lock().unwrap().len());
            let mut snap = ObjectSnapshot::new(&id, space_id, type_key, &title);
            snap.properties = props;
            self.objects.lock().unwrap().push(snap);
            Ok(id)
        }

        fn update_properties(
            &self,
            _object_id: &str,
            _props: BTreeMap<String, Value>,
        ) -> Result<(), HostError> {
            Ok(())
        }

        fn contributed_grantee_enabled(&self, key: &str) -> Result<bool, HostError> {
            if key == GRANTEE_PHONE {
                Ok(self.grantee_on.load(Ordering::SeqCst))
            } else {
                Ok(true)
            }
        }

        fn ensure_contributed_grantee(
            &self,
            _grantee: central_plugin_sdk::ContributedGrantee,
        ) -> Result<(), HostError> {
            Ok(())
        }

        fn setting(&self, _key: &str) -> Option<SettingValue> {
            None
        }

        fn secret(&self, _key: &str) -> Result<Option<String>, HostError> {
            Ok(None)
        }

        fn set_secret(&self, _key: &str, _value: &str) -> Result<(), HostError> {
            Ok(())
        }

        fn refresh(&self, _seam: Seam) {}

        fn open_panel(&self, _panel_id: &str) {}

        fn mcp_catalog(&self) -> Result<Vec<central_plugin_sdk::RegisteredMcpTool>, HostError> {
            Ok(Vec::new())
        }

        fn call_mcp(
            &self,
            _qualified: &str,
            _args: Value,
        ) -> Result<Value, HostError> {
            Ok(Value::Null)
        }
    }

    #[test]
    fn phone_grantee_off_refuses_ask() {
        let host = HostStub::with_agent("Pepper");
        host.grantee_on.store(false, Ordering::SeqCst);
        let err = answer_agent_ask(&host, "Pepper", "Hi").unwrap_err();
        assert!(err.contains("Privacy & sharing"));
    }
}
