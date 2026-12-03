use std::future::Future;

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

fn run_sprint33<F, Fut>(body: F)
where
    F: FnOnce(central_shell::Sprint33Host) -> Fut + 'static,
    Fut: Future<Output = ()> + 'static,
{
    i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let window = central_shell::Sprint33Host::new().expect("sprint 33 window");
        central_shell::wire_sprint33_host(&window).expect("wire sprint 33");
        window
            .window()
            .set_size(slint::LogicalSize::new(1440.0, 1080.0));
        window.show().unwrap();
        body(window).await;
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}

fn by_label(window: &central_shell::Sprint33Host, label: &str) -> Vec<ElementHandle> {
    dewey_select(window, label).into_iter().collect()
}

fn label_value(window: &central_shell::Sprint33Host, label: &str) -> String {
    let found = by_label(window, label);
    assert_eq!(found.len(), 1, "{label} matched {}", found.len());
    found[0]
        .accessible_value()
        .unwrap_or_default()
        .to_string()
}

fn assert_absent(window: &central_shell::Sprint33Host, label: &str) {
    let found = by_label(window, label);
    assert!(
        found.is_empty(),
        "{label} should be absent from the shell, found {}",
        found.len()
    );
}

async fn click_label(window: &central_shell::Sprint33Host, label: &str) {
    let found = by_label(window, label);
    assert_eq!(found.len(), 1, "{label} matched {}", found.len());
    found[0].single_click(PointerEventButton::Left).await;
}

include!("dewey_select.rs");
