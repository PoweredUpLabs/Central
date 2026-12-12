//! Grouped central-shell integration harness (`cvs_other`).
//! Each suite case runs in its own process so Slint's testing backend (one init
//! per process) works under the sprint-34 binary grouping.

#[path = "suite/_slint_backend_shim.rs"]
mod i_slint_backend_testing;

#[path = "suite/cvs_dsh_010_001.rs"]
mod cvs_dsh_010_001;
#[path = "suite/cvs_dsh_110_201.rs"]
mod cvs_dsh_110_201;
#[path = "suite/cvs_dsh_110_202.rs"]
mod cvs_dsh_110_202;
#[path = "suite/cvs_dsh_210_101.rs"]
mod cvs_dsh_210_101;
#[path = "suite/cvs_dsh_220_101.rs"]
mod cvs_dsh_220_101;
#[path = "suite/cvs_dsh_310_101.rs"]
mod cvs_dsh_310_101;
#[path = "suite/cvs_dsh_310_102.rs"]
mod cvs_dsh_310_102;
#[path = "suite/cvs_dsh_310_103.rs"]
mod cvs_dsh_310_103;
#[path = "suite/cvs_dsh_310_104.rs"]
mod cvs_dsh_310_104;
#[path = "suite/cvs_dsh_310_105.rs"]
mod cvs_dsh_310_105;
#[path = "suite/cvs_pnl_030_001.rs"]
mod cvs_pnl_030_001;
#[path = "suite/cvs_pnl_030_201.rs"]
mod cvs_pnl_030_201;
#[path = "suite/cvs_shr_110_101.rs"]
mod cvs_shr_110_101;
#[path = "suite/cvs_shr_110_102.rs"]
mod cvs_shr_110_102;
#[path = "suite/cvs_shr_210_101.rs"]
mod cvs_shr_210_101;
#[path = "suite/cvs_shr_210_102.rs"]
mod cvs_shr_210_102;
#[path = "suite/cvs_shr_210_103.rs"]
mod cvs_shr_210_103;
#[path = "suite/cvs_shr_210_401.rs"]
mod cvs_shr_210_401;
#[path = "suite/cvs_shr_220_201.rs"]
mod cvs_shr_220_201;
#[path = "suite/cvs_shr_220_202.rs"]
mod cvs_shr_220_202;
#[path = "suite/cvs_shr_230_202.rs"]
mod cvs_shr_230_202;
#[path = "suite/cvs_shr_250_101.rs"]
mod cvs_shr_250_101;
#[path = "suite/cvs_shr_250_401.rs"]
mod cvs_shr_250_401;
#[path = "suite/cvs_shr_270_101.rs"]
mod cvs_shr_270_101;
#[path = "suite/cvs_shr_420_401.rs"]
mod cvs_shr_420_401;
#[path = "suite/cvs_shr_910_101.rs"]
mod cvs_shr_910_101;
#[path = "suite/shl_io_010.rs"]
mod shl_io_010;
#[path = "suite/shl_set_230_203.rs"]
mod shl_set_230_203;
#[path = "suite/shl_set_230_301.rs"]
mod shl_set_230_301;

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
        ("cvs_dsh_010_001", "cvs_dsh_010_001_bento_canvas_routes_widget_slots") => {
            cvs_dsh_010_001::cvs_dsh_010_001_bento_canvas_routes_widget_slots()
        }
        ("cvs_dsh_110_201", "cvs_dsh_110_201_add_widget_toolbar") => {
            cvs_dsh_110_201::cvs_dsh_110_201_add_widget_toolbar()
        }
        ("cvs_dsh_110_202", "cvs_dsh_110_202_customize_dashboard_layout") => {
            cvs_dsh_110_202::cvs_dsh_110_202_customize_dashboard_layout()
        }
        ("cvs_dsh_210_101", "cvs_dsh_210_101_global_command_center_view") => {
            cvs_dsh_210_101::cvs_dsh_210_101_global_command_center_view()
        }
        ("cvs_dsh_220_101", "cvs_dsh_220_101_space_overview_dashboard_view") => {
            cvs_dsh_220_101::cvs_dsh_220_101_space_overview_dashboard_view()
        }
        ("cvs_dsh_310_101", "cvs_dsh_310_101_quick_capture_card") => {
            cvs_dsh_310_101::cvs_dsh_310_101_quick_capture_card()
        }
        ("cvs_dsh_310_102", "cvs_dsh_310_102_today_schedule_card") => {
            cvs_dsh_310_102::cvs_dsh_310_102_today_schedule_card()
        }
        ("cvs_dsh_310_103", "cvs_dsh_310_103_pinned_objects_card") => {
            cvs_dsh_310_103::cvs_dsh_310_103_pinned_objects_card()
        }
        ("cvs_dsh_310_104", "cvs_dsh_310_104_storage_health_card") => {
            cvs_dsh_310_104::cvs_dsh_310_104_storage_health_card()
        }
        ("cvs_dsh_310_105", "cvs_dsh_310_105_file_backup_widget_counts") => {
            cvs_dsh_310_105::cvs_dsh_310_105_file_backup_widget_counts()
        }
        ("cvs_pnl_030_001", "cvs_pnl_030_001_setup_modal_opens_from_ctrl_k") => {
            cvs_pnl_030_001::cvs_pnl_030_001_setup_modal_opens_from_ctrl_k()
        }
        ("cvs_pnl_030_201", "cvs_pnl_030_201_footer_moves_steps_and_closes") => {
            cvs_pnl_030_201::cvs_pnl_030_201_footer_moves_steps_and_closes()
        }
        ("cvs_shr_110_101", "cvs_shr_110_101_chip_counts_filter_by_kind") => {
            cvs_shr_110_101::cvs_shr_110_101_chip_counts_filter_by_kind()
        }
        ("cvs_shr_110_102", "cvs_shr_110_102_grantee_cards") => {
            cvs_shr_110_102::cvs_shr_110_102_grantee_cards()
        }
        ("cvs_shr_250_101", "cvs_shr_250_101_grantee_detail_opens") => {
            cvs_shr_250_101::cvs_shr_250_101_grantee_detail_opens()
        }
        ("cvs_shr_250_401", "cvs_shr_250_401_detail_switches") => {
            cvs_shr_250_401::cvs_shr_250_401_detail_switches()
        }
        ("cvs_shr_270_101", "cvs_shr_270_101_activity_lists_changes") => {
            cvs_shr_270_101::cvs_shr_270_101_activity_lists_changes()
        }
        ("cvs_shr_420_401", "cvs_shr_420_401_confirm_before_big_switch_off") => {
            cvs_shr_420_401::cvs_shr_420_401_confirm_before_big_switch_off()
        }
        ("cvs_shr_910_101", "cvs_shr_910_101_empty_state") => {
            cvs_shr_910_101::cvs_shr_910_101_empty_state()
        }
        ("cvs_shr_210_101", "cvs_shr_210_101_outbound_shared_objects_table") => {
            cvs_shr_210_101::cvs_shr_210_101_outbound_shared_objects_table()
        }
        ("cvs_shr_210_102", "cvs_shr_210_102_inbound_shared_objects_table") => {
            cvs_shr_210_102::cvs_shr_210_102_inbound_shared_objects_table()
        }
        ("cvs_shr_210_103", "cvs_shr_210_103_group_grants_by_space") => {
            cvs_shr_210_103::cvs_shr_210_103_group_grants_by_space()
        }
        ("cvs_shr_210_401", "cvs_shr_210_401_one_click_revoke_share") => {
            cvs_shr_210_401::cvs_shr_210_401_one_click_revoke_share()
        }
        ("cvs_shr_220_201", "cvs_shr_220_201_members_invite_and_leave_are_ucan_capabilities") => {
            cvs_shr_220_201::cvs_shr_220_201_members_invite_and_leave_are_ucan_capabilities()
        }
        ("cvs_shr_220_202", "cvs_shr_220_202_holder_hands_space_root_to_member") => {
            cvs_shr_220_202::cvs_shr_220_202_holder_hands_space_root_to_member()
        }
        ("cvs_shr_230_202", "cvs_shr_230_202_removal_offers_export_then_drops_open_access") => {
            cvs_shr_230_202::cvs_shr_230_202_removal_offers_export_then_drops_open_access()
        }
        ("shl_io_010", "shl_io_010_201_import_summary_ui") => {
            shl_io_010::shl_io_010_201_import_summary_ui()
        }
        ("shl_io_010", "shl_io_010_202_export_scope_ui") => {
            shl_io_010::shl_io_010_202_export_scope_ui()
        }
        ("shl_set_230_203", "shl_set_230_203_agent_name_tier_scopes_and_port") => {
            shl_set_230_203::shl_set_230_203_agent_name_tier_scopes_and_port()
        }
        ("shl_set_230_301", "shl_set_230_301_keys_ui") => {
            shl_set_230_301::shl_set_230_301_keys_ui()
        }
        other => panic!("unhandled test {other:?}"),
    }
}

