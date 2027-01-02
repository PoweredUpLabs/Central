//! Shared helpers: run a check against the real shell window and click its controls.

use std::future::Future;
use std::time::Duration;

use ::i_slint_backend_testing::{init_integration_test_with_system_time, ElementHandle};
use central_shell::CentralShell;
use slint::platform::{PointerEventButton, WindowEvent};
use slint::ComponentHandle;

pub struct Case {
    pub key: &'static str,
    pub phases: &'static [fn(std::path::PathBuf)],
}

pub fn run<Fut>(f: impl FnOnce(CentralShell) -> Fut + 'static)
where
    Fut: Future<Output = ()> + 'static,
{
    init_integration_test_with_system_time();
    run_again(f);
}

/// `run` for a process whose test backend is already set up.
pub fn run_again<Fut>(f: impl FnOnce(CentralShell) -> Fut + 'static)
where
    Fut: Future<Output = ()> + 'static,
{
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let flag = done.clone();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("tokio");
    let _guard = runtime.enter();
    slint::spawn_local(async move {
        let window = CentralShell::new().expect("shell window");
        window
            .window()
            .set_size(slint::LogicalSize::new(1280.0, 900.0));
        window.show().unwrap();
        f(window).await;
        flag.set(true);
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    assert!(done.get(), "the check stopped before it finished");
}

pub fn found(window: &CentralShell, code: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(window, code).collect()
}

pub fn one(window: &CentralShell, code: &str) -> ElementHandle {
    let mut all = found(window, code);
    assert_eq!(all.len(), 1, "expected one \"{code}\", found {}", all.len());
    all.remove(0)
}

pub async fn wait(ms: u64) {
    let (done, waker) = (
        std::rc::Rc::new(std::cell::Cell::new(false)),
        std::rc::Rc::new(std::cell::RefCell::new(None::<std::task::Waker>)),
    );
    let (d, w) = (done.clone(), waker.clone());
    slint::Timer::single_shot(Duration::from_millis(ms), move || {
        d.set(true);
        if let Some(waker) = w.borrow_mut().take() {
            waker.wake();
        }
    });
    std::future::poll_fn(move |cx| {
        if done.get() {
            std::task::Poll::Ready(())
        } else {
            *waker.borrow_mut() = Some(cx.waker().clone());
            std::task::Poll::Pending
        }
    })
    .await;
}

pub async fn click(window: &CentralShell, code: &str) {
    one(window, code)
        .single_click(PointerEventButton::Left)
        .await;
}

/// A real press and release near the left edge, for rows wider than their hit area.
pub fn click_left(window: &CentralShell, code: &str) {
    let part = one(window, code);
    let (at, size) = (part.absolute_position(), part.size());
    let position = slint::LogicalPosition::new(at.x + 24.0, at.y + size.height / 2.0);
    let button = PointerEventButton::Left;
    for event in [
        WindowEvent::PointerMoved { position },
        WindowEvent::PointerPressed { position, button },
        WindowEvent::PointerReleased { position, button },
    ] {
        window.window().dispatch_event(event);
    }
}

pub async fn walk(window: &CentralShell, labels: &[&str]) {
    for label in labels {
        click(window, label).await;
    }
}
