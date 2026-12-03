use std::future::Future;

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

fn run_sprint31<F, Fut>(body: F)
where
    F: FnOnce(central_shell::Sprint31Host) -> Fut + 'static,
    Fut: Future<Output = ()> + 'static,
{
    i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let window = central_shell::Sprint31Host::new().expect("sprint 31 window");
        central_shell::wire_sprint31_host(&window).expect("wire sprint 31");
        window.show().unwrap();
        body(window).await;
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}

fn by_label(window: &central_shell::Sprint31Host, label: &str) -> Vec<ElementHandle> {
    dewey_select(window, label).into_iter().collect()
}

fn label_value(window: &central_shell::Sprint31Host, label: &str) -> String {
    let found = by_label(window, label);
    assert_eq!(found.len(), 1, "{label}");
    found[0]
        .accessible_value()
        .unwrap_or_default()
        .to_string()
}

async fn click_label(window: &central_shell::Sprint31Host, label: &str) {
    let found = by_label(window, label);
    assert_eq!(found.len(), 1, "{label}");
    found[0].single_click(PointerEventButton::Left).await;
}

include!("dewey_select.rs");
