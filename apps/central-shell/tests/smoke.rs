//! Grouped central-shell integration harness (`smoke`).
//! Each suite case runs in its own process so Slint's testing backend (one init
//! per process) works under the sprint-34 binary grouping.

#[path = "suite/_slint_backend_shim.rs"]
mod i_slint_backend_testing;

#[path = "suite/eng_qah_020.rs"]
mod eng_qah_020;
#[path = "suite/shell_ui_smoke.rs"]
mod shell_ui_smoke;
#[path = "suite/voice_embedded_smoke.rs"]
mod voice_embedded_smoke;

use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--list") {
        for (module, test) in TESTS {
            println!("{module}::{test}: test");
        }
        println!();
        return ExitCode::SUCCESS;
    }

    if let Ok(child) = std::env::var("CENTRAL_SHELL_TEST_CHILD") {
        for (module, test) in TESTS {
            let key = format!("{module}::{test}");
            if key == child {
                dispatch(module, test);
                return ExitCode::SUCCESS;
            }
        }
        eprintln!("unknown CENTRAL_SHELL_TEST_CHILD={child}");
        return ExitCode::from(2);
    }

    let exe = std::env::current_exe().expect("current exe");
    let filter = args
        .iter()
        .skip(1)
        .find(|a| !a.starts_with('-') && *a != "--")
        .cloned();
    let exact = args.iter().any(|a| a == "--exact");

    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut failures = Vec::new();
    for (module, test) in TESTS {
        let key = format!("{module}::{test}");
        if let Some(ref f) = filter {
            if exact {
                if &key != f && *test != f.as_str() {
                    continue;
                }
            } else if !key.contains(f) && !test.contains(f) {
                continue;
            }
        }
        print!("test {key} ... ");
        let status = Command::new(&exe)
            .env("CENTRAL_SHELL_TEST_CHILD", &key)
            .status()
            .expect("spawn child test");
        if status.success() {
            println!("ok");
            passed += 1;
        } else {
            println!("FAILED");
            failed += 1;
            failures.push(key);
        }
    }

    println!();
    if !failures.is_empty() {
        println!("failures:");
        for f in &failures {
            println!("    {f}");
        }
        println!();
    }
    if failed == 0 {
        println!(
            "test result: ok. {passed} passed; {failed} failed; 0 ignored; 0 measured; 0 filtered out"
        );
        ExitCode::SUCCESS
    } else {
        println!(
            "test result: FAILED. {passed} passed; {failed} failed; 0 ignored; 0 measured; 0 filtered out"
        );
        ExitCode::from(1)
    }
}

fn dispatch(module: &str, test: &str) {
    match (module, test) {
        ("eng_qah_020", "eng_qah_020_201_shell_tests_link_into_grouped_binaries") => {
            eng_qah_020::eng_qah_020_201_shell_tests_link_into_grouped_binaries()
        }
        ("eng_qah_020", "eng_qah_020_202_engine_job_excludes_shell") => {
            eng_qah_020::eng_qah_020_202_engine_job_excludes_shell()
        }
        ("eng_qah_020", "eng_qah_020_101_proof_surface_report") => {
            eng_qah_020::eng_qah_020_101_proof_surface_report()
        }
        ("shell_ui_smoke", "eng_qah_010_101_slint_ui_smoke_harness_opens_settings") => {
            shell_ui_smoke::eng_qah_010_101_slint_ui_smoke_harness_opens_settings()
        }
        ("voice_embedded_smoke", "embedded_voice_serves_healthz") => {
            voice_embedded_smoke::embedded_voice_serves_healthz()
        }
        ("voice_embedded_smoke", "embedded_voice_status_includes_connection") => {
            voice_embedded_smoke::embedded_voice_status_includes_connection()
        }
        other => panic!("unhandled test {other:?}"),
    }
}

const TESTS: &[(&str, &str)] = &[
    (
        "eng_qah_020",
        "eng_qah_020_201_shell_tests_link_into_grouped_binaries",
    ),
    ("eng_qah_020", "eng_qah_020_202_engine_job_excludes_shell"),
    ("eng_qah_020", "eng_qah_020_101_proof_surface_report"),
    (
        "shell_ui_smoke",
        "eng_qah_010_101_slint_ui_smoke_harness_opens_settings",
    ),
    ("voice_embedded_smoke", "embedded_voice_serves_healthz"),
    (
        "voice_embedded_smoke",
        "embedded_voice_status_includes_connection",
    ),
];
