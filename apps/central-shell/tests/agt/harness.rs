use std::future::Future;

use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, SharedString};

#[allow(dead_code)]
fn run<F, Fut>(test: F)
where
    F: FnOnce(central_shell::AgtWorkspaceHost) -> Fut + 'static,
    Fut: Future<Output = ()> + 'static,
{
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let window = central_shell::AgtWorkspaceHost::new().expect("pepper workspace");
        window
            .window()
            .set_size(slint::LogicalSize::new(1440.0, 1080.0));
        window.show().expect("show pepper workspace");
        test(window).await;
        slint::quit_event_loop().expect("quit");
    })
    .expect("spawn pepper test");
    slint::run_event_loop().expect("event loop");
}

#[allow(dead_code)]
fn labeled(window: &central_shell::AgtWorkspaceHost, label: &str) -> ElementHandle {
    let found: Vec<_> = ElementHandle::find_by_accessible_label(window, label).collect();
    assert_eq!(found.len(), 1, "{label} matched {}", found.len());
    found.into_iter().next().expect("label")
}

#[allow(dead_code)]
fn assert_value(window: &central_shell::AgtWorkspaceHost, label: &str, expected: &str) {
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
async fn click_id(window: &central_shell::AgtWorkspaceHost, id: &str) {
    let found: Vec<_> = ElementHandle::find_by_element_id(window, id).collect();
    assert_eq!(found.len(), 1, "{id} matched {}", found.len());
    found[0].single_click(PointerEventButton::Left).await;
}

#[allow(dead_code)]
fn press(window: &central_shell::AgtWorkspaceHost, text: &str) {
    let text = SharedString::from(text);
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text });
}

#[allow(dead_code)]
fn select_all(window: &central_shell::AgtWorkspaceHost) {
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
