//! Automated twins of the manual cases in Kiwi TCMS (see `tools/kiwi/`).
//!
//! `cargo test -p central-shell --test kiwi -- [key or prefix]...`
//!
//! Each case runs in its own processes with a throwaway HOME and no OS keyring, so it can
//! never reach a real vault. A "reopen" is a second process on the same folder.

use std::process::{Command, ExitCode};

#[path = "suite/_slint_backend_shim.rs"]
mod i_slint_backend_testing;

#[path = "kiwi/bell.rs"]
mod bell;
#[path = "kiwi/harness.rs"]
mod harness;
#[path = "kiwi/home.rs"]
mod home;
#[path = "kiwi/menu.rs"]
mod menu;
#[path = "kiwi/objects.rs"]
mod objects;
#[path = "kiwi/seeded.rs"]
mod seeded;
#[path = "kiwi/vault_entry.rs"]
mod vault_entry;

fn cases() -> impl Iterator<Item = &'static harness::Case> {
    [
        vault_entry::CASES,
        menu::CASES,
        bell::CASES,
        objects::CASES,
        home::CASES,
    ]
    .into_iter()
    .flatten()
}

fn main() -> ExitCode {
    if let Ok(child) = std::env::var("KIWI_CASE") {
        let (key, phase) = child.split_once('@').expect("case@phase");
        let phase: usize = phase.parse().expect("phase number");
        let dir = std::path::PathBuf::from(std::env::var("KIWI_DIR").expect("KIWI_DIR"));
        let case = cases().find(|c| c.key == key).expect("known case");
        (case.phases[phase])(dir);
        return ExitCode::SUCCESS;
    }

    let wanted: Vec<String> = std::env::args()
        .skip(1)
        .filter(|a| !a.starts_with('-'))
        .collect();
    let exe = std::env::current_exe().expect("current exe");
    let mut failed = 0;
    for case in cases() {
        if !wanted.is_empty() && !wanted.iter().any(|w| case.key.starts_with(w.as_str())) {
            continue;
        }
        let home = tempfile::tempdir().expect("temp home");
        let mut problem = None;
        for phase in 0..case.phases.len() {
            let out = Command::new(&exe)
                .env("KIWI_CASE", format!("{}@{phase}", case.key))
                .env("KIWI_DIR", home.path())
                .env("HOME", home.path())
                .env("XDG_DATA_HOME", home.path().join("data"))
                .env("XDG_CONFIG_HOME", home.path().join("config"))
                .env("XDG_STATE_HOME", home.path().join("state"))
                .env("XDG_CACHE_HOME", home.path().join("cache"))
                .env("DBUS_SESSION_BUS_ADDRESS", "unix:path=/nonexistent")
                .env("CENTRAL_VAULT_KEY_FILE_ONLY", "1")
                .env_remove("CENTRAL_DATA_DIR")
                .env_remove("CENTRAL_STATE_DIR")
                .output()
                .expect("run case");
            if !out.status.success() {
                let err = String::from_utf8_lossy(&out.stderr);
                let tail: Vec<&str> = err.lines().rev().take(6).collect();
                let tail: Vec<&str> = tail.into_iter().rev().collect();
                problem = Some(format!("phase {phase}: {}", tail.join(" | ")));
                break;
            }
        }
        match problem {
            None => println!("KIWI {} PASS", case.key),
            Some(why) => {
                failed += 1;
                println!("KIWI {} FAIL {why}", case.key);
            }
        }
    }
    if failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
