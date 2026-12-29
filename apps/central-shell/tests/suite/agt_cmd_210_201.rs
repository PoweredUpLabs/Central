//! Dewey: `AGT.CMD.210.201.DSK` — the agent pages open on the canvas and show real data, and
//! the agent chat (`AGT.CMD.010.001.DSK`) stands beside an open object.

mod common;

use std::sync::{Arc, Mutex};

use central_plugin_ai::agent::policy::PolicyDecision;
use central_plugin_ai::agent::run::{ApprovalAnswer, RunContext, RunRecorder};
use central_plugin_sdk::{EffectClass, Host, ObjectQuery, SettingValue};
use central_shell::plugins::PluginRuntime;
use central_shell::{AgentPagesBridge, CentralShell, CentralUiBridge, PluginUiBridge};
use db_core::{ObjectType, VaultManager};
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::{ComponentHandle, Model};

#[path = "common/plugins.rs"]
mod plugins;

const AI: &str = "central-plugin-ai";

struct Shell {
    _vault_dir: tempfile::TempDir,
    _config_dir: tempfile::TempDir,
    vault: Arc<Mutex<VaultManager>>,
    runtime: &'static PluginRuntime,
    agent: String,
}

/// The shell with AI on and one agent in the vault.
fn shell_with_agent(window: &CentralShell) -> Shell {
    let (vault_dir, vault) = common::personal_vault();
    let agent = vault
        .create_object(common::SPACE, ObjectType::Agent, "Studio Agent", None)
        .expect("agent")
        .id;
    let vault = Arc::new(Mutex::new(vault));
    let (config_dir, runtime) = plugins::wire(window, vec![central_plugin_ai::central_plugin()]);
    central_shell::plugin_ui::wire_plugin_ui(window, runtime);
    runtime.connect_vault(vault.clone());
    runtime.install(AI).expect("install ai");
    set_ai(window, runtime, true);
    let snapshot = common::reload(&vault.lock().expect("vault"));
    common::bind(window, &snapshot);
    central_shell::plugin_ui::sync_all(window, runtime.host());
    Shell {
        _vault_dir: vault_dir,
        _config_dir: config_dir,
        vault,
        runtime,
        agent,
    }
}

fn set_ai(window: &CentralShell, runtime: &'static PluginRuntime, on: bool) {
    runtime
        .set_setting(
            AI,
            central_plugin_ai::chrome::SETTINGS_AI,
            "ai_enabled",
            SettingValue::Bool(on),
        )
        .expect("ai setting");
    central_shell::plugin_ui::sync_all(window, runtime.host());
}

fn with_value(window: &CentralShell, label: &str, value: &str) -> Option<ElementHandle> {
    common::labeled(window, label)
        .into_iter()
        .find(|e| common::accessible_text(e.accessible_value()) == value)
}

async fn page_shows(window: &CentralShell, page: &str) {
    let value = format!("page|{page}");
    assert!(
        plugins::wait_until(|| with_value(window, "AGT.CMD.210.201.DSK", &value).is_some()).await,
        "the {page} page should show"
    );
}

