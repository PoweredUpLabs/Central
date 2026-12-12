//! `PLG.AIX.660.201.COR` — child-process supervisor in the AI plugin (#142).

#![cfg(unix)]

use std::time::{Duration, Instant};

use central_plugin_ai::agent::children::{ChildSpec, ChildSupervisor};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

fn alive(pid: i32) -> bool {
    // Signal 0 checks existence without touching the process. A zombie still counts, so
    // callers poll briefly after a kill for the parent to reap it.
    nix::sys::signal::kill(nix::unistd::Pid::from_raw(pid), None).is_ok()
}

async fn gone_within(pid: i32, limit: Duration) -> bool {
    let start = Instant::now();
    while start.elapsed() < limit {
        if !alive(pid) || is_zombie(pid) {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    false
}

fn is_zombie(pid: i32) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat"))
        .ok()
        .and_then(|stat| {
            stat.rsplit_once(") ")
                .map(|(_, rest)| rest.starts_with('Z'))
        })
        .unwrap_or(false)
}

/// Dewey: `PLG.AIX.660.201.COR`
#[test]
fn plg_aix_660_201_supervisor_spawns_talks_and_kills_without_orphans() {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(supervisor_round_trip());
}

async fn supervisor_round_trip() {
    let sup = ChildSupervisor::with_grace(Duration::from_millis(300));

    // 1. Spawn a stdio child, write to its stdin and read its stdout.
    let echo = sup
        .spawn(
            &ChildSpec::new("sh")
                .args(["-c", "read line; echo \"got:$line:$TOKEN\""])
                .env("TOKEN", "fake-token"),
        )
        .expect("spawn echo");
    let mut stdin = echo.stdin;
    stdin.write_all(b"hello\n").await.expect("write");
    stdin.flush().await.expect("flush");
    let mut lines = BufReader::new(echo.stdout).lines();
    let line = lines.next_line().await.expect("read").expect("a line");
    assert_eq!(line, "got:hello:fake-token");

    // Working folder is honoured.
    let dir = tempfile::tempdir().expect("tempdir");
    let pwd = sup
        .spawn(&ChildSpec::new("sh").args(["-c", "pwd"]).cwd(dir.path()))
        .expect("spawn pwd");
    let got = BufReader::new(pwd.stdout)
        .lines()
        .next_line()
        .await
        .expect("read")
        .expect("a line");
    assert_eq!(
        std::fs::canonicalize(got).expect("canon"),
        std::fs::canonicalize(dir.path()).expect("canon")
    );

    // A missing program is a clear error, not a panic.
    assert!(sup
        .spawn(&ChildSpec::new("central-no-such-program-xyz"))
        .is_err());

    // 2. Kill one child that ignores SIGTERM and has a grandchild: the grace period passes,
    //    then the whole group is force-killed, so no orphan remains.
    let stubborn = sup
        .spawn(&ChildSpec::new("sh").args(["-c", "trap '' TERM; sleep 30 & echo $!; wait"]))
        .expect("spawn stubborn");
    let grandchild: i32 = BufReader::new(stubborn.stdout)
        .lines()
        .next_line()
        .await
        .expect("read")
        .expect("pid line")
        .trim()
        .parse()
        .expect("pid");
    let leader = i32::try_from(stubborn.pid).expect("pid");
    assert!(sup.is_running(stubborn.id));
    assert!(alive(grandchild));
    let start = Instant::now();
    sup.kill(stubborn.id).await.expect("kill");
    let took = start.elapsed();
    assert!(
        took >= Duration::from_millis(250),
        "waited the grace period: {took:?}"
    );
    assert!(took < Duration::from_secs(3), "forced in time: {took:?}");
    assert!(!sup.is_running(stubborn.id));
    assert!(
        gone_within(leader, Duration::from_secs(1)).await,
        "leader gone"
    );
    assert!(
        gone_within(grandchild, Duration::from_secs(1)).await,
        "grandchild gone"
    );
    assert!(sup.kill(stubborn.id).await.is_err(), "unknown after kill");

    // 3. Cancel sends SIGTERM: a polite child exits on its own.
    let polite = sup
        .spawn(&ChildSpec::new("sleep").arg("30"))
        .expect("spawn polite");
    sup.cancel(polite.id).expect("cancel");
    let start = Instant::now();
    while sup.is_running(polite.id) && start.elapsed() < Duration::from_secs(2) {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(!sup.is_running(polite.id), "cancelled child exited");

    // 4. Kill all: three children (one stubborn, with grandchildren) are gone within 3 s.
    let mut pids = Vec::new();
    let mut kept = Vec::new();
    for script in [
        "sleep 30",
        "trap '' TERM; sleep 30 & echo $!; wait",
        "sleep 30 & echo $!; wait",
    ] {
        let child = sup
            .spawn(&ChildSpec::new("sh").args(["-c", script]))
            .expect("spawn");
        pids.push(i32::try_from(child.pid).expect("pid"));
        if script.contains("echo") {
            let gc: i32 = BufReader::new(child.stdout)
                .lines()
                .next_line()
                .await
                .expect("read")
                .expect("pid line")
                .trim()
                .parse()
                .expect("pid");
            pids.push(gc);
        } else {
            kept.push(child.stdout);
        }
    }
    assert_eq!(sup.live_count(), 3);
    let start = Instant::now();
    let results = sup.kill_all().await;
    assert_eq!(results.len(), 3);
    assert!(results.iter().all(|(_, r)| r.is_ok()), "{results:?}");
    assert!(
        start.elapsed() < Duration::from_secs(3),
        "kill all under 3 s"
    );
    assert_eq!(sup.live_count(), 0);
    for pid in pids {
        assert!(
            gone_within(pid, Duration::from_secs(1)).await,
            "pid {pid} gone"
        );
    }
    drop(kept);
}
