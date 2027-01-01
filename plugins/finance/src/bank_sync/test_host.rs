//! An in-memory [`Host`] for the plugin's tests: objects with public properties, a secret map
//! standing in for the OS secret store, no network.

use std::collections::BTreeMap;
use std::sync::Mutex;

use central_plugin_sdk::{
    Host, HostError, ObjectQuery, ObjectSnapshot, RegisteredMcpTool, Seam, SettingValue,
};
use serde_json::Value;

#[derive(Default)]
pub struct TestHost {
    pub objects: Mutex<Vec<ObjectSnapshot>>,
    pub secrets: Mutex<BTreeMap<String, String>>,
    /// Panels the plugin asked the shell to open, newest last.
    pub opened: Mutex<Vec<String>>,
}

impl TestHost {
    pub fn of_type(&self, type_key: &str) -> Vec<ObjectSnapshot> {
        self.objects
            .lock()
            .unwrap()
            .iter()
            .filter(|o| o.type_key == type_key)
            .cloned()
            .collect()
    }

    /// Every property value of every object, as text: what a grep of the vault would see.
    pub fn all_property_text(&self) -> String {
        let objects = self.objects.lock().unwrap();
        let mut out = String::new();
        for o in objects.iter() {
            out.push_str(&o.title);
            for (k, v) in &o.properties {
                out.push_str(&format!("\n{k}={v}"));
            }
            out.push('\n');
        }
        out
    }
}

impl Host for TestHost {
    fn query(&self, q: &ObjectQuery) -> Result<Vec<ObjectSnapshot>, HostError> {
        Ok(self
            .objects
            .lock()
            .unwrap()
            .iter()
            .filter(|o| q.type_key.as_ref().is_none_or(|t| &o.type_key == t))
            .filter(|o| q.space_id.as_ref().is_none_or(|s| &o.space_id == s))
            .filter(|o| {
                q.filters
                    .iter()
                    .all(|(k, v)| o.properties.get(k) == Some(v))
            })
            .cloned()
            .collect())
    }

    fn create_object(
        &self,
        space_id: &str,
        type_key: &str,
        mut props: BTreeMap<String, Value>,
    ) -> Result<String, HostError> {
        let mut objects = self.objects.lock().unwrap();
        let id = format!("obj-{}", objects.len() + 1);
        let title = match props.remove("title") {
            Some(Value::String(t)) => t,
            _ => String::new(),
        };
        // Numbers come back as floats, as they do from the vault.
        let props = props
            .into_iter()
            .map(|(k, v)| match v {
                Value::Number(n) => (k, Value::from(n.as_f64().unwrap_or(0.0))),
                other => (k, other),
            })
            .collect();
        let mut snap = ObjectSnapshot::new(id.clone(), space_id, type_key, title);
        snap.properties = props;
        objects.push(snap);
        Ok(id)
    }

    fn update_properties(
        &self,
        object_id: &str,
        props: BTreeMap<String, Value>,
    ) -> Result<(), HostError> {
        let mut objects = self.objects.lock().unwrap();
        let o = objects
            .iter_mut()
            .find(|o| o.id == object_id)
            .ok_or_else(|| HostError::NotFound(object_id.into()))?;
        for (k, v) in props {
            let v = match v {
                Value::Number(n) => Value::from(n.as_f64().unwrap_or(0.0)),
                other => other,
            };
            if k == "title" {
                o.title = v.as_str().unwrap_or_default().to_string();
            } else {
                o.properties.insert(k, v);
            }
        }
        Ok(())
    }

    fn setting(&self, _key: &str) -> Option<SettingValue> {
        None
    }

    fn secret(&self, key: &str) -> Result<Option<String>, HostError> {
        Ok(self.secrets.lock().unwrap().get(key).cloned())
    }

    fn set_secret(&self, key: &str, value: &str) -> Result<(), HostError> {
        let mut secrets = self.secrets.lock().unwrap();
        if value.is_empty() {
            secrets.remove(key);
        } else {
            secrets.insert(key.to_string(), value.to_string());
        }
        Ok(())
    }

    fn refresh(&self, _seam: Seam) {}

    fn open_panel(&self, panel_id: &str) {
        self.opened.lock().unwrap().push(panel_id.to_string());
    }

    fn mcp_catalog(&self) -> Result<Vec<RegisteredMcpTool>, HostError> {
        Ok(Vec::new())
    }

    fn call_mcp(&self, _qualified: &str, _args: Value) -> Result<Value, HostError> {
        Err(HostError::Unsupported)
    }
}