pub fn agt_cmd_210_201_pages_show_real_agents_and_go_back() {
    common::run_shell(|window| async move {
        let shell = shell_with_agent(&window);
        let bridge = window.global::<AgentPagesBridge>();
        assert!(common::labeled(&window, "AGT.CMD.210.201.DSK").is_empty());

        common::click_label(&window, "SHL.DOK.120.201.DSK").await;
        page_shows(&window, "home").await;
        assert!(plugins::wait_until(|| bridge.get_agents().row_count() == 1).await);
        let row = bridge.get_agents().row_data(0).expect("agent row");
        assert_eq!(row.name, "Studio Agent");
        assert_eq!(row.id, shell.agent);

        bridge.invoke_open("chat".into(), shell.agent.as_str().into());
        page_shows(&window, "chat").await;
        assert!(plugins::wait_until(|| bridge.get_page_title() == "Studio Agent").await);

        // A grant picked on the page is written on the agent.
        bridge.invoke_open("grants".into(), shell.agent.as_str().into());
        page_shows(&window, "grants").await;
        assert!(plugins::wait_until(|| bridge.get_grants().row_count() > 0).await);
        let pick = bridge
            .get_grants()
            .iter()
            .flat_map(|g| g.rows.iter().collect::<Vec<_>>())
            .find_map(|r| {
                let other = r.choices.iter().find(|c| *c != r.grant)?;
                Some((r.tool.clone(), other))
            })
            .expect("a tool whose grant can change");
        bridge.invoke_set_grant(pick.0.clone(), pick.1.clone());
        assert!(
            plugins::wait_until(|| {
                bridge
                    .get_grants()
                    .iter()
                    .flat_map(|g| g.rows.iter().collect::<Vec<_>>())
                    .any(|r| r.tool == pick.0 && r.grant == pick.1)
            })
            .await,
            "notice: {}",
            bridge.get_notice()
        );

        // Back goes through the pages and then off them.
        bridge.invoke_open("back".into(), "".into());
        page_shows(&window, "chat").await;
        bridge.invoke_open("back".into(), "".into());
        page_shows(&window, "home").await;
        bridge.invoke_open("back".into(), "".into());
        assert!(
            plugins::wait_until(|| common::labeled(&window, "AGT.CMD.210.201.DSK").is_empty())
                .await
        );
        assert!(
            plugins::wait_until(|| {
                window
                    .global::<CentralUiBridge>()
                    .get_dock_active_pin()
                    .is_empty()
            })
            .await
        );
    });
}

pub fn agt_cmd_210_208_allow_and_stop_all_reach_the_agent() {
    common::run_shell(|window| async move {
        let _shell = shell_with_agent(&window);
        let bridge = window.global::<AgentPagesBridge>();
        let safety = central_plugin_ai::agt_ui::agent_safety();
        let ask = |session: &str| {
            safety.approvals.request(
                session,
                "Studio Agent",
                "github/create_issue",
                None,
                &serde_json::json!({ "title": "Fix the left rail" }),
            )
        };
        bridge.invoke_open("waiting".into(), "".into());
        page_shows(&window, "waiting").await;
        assert!(plugins::wait_until(|| bridge.get_loading() == false).await);
        assert_eq!(bridge.get_waiting().row_count(), 0);

        // It turns up on the open page without a press.
        let id = ask("s-1");
        assert!(plugins::wait_until(|| bridge.get_waiting().row_count() == 1).await);
        let row = bridge.get_waiting().row_data(0).expect("waiting row");
        let answer = |id| safety.approvals.wait(id, Some(std::time::Duration::ZERO));
        assert_eq!(answer(id), None, "nothing runs before the answer");
        bridge.invoke_answer(row.id, true);
        assert_eq!(answer(id), Some(ApprovalAnswer::AllowOnce));
        assert!(plugins::wait_until(|| bridge.get_waiting().row_count() == 0).await);

        let id = ask("s-2");
        bridge.invoke_stop_all();
        assert_eq!(answer(id), Some(ApprovalAnswer::Stopped));
        assert!(plugins::wait_until(|| bridge.get_waiting().row_count() == 0).await);
    });
}

