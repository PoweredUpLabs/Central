//! Grouped central-shell integration harness (`sprints`).
//! Each suite case runs in its own process so Slint's testing backend (one init
//! per process) works under the sprint-34 binary grouping.
//! Sprint 59 removed proof/session/demo harness modules (25–30).

#[path = "suite/_slint_backend_shim.rs"]
mod i_slint_backend_testing;

#[path = "suite/sprint15_object_chrome.rs"]
mod sprint15_object_chrome;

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
        ("sprint15_object_chrome", "cvs_blk_140_001") => sprint15_object_chrome::cvs_blk_140_001(),
        ("sprint15_object_chrome", "cvs_blk_130_101") => sprint15_object_chrome::cvs_blk_130_101(),
        ("sprint15_object_chrome", "cvs_scm_410_101") => sprint15_object_chrome::cvs_scm_410_101(),
        ("sprint15_object_chrome", "cvs_scm_410_201") => sprint15_object_chrome::cvs_scm_410_201(),
        ("sprint15_object_chrome", "cvs_scm_410_202") => sprint15_object_chrome::cvs_scm_410_202(),
        ("sprint15_object_chrome", "cvs_blk_410_001") => sprint15_object_chrome::cvs_blk_410_001(),
        ("sprint15_object_chrome", "cvs_blk_410_202") => sprint15_object_chrome::cvs_blk_410_202(),
        ("sprint15_object_chrome", "cvs_blk_410_203") => sprint15_object_chrome::cvs_blk_410_203(),
        ("sprint15_object_chrome", "cvs_blk_410_204") => sprint15_object_chrome::cvs_blk_410_204(),
        ("sprint15_object_chrome", "cvs_blk_410_205") => sprint15_object_chrome::cvs_blk_410_205(),
        ("sprint15_object_chrome", "cvs_shr_410_401") => sprint15_object_chrome::cvs_shr_410_401(),
        ("sprint15_object_chrome", "cvs_blk_160_101") => sprint15_object_chrome::cvs_blk_160_101(),
        ("sprint15_object_chrome", "cvs_blk_160_201") => sprint15_object_chrome::cvs_blk_160_201(),
        ("sprint15_object_chrome", "cvs_blk_400_201") => sprint15_object_chrome::cvs_blk_400_201(),
        ("sprint15_object_chrome", "cvs_blk_110_204") => sprint15_object_chrome::cvs_blk_110_204(),
        _ => panic!("unknown test {module}::{test}"),
    }
}

const TESTS: &[(&str, &str)] = &[
    ("sprint15_object_chrome", "cvs_blk_140_001"),
    ("sprint15_object_chrome", "cvs_blk_130_101"),
    ("sprint15_object_chrome", "cvs_scm_410_101"),
    ("sprint15_object_chrome", "cvs_scm_410_201"),
    ("sprint15_object_chrome", "cvs_scm_410_202"),
    ("sprint15_object_chrome", "cvs_blk_410_001"),
    ("sprint15_object_chrome", "cvs_blk_410_202"),
    ("sprint15_object_chrome", "cvs_blk_410_203"),
    ("sprint15_object_chrome", "cvs_blk_410_204"),
    ("sprint15_object_chrome", "cvs_blk_410_205"),
    ("sprint15_object_chrome", "cvs_shr_410_401"),
    ("sprint15_object_chrome", "cvs_blk_160_101"),
    ("sprint15_object_chrome", "cvs_blk_160_201"),
    ("sprint15_object_chrome", "cvs_blk_400_201"),
    ("sprint15_object_chrome", "cvs_blk_110_204"),
];
