use std::future::Future;

use central_plugin_ai::agt_ui::AgtWorkspaceHost;
use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, SharedString};

#[path = "_slint_backend_shim.rs"]
mod i_slint_backend_testing;

#[allow(dead_code)]
fn run<F, Fut>(test: F)
where
    F: FnOnce(AgtWorkspaceHost) -> Fut + 'static,
    Fut: Future<Output = ()> + 'static,
{
    i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let window = AgtWorkspaceHost::new().expect("pepper workspace");
        window
            .window()
            .set_size(slint::LogicalSize::new(1440.0, 1080.0));
        window.show().expect("show pepper workspace");
        window
            .global::<central_plugin_ai::agt_ui::AgtBridge>()
            .set_drawer_open(true);
        central_plugin_ai::voice::app::wire_central_talk_voice_bridge(&window);
        central_plugin_ai::agt_ui::wire_agent_safety_bridge(&window);
        central_plugin_ai::agent::hub::fixture::apply_three_agent_demo(
            &window.global::<central_plugin_ai::agt_ui::AgtBridge>(),
        );
        test(window).await;
        slint::quit_event_loop().expect("quit");
    })
    .expect("spawn pepper test");
    slint::run_event_loop().expect("event loop");
}

#[allow(dead_code)]
fn labeled(window: &AgtWorkspaceHost, label: &str) -> ElementHandle {
    let found: Vec<_> = ElementHandle::find_by_accessible_label(window, label).collect();
    assert_eq!(found.len(), 1, "{label} matched {}", found.len());
    found.into_iter().next().expect("label")
}

#[allow(dead_code)]
fn assert_value_id(window: &AgtWorkspaceHost, id: &str, expected: &str) {
    let found: Vec<_> = ElementHandle::find_by_element_id(window, id).collect();
    assert_eq!(found.len(), 1, "{id} matched {}", found.len());
    assert_eq!(
        found[0].accessible_value().as_deref(),
        Some(expected),
        "{id}"
    );
}

#[allow(dead_code)]
fn assert_value(window: &AgtWorkspaceHost, label: &str, expected: &str) {
    let element = labeled(window, label);
    assert_eq!(
        element.accessible_value().as_deref(),
        Some(expected),
        "{label}"
    );
    assert!(
        element.size().height > 20.0,
        "{label} height {}",
        element.size().height
    );
}

#[allow(dead_code)]
#[allow(dead_code)]
fn assert_labeled_value(window: &AgtWorkspaceHost, label: &str, expected: &str) {
    let found: Vec<_> = ElementHandle::find_by_accessible_label(window, label).collect();
    let count = found.len();
    let element = found
        .into_iter()
        .find(|el| el.accessible_value().as_deref() == Some(expected))
        .unwrap_or_else(|| panic!("{label} value={expected} not found among {count} candidates"));
    assert!(
        element.size().height > 20.0,
        "{label} height {}",
        element.size().height
    );
}

#[allow(dead_code)]
async fn click_label_value(window: &AgtWorkspaceHost, label: &str, value: &str) {
    let found: Vec<_> = ElementHandle::find_by_accessible_label(window, label).collect();
    let element = found
        .into_iter()
        .find(|el| el.accessible_value().as_deref() == Some(value))
        .unwrap_or_else(|| panic!("{label} value={value} not found"));
    element.single_click(PointerEventButton::Left).await;
}

#[allow(dead_code)]
async fn click_id(window: &AgtWorkspaceHost, id: &str) {
    let found: Vec<_> = ElementHandle::find_by_element_id(window, id).collect();
    assert_eq!(found.len(), 1, "{id} matched {}", found.len());
    found[0].single_click(PointerEventButton::Left).await;
}

#[allow(dead_code)]
fn press_alt_v(window: &AgtWorkspaceHost) {
    window.window().dispatch_event(WindowEvent::KeyPressed {
        text: Key::Alt.into(),
    });
    let v = SharedString::from("v");
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: v.clone() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text: v });
    window.window().dispatch_event(WindowEvent::KeyReleased {
        text: Key::Alt.into(),
    });
}

#[allow(dead_code)]
fn press(window: &AgtWorkspaceHost, text: &str) {
    let text = SharedString::from(text);
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text });
}

#[allow(dead_code)]
fn select_all(window: &AgtWorkspaceHost) {
    let control: SharedString = Key::Control.into();
    window.window().dispatch_event(WindowEvent::KeyPressed {
        text: control.clone(),
    });
    let a = SharedString::from("a");
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: a.clone() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text: a });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text: control });
}