pub fn agt_cmd_010_001_chat_takes_the_right_rail_beside_an_object() {
    common::run_shell(|window| async move {
        let shell = shell_with_agent(&window);
        let bridge = window.global::<AgentPagesBridge>();
        let ui = window.global::<CentralUiBridge>();
        let talk = window.global::<PluginUiBridge>();
        let toggle = || {
            talk.invoke_run_plugin_command(
                AI.into(),
                central_plugin_ai::chrome::CMD_CENTRAL_TALK_TOGGLE.into(),
            )
        };
        let note = {
            let v = shell.vault.lock().expect("vault");
            let note = v
                .create_object(common::SPACE, ObjectType::Note, "Stage plot", None)
                .expect("note");
            common::bind(&window, &common::reload(&v));
            note.id
        };
        let mut open = ui.get_active_object();
        open.id = note.as_str().into();
        open.title = "Stage plot".into();
        open.space_id = common::SPACE.into();
        ui.set_active_object(open);
        ui.set_active_view_mode("object_editor".into());
        ui.set_object_properties_open(true);
        assert!(
            plugins::wait_until(|| !common::labeled(&window, "SHL.RAL.040.001.DSK").is_empty())
                .await
        );

        toggle();
        assert!(
            plugins::wait_until(
                || with_value(&window, "AGT.CMD.010.001.DSK", &shell.agent).is_some()
            )
            .await,
            "the chat should stand beside the note"
        );
        assert!(common::labeled(&window, "SHL.RAL.040.001.DSK").is_empty());
        assert!(
            plugins::wait_until(|| bridge.get_agent_detail() == "Reading Stage plot").await,
            "detail: {}",
            bridge.get_agent_detail()
        );
        assert!(talk.get_central_talk_open());

        // Its own close button gives the rail back and tells the plugin.
        with_value(&window, "AGT.CMD.010.001.DSK", "close")
            .expect("close button")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(
            plugins::wait_until(|| !common::labeled(&window, "SHL.RAL.040.001.DSK").is_empty())
                .await
        );
        assert!(plugins::wait_until(|| !talk.get_central_talk_open()).await);

        // Turning AI off takes an open chat and page with it.
        toggle();
        assert!(plugins::wait_until(|| bridge.get_rail_open()).await);
        set_ai(&window, shell.runtime, false);
        assert!(!bridge.get_rail_open());
        assert!(!talk.get_central_talk_open());
    });
}

/// The steps of a run are private, so this also proves that the plugin, and only the plugin,
/// reads its own private properties back from the vault.
pub fn agt_cmd_210_205_run_page_undoes_what_the_agent_changed() {
    common::run_shell(|window| async move {
        let shell = shell_with_agent(&window);
        let bridge = window.global::<AgentPagesBridge>();
        let host = shell.runtime.host().host_for(AI);
        let made = host
            .create_object(common::SPACE, "task", Default::default())
            .expect("the agent's task");
        let mut run = RunRecorder::new(RunContext {
            agent_id: shell.agent.clone(),
            agent_name: "Studio Agent".into(),
            space_id: common::SPACE.into(),
            provider_id: "ollama".into(),
            // A grantee that is on: Undo needs the provider to be allowed still.
            provider_grantee: format!("plugin:{AI}"),
            model: "test".into(),
            conversation_id: None,
        });
        let call = run.record_call(
            "create_object",
            Some(EffectClass::Write),
            None,
            &serde_json::json!({ "title": "Load-in times" }),
            PolicyDecision::Allow,
        );
        run.record_created(call, &made);
        let run_id = run.finish(&host).expect("save").expect("a run");

        bridge.invoke_open("run".into(), run_id.as_str().into());
        page_shows(&window, "run").await;
        assert!(
            plugins::wait_until(|| bridge.get_run_steps().row_count() == 1).await,
            "notice: {}, detail: {}",
            bridge.get_notice(),
            bridge.get_run_detail()
        );
        assert!(bridge.get_run_can_undo());

        bridge.invoke_undo_run(run_id.as_str().into());
        assert!(plugins::wait_until(|| !bridge.get_notice().is_empty()).await);
        let left = host
            .query(&ObjectQuery::of_type("task").in_space(common::SPACE))
            .expect("tasks");
        assert!(
            left.iter().all(|o| o.id != made),
            "the task should be in the Bin: {}",
            bridge.get_notice()
        );

        // Another plugin sees the run without its private parts.
        let doc = shell
            .vault
            .lock()
            .expect("vault")
            .get_object(&run_id)
            .expect("read")
            .expect("run");
        assert!(doc.private_properties.contains_key("tool_calls"));
        assert!(!doc.public_properties.contains_key("tool_calls"));
        let query = ObjectQuery::of_type("system/agent_run").in_space(common::SPACE);
        let other = shell.runtime.host().host_for("central-plugin-hello");
        for row in other.query(&query).unwrap_or_default() {
            assert!(!row.properties.contains_key("tool_calls"));
        }
    });
}
