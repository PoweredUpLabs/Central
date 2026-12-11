//! Host-backed voice grantee toggles.

use central_plugin_ai::voice::app::grantees::{VoiceGrantees, GRANTEE_VOICE_STT};
use central_plugin_sdk::{serde_json::Value, Host, HostError, ObjectQuery, Seam};

struct MockHost {
    stt_on: bool,
}

impl Host for MockHost {
    fn query(
        &self,
        _q: &ObjectQuery,
    ) -> Result<Vec<central_plugin_sdk::ObjectSnapshot>, HostError> {
        Ok(Vec::new())
    }
    fn create_object(
        &self,
        _: &str,
        _: &str,
        _: std::collections::BTreeMap<String, Value>,
    ) -> Result<String, HostError> {
        Ok("obj".into())
    }
    fn update_properties(
        &self,
        _: &str,
        _: std::collections::BTreeMap<String, Value>,
    ) -> Result<(), HostError> {
        Ok(())
    }
    fn object_type(&self, _: &str) -> Result<Option<String>, HostError> {
        Ok(None)
    }
    fn setting(&self, _: &str) -> Option<central_plugin_sdk::SettingValue> {
        None
    }
    fn secret(&self, _: &str) -> Result<Option<String>, HostError> {
        Ok(None)
    }
    fn set_secret(&self, _: &str, _: &str) -> Result<(), HostError> {
        Ok(())
    }
    fn refresh(&self, _: Seam) {}
    fn open_panel(&self, _: &str) {}
    fn mcp_catalog(&self) -> Result<Vec<central_plugin_sdk::RegisteredMcpTool>, HostError> {
        Ok(vec![])
    }
    fn call_mcp(&self, _: &str, _: Value) -> Result<Value, HostError> {
        Ok(Value::Null)
    }

    fn contributed_grantee_enabled(&self, key: &str) -> Result<bool, HostError> {
        if key == GRANTEE_VOICE_STT {
            Ok(self.stt_on)
        } else {
            Ok(true)
        }
    }
}

/// Dewey: `PLG.AIX.650.103.COR`
#[test]
fn plg_aix_650_103_voice_grantees_from_host() {
    let off = VoiceGrantees::from_host(&MockHost { stt_on: false }).unwrap();
    assert!(!off.stt_enabled);
    assert!(off.block_message().is_some());

    let on = VoiceGrantees::from_host(&MockHost { stt_on: true }).unwrap();
    assert!(on.stt_enabled);
    assert!(on.block_message().is_none());
}
