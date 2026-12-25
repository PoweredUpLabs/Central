/// Lets timers, threads and `changed` handlers run until `done`, for at most 20 seconds.
async fn wait_until(done: impl Fn() -> bool) -> bool {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while !done() {
        if std::time::Instant::now() > deadline {
            return false;
        }
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        slint::Timer::single_shot(std::time::Duration::from_millis(20), move || {
            let _ = tx.send(());
        });
        while rx.try_recv().is_err() {
            let mut yielded = false;
            std::future::poll_fn(move |cx| {
                if yielded {
                    std::task::Poll::Ready(())
                } else {
                    yielded = true;
                    cx.waker().wake_by_ref();
                    std::task::Poll::Pending
                }
            })
            .await;
        }
    }
    true
}

type SharedVault = std::sync::Arc<std::sync::Mutex<db_core::VaultManager>>;

fn temp_vault() -> (tempfile::TempDir, SharedVault) {
    let dir = tempfile::tempdir().unwrap();
    let vault = db_core::VaultManager::init_or_load(dir.path()).unwrap();
    (dir, std::sync::Arc::new(std::sync::Mutex::new(vault)))
}
