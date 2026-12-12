//! Dewey test `agt_obj_110_404_outside_tool_grants` (#142): the Outside tools card shows each
//! outside tool as Ask or Never, and a toggle flips it in the agent's scope.

include!("../harness.rs");

use std::cell::RefCell;
use std::rc::Rc;

use central_plugin_ai::agent::mcp_client::OfferedTool;
use central_plugin_ai::agent::policy::{AgentScope, ToolGrant};
use central_plugin_ai::agt_ui::{wire_outside_tools, AgtBridge};

pub fn agt_obj_110_404_outside_tool_grants() {
    run(|window| async move {
        let scope = Rc::new(RefCell::new(AgentScope::new(["space-1"])));
        let offered = Rc::new(vec![OfferedTool {
            name: "fake_echo".into(),
            upstream: "echo".into(),
            description: "Echo the message back".into(),
        }]);
        wire_outside_tools(
            &window,
            scope.clone(),
            offered,
            Rc::new(|_: &AgentScope| {}),
        );
        assert_value(&window, "AGT.OBJ.110.404.DSK outside", "fake_echo=ask");
        window
            .global::<AgtBridge>()
            .invoke_toggle_outside_tool("fake_echo".into());
        assert_value(&window, "AGT.OBJ.110.404.DSK outside", "fake_echo=never");
        assert_eq!(
            scope.borrow().grants.get("fake_echo"),
            Some(&ToolGrant::Never)
        );
    });
}