const TESTS: &[(&str, &str)] = &[
    (
        "cvs_pnl_030_001",
        "cvs_pnl_030_001_setup_modal_opens_from_ctrl_k",
    ),
    (
        "cvs_pnl_030_201",
        "cvs_pnl_030_201_footer_moves_steps_and_closes",
    ),
    (
        "cvs_dsh_010_001",
        "cvs_dsh_010_001_bento_canvas_routes_widget_slots",
    ),
    ("cvs_dsh_110_201", "cvs_dsh_110_201_add_widget_toolbar"),
    (
        "cvs_dsh_110_202",
        "cvs_dsh_110_202_customize_dashboard_layout",
    ),
    (
        "cvs_dsh_210_101",
        "cvs_dsh_210_101_global_command_center_view",
    ),
    (
        "cvs_dsh_220_101",
        "cvs_dsh_220_101_space_overview_dashboard_view",
    ),
    ("cvs_dsh_310_101", "cvs_dsh_310_101_quick_capture_card"),
    ("cvs_dsh_310_102", "cvs_dsh_310_102_today_schedule_card"),
    ("cvs_dsh_310_103", "cvs_dsh_310_103_pinned_objects_card"),
    ("cvs_dsh_310_104", "cvs_dsh_310_104_storage_health_card"),
    (
        "cvs_dsh_310_105",
        "cvs_dsh_310_105_file_backup_widget_counts",
    ),
    (
        "cvs_shr_110_101",
        "cvs_shr_110_101_chip_counts_filter_by_kind",
    ),
    ("cvs_shr_110_102", "cvs_shr_110_102_grantee_cards"),
    ("cvs_shr_250_101", "cvs_shr_250_101_grantee_detail_opens"),
    ("cvs_shr_250_401", "cvs_shr_250_401_detail_switches"),
    ("cvs_shr_270_101", "cvs_shr_270_101_activity_lists_changes"),
    (
        "cvs_shr_420_401",
        "cvs_shr_420_401_confirm_before_big_switch_off",
    ),
    ("cvs_shr_910_101", "cvs_shr_910_101_empty_state"),
    (
        "cvs_shr_210_101",
        "cvs_shr_210_101_outbound_shared_objects_table",
    ),
    (
        "cvs_shr_210_102",
        "cvs_shr_210_102_inbound_shared_objects_table",
    ),
    ("cvs_shr_210_103", "cvs_shr_210_103_group_grants_by_space"),
    ("cvs_shr_210_401", "cvs_shr_210_401_one_click_revoke_share"),
    (
        "cvs_shr_220_201",
        "cvs_shr_220_201_members_invite_and_leave_are_ucan_capabilities",
    ),
    (
        "cvs_shr_220_202",
        "cvs_shr_220_202_holder_hands_space_root_to_member",
    ),
    (
        "cvs_shr_230_202",
        "cvs_shr_230_202_removal_offers_export_then_drops_open_access",
    ),
    ("shl_io_010", "shl_io_010_201_import_summary_ui"),
    ("shl_io_010", "shl_io_010_202_export_scope_ui"),
    (
        "shl_set_230_203",
        "shl_set_230_203_agent_name_tier_scopes_and_port",
    ),
    ("shl_set_230_301", "shl_set_230_301_keys_ui"),
];
