//! Shared Slint harness for Sprint 13. One integration-test binary may call this once.

use std::cell::Cell;
use std::future::Future;
use std::rc::Rc;

use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

struct QuitOnDrop;

impl Drop for QuitOnDrop {
    fn drop(&mut self) {
        let _ = slint::quit_event_loop();
    }
}

pub fn with_shell<F, Fut>(check: F)
where
    F: FnOnce(central_shell::CentralWin11Shell) -> Fut + 'static,
    Fut: Future<Output = ()> + 'static,
{
    i_slint_backend_testing::init_integration_test_with_system_time();
    let finished = Rc::new(Cell::new(false));
    let flag = finished.clone();
    slint::spawn_local(async move {
        let _quit = QuitOnDrop;
        let window = central_shell::CentralWin11Shell::new().expect("shell window");
        window.show().expect("show shell");
        central_shell::wire_tol_tools(&window);
        check(window).await;
        flag.set(true);
    })
    .expect("spawn shell test");
    slint::run_event_loop().expect("event loop");
    assert!(finished.get(), "shell test panicked before it finished");
}

pub fn label(window: &central_shell::CentralWin11Shell, id: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(window, id).collect()
}

pub fn inside(outer: &ElementHandle, inner: &ElementHandle) -> bool {
    let outer_pos = outer.absolute_position();
    let inner_pos = inner.absolute_position();
    let outer_size = outer.size();
    let inner_size = inner.size();
    inner_pos.x >= outer_pos.x - 1.0
        && inner_pos.y >= outer_pos.y - 1.0
        && inner_pos.x + inner_size.width <= outer_pos.x + outer_size.width + 1.0
        && inner_pos.y + inner_size.height <= outer_pos.y + outer_size.height + 1.0
}
