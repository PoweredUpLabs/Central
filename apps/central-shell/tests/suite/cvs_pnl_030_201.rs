//! Dewey: `CVS.PNL.030.201.DSK` — setup modal footer: Back, Next, Cancel, Done (CNTRL-F-050).
//!
//! Next sends what was typed first, then moves on; Back goes back; Done closes. Cancel
//! closes without sending what was typed.

use central_plugin_sdk::EventKind;
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

#[path = "common/plugins.rs"]
mod plugins;
#[path = "common/setup_plugin.rs"]
mod setup_plugin;

const FRAME: &str = "CVS.PNL.030.001.DSK";
const FOOTER: &str = "CVS.PNL.030.201.DSK";

fn values(window: &central_shell::CentralShell, label: &str) -> Vec<String> {
    ElementHandle::find_by_accessible_label(window, label)
        .map(|e| e.accessible_value().unwrap_or_default().to_string())
        .collect()
}

async fn footer(window: &central_shell::CentralShell, key: &str) {
    let button = ElementHandle::find_by_accessible_label(window, FOOTER)
        .find(|e| e.accessible_value().as_deref() == Some(key))
        .unwrap_or_else(|| panic!("footer {key}: {:?}", values(window, FOOTER)));
    button.single_click(PointerEventButton::Left).await;
}

fn step(n: u32) -> String {
    format!("{}/{};step:{n}", setup_plugin::ID, setup_plugin::PANEL)
}

fn open(window: &central_shell::CentralShell) {
    window
        .global::<central_shell::PluginUiBridge>()
        .invoke_run_palette_command(
            format!("cmd:{}/{}", setup_plugin::ID, setup_plugin::COMMAND).into(),
        );
}

pub fn cvs_pnl_030_201_footer_moves_steps_and_closes() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();

    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell");
        window.show().unwrap();
        let (plugin, state) = setup_plugin::plugin();
        let (_dir, runtime) = plugins::wire(&window, vec![plugin]);
        let _vault = setup_plugin::install(runtime);
        central_shell::plugin_ui::wire_plugin_ui(&window, runtime);
        central_shell::plugin_ui::sync_all(&window, runtime.host());
        let bridge = window.global::<central_shell::PluginUiBridge>();

        // Cancel throws typed text away: nothing typed reaches the plugin.
        open(&window);
        assert!(plugins::wait_until(|| values(&window, FRAME) == [step(1)]).await);
        bridge.invoke_setup_edited(setup_plugin::NAME.into(), "Grace".into());
        footer(&window, "cancel").await;
        assert!(plugins::wait_until(|| values(&window, FRAME).is_empty()).await);
        {
            let s = state.lock().unwrap();
            assert!(
                !s.events
                    .iter()
                    .any(|(_, k)| matches!(k, EventKind::Submitted(_))),
                "{:?}",
                s.events
            );
        }
        state.lock().unwrap().events.clear();

        // Next sends the typed name, then moves to step 2.
        open(&window);
        assert!(plugins::wait_until(|| values(&window, FRAME) == [step(1)]).await);
        bridge.invoke_setup_edited(setup_plugin::NAME.into(), "Ada".into());
        footer(&window, "next").await;
        assert!(
            plugins::wait_until(|| values(&window, FRAME) == [step(2)]).await,
            "step 2: {:?}",
            values(&window, FRAME)
        );
        {
            let s = state.lock().unwrap();
            assert_eq!(
                s.events,
                [
                    (
                        setup_plugin::NAME.to_string(),
                        EventKind::Submitted("Ada".into())
                    ),
                    (format!("{FOOTER}@next"), EventKind::Pressed),
                ]
            );
        }
        assert_eq!(values(&window, FOOTER), ["back", "done"]);
        let summary: Vec<_> = ElementHandle::find_by_accessible_label(&window, "summary")
            .map(|e| e.accessible_value().unwrap_or_default().to_string())
            .collect();
        assert_eq!(summary, ["name"]);
        assert_eq!(bridge.get_setup_step_name().as_str(), "Check");

        // Back returns to step 1 with the name kept.
        footer(&window, "back").await;
        assert!(plugins::wait_until(|| values(&window, FRAME) == [step(1)]).await);
        assert_eq!(values(&window, FOOTER), ["cancel", "next"]);

        // Next then Done closes the modal.
        footer(&window, "next").await;
        assert!(plugins::wait_until(|| values(&window, FRAME) == [step(2)]).await);
        footer(&window, "done").await;
        assert!(
            plugins::wait_until(|| values(&window, FRAME).is_empty()).await,
            "Done closes"
        );
        assert_eq!(
            state.lock().unwrap().events.last().map(|e| e.0.clone()),
            Some(format!("{FOOTER}@done"))
        );

        let _ = slint::quit_event_loop();
    })
    .expect("spawn");
    slint::run_event_loop().expect("loop");
}
