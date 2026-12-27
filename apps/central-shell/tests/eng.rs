//! Grouped central-shell visual harness (`eng`, ENG.QAH.060 / CNTRL-T-030).
//! One test case per process (Slint testing backend + software renderer).

#[path = "suite/_slint_backend_shim.rs"]
mod i_slint_backend_testing;

#[path = "suite/eng_qah_060_101.rs"]
mod eng_qah_060_101;
#[path = "suite/eng_qah_060_201.rs"]
mod eng_qah_060_201;
#[path = "suite/eng_qah_060_202.rs"]
mod eng_qah_060_202;
#[path = "suite/eng_qah_060_301.rs"]
mod eng_qah_060_301;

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
        ("eng_qah_060_101", "eng_qah_060_101_software_renderer_produces_snapshot") => {
            eng_qah_060_101::eng_qah_060_101_software_renderer_produces_snapshot()
        }
        ("eng_qah_060_201", "eng_qah_060_201_main_shell_desktop_layout") => {
            eng_qah_060_201::eng_qah_060_201_main_shell_desktop_layout()
        }
        ("eng_qah_060_202", "eng_qah_060_202_main_shell_desktop") => {
            eng_qah_060_202::eng_qah_060_202_main_shell_desktop()
        }
        ("eng_qah_060_202", "eng_qah_060_202_main_shell_ultrawide") => {
            eng_qah_060_202::eng_qah_060_202_main_shell_ultrawide()
        }
        ("eng_qah_060_202", "eng_qah_060_202_main_shell_phone") => {
            eng_qah_060_202::eng_qah_060_202_main_shell_phone()
        }
        ("eng_qah_060_202", "eng_qah_060_202_object_editor_desktop") => {
            eng_qah_060_202::eng_qah_060_202_object_editor_desktop()
        }
        ("eng_qah_060_202", "eng_qah_060_202_object_editor_ultrawide") => {
            eng_qah_060_202::eng_qah_060_202_object_editor_ultrawide()
        }
        ("eng_qah_060_202", "eng_qah_060_202_object_editor_phone") => {
            eng_qah_060_202::eng_qah_060_202_object_editor_phone()
        }
        ("eng_qah_060_301", "eng_qah_060_301_export_script_and_manifest_present") => {
            eng_qah_060_301::eng_qah_060_301_export_script_and_manifest_present()
        }
        other => panic!("unhandled test {other:?}"),
    }
}

const TESTS: &[(&str, &str)] = &[
    (
        "eng_qah_060_101",
        "eng_qah_060_101_software_renderer_produces_snapshot",
    ),
    (
        "eng_qah_060_201",
        "eng_qah_060_201_main_shell_desktop_layout",
    ),
    ("eng_qah_060_202", "eng_qah_060_202_main_shell_desktop"),
    ("eng_qah_060_202", "eng_qah_060_202_main_shell_ultrawide"),
    ("eng_qah_060_202", "eng_qah_060_202_main_shell_phone"),
    ("eng_qah_060_202", "eng_qah_060_202_object_editor_desktop"),
    ("eng_qah_060_202", "eng_qah_060_202_object_editor_ultrawide"),
    ("eng_qah_060_202", "eng_qah_060_202_object_editor_phone"),
    (
        "eng_qah_060_301",
        "eng_qah_060_301_export_script_and_manifest_present",
    ),
];
