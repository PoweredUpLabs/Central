//! Grouped central-shell integration harness (`agt_mkt_tol`).
//! Each suite case runs in its own process so Slint's testing backend (one init
//! per process) works under the sprint-34 binary grouping.

#[path = "suite/_slint_backend_shim.rs"]
mod i_slint_backend_testing;

#[path = "suite/agt_arb_410_501_conflict.rs"]
mod agt_arb_410_501_conflict;
#[path = "suite/agt_cmd_210_201_multi.rs"]
mod agt_cmd_210_201_multi;
#[path = "suite/agt_cmd_210_202_background.rs"]
mod agt_cmd_210_202_background;
#[path = "suite/agt_cmd_210_203_procedural.rs"]
mod agt_cmd_210_203_procedural;
#[path = "suite/agt_cmd_210_207.rs"]
mod agt_cmd_210_207;
#[path = "suite/agt_cmd_310_201_local.rs"]
mod agt_cmd_310_201_local;
#[path = "suite/agt_drw_010_001_copilot.rs"]
mod agt_drw_010_001_copilot;
#[path = "suite/agt_drw_210_501_context.rs"]
mod agt_drw_210_501_context;
#[path = "suite/agt_obj_110_401_system.rs"]
mod agt_obj_110_401_system;
#[path = "suite/agt_obj_110_402_temperature.rs"]
mod agt_obj_110_402_temperature;
#[path = "suite/agt_obj_110_403_scoped.rs"]
mod agt_obj_110_403_scoped;
#[path = "suite/agt_obj_110_404_mcp.rs"]
mod agt_obj_110_404_mcp;
#[path = "suite/agt_obj_210_501_persistent.rs"]
mod agt_obj_210_501_persistent;
#[path = "suite/agt_obj_210_502_agent.rs"]
mod agt_obj_210_502_agent;
#[path = "suite/agt_obj_210_503.rs"]
mod agt_obj_210_503;
#[path = "suite/hub_cus_010_401.rs"]
mod hub_cus_010_401;
#[path = "suite/mkt_str_010_001.rs"]
mod mkt_str_010_001;
#[path = "suite/mkt_str_110_101.rs"]
mod mkt_str_110_101;
#[path = "suite/mkt_thb_210_201.rs"]
mod mkt_thb_210_201;
#[path = "suite/mkt_tpk_210_201.rs"]
mod mkt_tpk_210_201;
#[path = "suite/mkt_tpk_210_202.rs"]
mod mkt_tpk_210_202;
#[path = "suite/mkt_tpk_210_203.rs"]
mod mkt_tpk_210_203;
#[path = "suite/mkt_tpl_110_101.rs"]
mod mkt_tpl_110_101;
#[path = "suite/mkt_tpl_210_101.rs"]
mod mkt_tpl_210_101;
#[path = "suite/mkt_tpl_210_201.rs"]
mod mkt_tpl_210_201;
#[path = "suite/mkt_tpl_310_101.rs"]
mod mkt_tpl_310_101;
#[path = "suite/mkt_tpl_910_101.rs"]
mod mkt_tpl_910_101;
#[path = "suite/pck_crm_110_201.rs"]
mod pck_crm_110_201;
#[path = "suite/pck_jrn_110_201.rs"]
mod pck_jrn_110_201;
#[path = "suite/plg_atp_610_201.rs"]
mod plg_atp_610_201;
#[path = "suite/plg_bnk_610_201.rs"]
mod plg_bnk_610_201;
#[path = "suite/plg_gcl_610_201.rs"]
mod plg_gcl_610_201;
#[path = "suite/plg_gml_610_201.rs"]
mod plg_gml_610_201;
#[path = "suite/plg_med_610_201.rs"]
mod plg_med_610_201;
#[path = "suite/plg_nfc_410_401.rs"]
mod plg_nfc_410_401;
#[path = "suite/tol_bil_110_201.rs"]
mod tol_bil_110_201;
#[path = "suite/tol_bil_210_201.rs"]
mod tol_bil_210_201;
#[path = "suite/tol_bil_310_101.rs"]
mod tol_bil_310_101;
#[path = "suite/tol_bil_350_201.rs"]
mod tol_bil_350_201;
#[path = "suite/tol_bil_510_501.rs"]
mod tol_bil_510_501;
#[path = "suite/tol_cal_310_201.rs"]
mod tol_cal_310_201;
#[path = "suite/tol_ldg_010_201.rs"]
mod tol_ldg_010_201;
#[path = "suite/tol_ldg_110_201.rs"]
mod tol_ldg_110_201;
#[path = "suite/tol_ldg_210_201.rs"]
mod tol_ldg_210_201;
#[path = "suite/tol_ldg_220_201.rs"]
mod tol_ldg_220_201;
#[path = "suite/tol_ldg_310_101.rs"]
mod tol_ldg_310_101;
#[path = "suite/tol_ldg_510_501.rs"]
mod tol_ldg_510_501;
#[path = "suite/tol_tim_110_201.rs"]
mod tol_tim_110_201;
#[path = "suite/tol_tim_210_201.rs"]
mod tol_tim_210_201;
#[path = "suite/tol_tim_310_101.rs"]
mod tol_tim_310_101;
#[path = "suite/tol_tim_350_201.rs"]
mod tol_tim_350_201;
#[path = "suite/tol_vot_110_201.rs"]
mod tol_vot_110_201;
#[path = "suite/tol_vot_210_201.rs"]
mod tol_vot_210_201;
#[path = "suite/tol_vot_310_101.rs"]
mod tol_vot_310_101;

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
        ("agt_arb_410_501_conflict", "agt_arb_410_501_conflict_pick_winner_card") => {
            agt_arb_410_501_conflict::agt_arb_410_501_conflict_pick_winner_card()
        }
        ("agt_cmd_210_201_multi", "agt_cmd_210_201_multi_agent_command_center") => {
            agt_cmd_210_201_multi::agt_cmd_210_201_multi_agent_command_center()
        }
        ("agt_cmd_210_202_background", "agt_cmd_210_202_background_task_monitor") => {
            agt_cmd_210_202_background::agt_cmd_210_202_background_task_monitor()
        }
        ("agt_cmd_210_203_procedural", "agt_cmd_210_203_procedural_memory_browser") => {
            agt_cmd_210_203_procedural::agt_cmd_210_203_procedural_memory_browser()
        }
        ("agt_cmd_210_207", "agt_cmd_210_207_ai_surfaces_absent_until_turned_on") => {
            agt_cmd_210_207::agt_cmd_210_207_ai_surfaces_absent_until_turned_on()
        }
        ("agt_cmd_310_201_local", "agt_cmd_310_201_local_gguf_model_manager") => {
            agt_cmd_310_201_local::agt_cmd_310_201_local_gguf_model_manager()
        }
        ("agt_drw_010_001_copilot", "agt_drw_010_001_copilot_drawer_chrome") => {
            agt_drw_010_001_copilot::agt_drw_010_001_copilot_drawer_chrome()
        }
        ("agt_drw_210_501_context", "agt_drw_210_501_context_aware_chat") => {
            agt_drw_210_501_context::agt_drw_210_501_context_aware_chat()
        }
        ("agt_obj_110_401_system", "agt_obj_110_401_system_prompt_editor") => {
            agt_obj_110_401_system::agt_obj_110_401_system_prompt_editor()
        }
        ("agt_obj_110_402_temperature", "agt_obj_110_402_temperature_and_routing") => {
            agt_obj_110_402_temperature::agt_obj_110_402_temperature_and_routing()
        }
        ("agt_obj_110_403_scoped", "agt_obj_110_403_scoped_space_memory_lock") => {
            agt_obj_110_403_scoped::agt_obj_110_403_scoped_space_memory_lock()
        }
        ("agt_obj_110_404_mcp", "agt_obj_110_404_mcp_tool_grant_checkboxes") => {
            agt_obj_110_404_mcp::agt_obj_110_404_mcp_tool_grant_checkboxes()
        }
        ("agt_obj_210_501_persistent", "agt_obj_210_501_persistent_conversation_thread") => {
            agt_obj_210_501_persistent::agt_obj_210_501_persistent_conversation_thread()
        }
        ("agt_obj_210_502_agent", "agt_obj_210_502_agent_to_agent_query_hooks") => {
            agt_obj_210_502_agent::agt_obj_210_502_agent_to_agent_query_hooks()
        }
        ("agt_obj_210_503", "agt_obj_210_503_create_and_bulk_edit_in_invited_space") => {
            agt_obj_210_503::agt_obj_210_503_create_and_bulk_edit_in_invited_space()
        }
        ("hub_cus_010_401", "hub_cus_010_401_custom_hub_join_host") => {
            hub_cus_010_401::hub_cus_010_401_custom_hub_join_host()
        }
        ("mkt_str_010_001", "mkt_str_010_001_marketplace_overlay_frame") => {
            mkt_str_010_001::mkt_str_010_001_marketplace_overlay_frame()
        }
        ("mkt_str_110_101", "mkt_str_110_101_marketplace_search_field") => {
            mkt_str_110_101::mkt_str_110_101_marketplace_search_field()
        }
        ("mkt_thb_210_201", "mkt_thb_210_201_browse_join_community_hubs") => {
            mkt_thb_210_201::mkt_thb_210_201_browse_join_community_hubs()
        }
        ("mkt_tpk_210_201", "mkt_tpk_210_201_preview_inject_pack_templates") => {
            mkt_tpk_210_201::mkt_tpk_210_201_preview_inject_pack_templates()
        }
        ("mkt_tpk_210_202", "mkt_tpk_210_202_install_and_remove_type_pack") => {
            mkt_tpk_210_202::mkt_tpk_210_202_install_and_remove_type_pack()
        }
        ("mkt_tpk_210_203", "mkt_tpk_210_203_plugin_install_offers_packs") => {
            mkt_tpk_210_203::mkt_tpk_210_203_plugin_install_offers_packs()
        }
        ("mkt_tpl_210_201", "mkt_tpl_210_201_install_plugins") => {
            mkt_tpl_210_201::mkt_tpl_210_201_install_plugins()
        }
        ("mkt_tpl_110_101", "mkt_tpl_110_101_category_chips") => {
            mkt_tpl_110_101::mkt_tpl_110_101_category_chips()
        }
        ("mkt_tpl_210_101", "mkt_tpl_210_101_plugin_order") => {
            mkt_tpl_210_101::mkt_tpl_210_101_plugin_order()
        }
        ("mkt_tpl_310_101", "mkt_tpl_310_101_plugin_card") => {
            mkt_tpl_310_101::mkt_tpl_310_101_plugin_card()
        }
        ("mkt_tpl_910_101", "mkt_tpl_910_101_empty_and_incompatible") => {
            mkt_tpl_910_101::mkt_tpl_910_101_empty_and_incompatible()
        }
        ("pck_crm_110_201", "pck_crm_110_201_sovereign_crm_pack_injection") => {
            pck_crm_110_201::pck_crm_110_201_sovereign_crm_pack_injection()
        }
        ("pck_jrn_110_201", "pck_jrn_110_201_second_brain_journal_templates") => {
            pck_jrn_110_201::pck_jrn_110_201_second_brain_journal_templates()
        }
        ("plg_atp_610_201", "plg_atp_610_201_anytype_mcp_connector") => {
            plg_atp_610_201::plg_atp_610_201_anytype_mcp_connector()
        }
        ("plg_bnk_610_201", "plg_bnk_610_201_banking_sync_encrypted_ingestion") => {
            plg_bnk_610_201::plg_bnk_610_201_banking_sync_encrypted_ingestion()
        }
        ("plg_gcl_610_201", "plg_gcl_610_201_google_calendar_timeblock_sync") => {
            plg_gcl_610_201::plg_gcl_610_201_google_calendar_timeblock_sync()
        }
        ("plg_gml_610_201", "plg_gml_610_201_gmail_wasm_oauth_imap") => {
            plg_gml_610_201::plg_gml_610_201_gmail_wasm_oauth_imap()
        }
        ("plg_med_610_201", "plg_med_610_201_media_automation_ipc") => {
            plg_med_610_201::plg_med_610_201_media_automation_ipc()
        }
        ("plg_nfc_410_401", "plg_nfc_410_401_ntag424_tag_tap_verification") => {
            plg_nfc_410_401::plg_nfc_410_401_ntag424_tag_tap_verification()
        }
        ("tol_bil_110_201", "tol_bil_110_201_inject_invoice_schemas") => {
            tol_bil_110_201::tol_bil_110_201_inject_invoice_schemas()
        }
        ("tol_bil_210_201", "tol_bil_210_201_mount_invoice_preview") => {
            tol_bil_210_201::tol_bil_210_201_mount_invoice_preview()
        }
        ("tol_bil_310_101", "tol_bil_310_101_unpaid_invoices_bento") => {
            tol_bil_310_101::tol_bil_310_101_unpaid_invoices_bento()
        }
        ("tol_bil_350_201", "tol_bil_350_201_invoice_slash_embed") => {
            tol_bil_350_201::tol_bil_350_201_invoice_slash_embed()
        }
        ("tol_bil_510_501", "tol_bil_510_501_register_generate_invoice") => {
            tol_bil_510_501::tol_bil_510_501_register_generate_invoice()
        }
        ("tol_cal_310_201", "tol_cal_310_201_compound_interest_1099_estimator") => {
            tol_cal_310_201::tol_cal_310_201_compound_interest_1099_estimator()
        }
        ("tol_ldg_010_201", "tol_ldg_010_201_ledger_finance_manifest_space_activation") => {
            tol_ldg_010_201::tol_ldg_010_201_ledger_finance_manifest_space_activation()
        }
        ("tol_ldg_110_201", "tol_ldg_110_201_inject_transaction_budget_receipt_schemas") => {
            tol_ldg_110_201::tol_ldg_110_201_inject_transaction_budget_receipt_schemas()
        }
        ("tol_ldg_210_201", "tol_ldg_210_201_mount_double_entry_ledger") => {
            tol_ldg_210_201::tol_ldg_210_201_mount_double_entry_ledger()
        }
        ("tol_ldg_220_201", "tol_ldg_220_201_mount_receipt_inspector") => {
            tol_ldg_220_201::tol_ldg_220_201_mount_receipt_inspector()
        }
        ("tol_ldg_310_101", "tol_ldg_310_101_net_worth_budget_bento") => {
            tol_ldg_310_101::tol_ldg_310_101_net_worth_budget_bento()
        }
        ("tol_ldg_510_501", "tol_ldg_510_501_register_categorize_transactions") => {
            tol_ldg_510_501::tol_ldg_510_501_register_categorize_transactions()
        }
        ("tol_tim_110_201", "tol_tim_110_201_inject_time_block_schema") => {
            tol_tim_110_201::tol_tim_110_201_inject_time_block_schema()
        }
        ("tol_tim_210_201", "tol_tim_210_201_mount_auto_scheduler") => {
            tol_tim_210_201::tol_tim_210_201_mount_auto_scheduler()
        }
        ("tol_tim_310_101", "tol_tim_310_101_active_billable_timer") => {
            tol_tim_310_101::tol_tim_310_101_active_billable_timer()
        }
        ("tol_tim_350_201", "tol_tim_350_201_compact_timer_pill") => {
            tol_tim_350_201::tol_tim_350_201_compact_timer_pill()
        }
        ("tol_vot_110_201", "tol_vot_110_201_inject_voting_topic_schema") => {
            tol_vot_110_201::tol_vot_110_201_inject_voting_topic_schema()
        }
        ("tol_vot_210_201", "tol_vot_210_201_mount_topic_voting_board") => {
            tol_vot_210_201::tol_vot_210_201_mount_topic_voting_board()
        }
        ("tol_vot_310_101", "tol_vot_310_101_top_active_polls") => {
            tol_vot_310_101::tol_vot_310_101_top_active_polls()
        }
        other => panic!("unhandled test {other:?}"),
    }
}

const TESTS: &[(&str, &str)] = &[
    (
        "agt_arb_410_501_conflict",
        "agt_arb_410_501_conflict_pick_winner_card",
    ),
    (
        "agt_cmd_210_201_multi",
        "agt_cmd_210_201_multi_agent_command_center",
    ),
    (
        "agt_cmd_210_202_background",
        "agt_cmd_210_202_background_task_monitor",
    ),
    (
        "agt_cmd_210_203_procedural",
        "agt_cmd_210_203_procedural_memory_browser",
    ),
    (
        "agt_cmd_210_207",
        "agt_cmd_210_207_ai_surfaces_absent_until_turned_on",
    ),
    (
        "agt_cmd_310_201_local",
        "agt_cmd_310_201_local_gguf_model_manager",
    ),
    (
        "agt_drw_010_001_copilot",
        "agt_drw_010_001_copilot_drawer_chrome",
    ),
    (
        "agt_drw_210_501_context",
        "agt_drw_210_501_context_aware_chat",
    ),
    (
        "agt_obj_110_401_system",
        "agt_obj_110_401_system_prompt_editor",
    ),
    (
        "agt_obj_110_402_temperature",
        "agt_obj_110_402_temperature_and_routing",
    ),
    (
        "agt_obj_110_403_scoped",
        "agt_obj_110_403_scoped_space_memory_lock",
    ),
    (
        "agt_obj_110_404_mcp",
        "agt_obj_110_404_mcp_tool_grant_checkboxes",
    ),
    (
        "agt_obj_210_501_persistent",
        "agt_obj_210_501_persistent_conversation_thread",
    ),
    (
        "agt_obj_210_502_agent",
        "agt_obj_210_502_agent_to_agent_query_hooks",
    ),
    (
        "agt_obj_210_503",
        "agt_obj_210_503_create_and_bulk_edit_in_invited_space",
    ),
    ("hub_cus_010_401", "hub_cus_010_401_custom_hub_join_host"),
    (
        "mkt_str_010_001",
        "mkt_str_010_001_marketplace_overlay_frame",
    ),
    (
        "mkt_str_110_101",
        "mkt_str_110_101_marketplace_search_field",
    ),
    (
        "mkt_thb_210_201",
        "mkt_thb_210_201_browse_join_community_hubs",
    ),
    (
        "mkt_tpk_210_201",
        "mkt_tpk_210_201_preview_inject_pack_templates",
    ),
    (
        "mkt_tpk_210_202",
        "mkt_tpk_210_202_install_and_remove_type_pack",
    ),
    (
        "mkt_tpk_210_203",
        "mkt_tpk_210_203_plugin_install_offers_packs",
    ),
    ("mkt_tpl_210_201", "mkt_tpl_210_201_install_plugins"),
    ("mkt_tpl_110_101", "mkt_tpl_110_101_category_chips"),
    ("mkt_tpl_210_101", "mkt_tpl_210_101_plugin_order"),
    ("mkt_tpl_310_101", "mkt_tpl_310_101_plugin_card"),
    ("mkt_tpl_910_101", "mkt_tpl_910_101_empty_and_incompatible"),
    (
        "pck_crm_110_201",
        "pck_crm_110_201_sovereign_crm_pack_injection",
    ),
    (
        "pck_jrn_110_201",
        "pck_jrn_110_201_second_brain_journal_templates",
    ),
    ("plg_atp_610_201", "plg_atp_610_201_anytype_mcp_connector"),
    (
        "plg_bnk_610_201",
        "plg_bnk_610_201_banking_sync_encrypted_ingestion",
    ),
    (
        "plg_gcl_610_201",
        "plg_gcl_610_201_google_calendar_timeblock_sync",
    ),
    ("plg_gml_610_201", "plg_gml_610_201_gmail_wasm_oauth_imap"),
    ("plg_med_610_201", "plg_med_610_201_media_automation_ipc"),
    (
        "plg_nfc_410_401",
        "plg_nfc_410_401_ntag424_tag_tap_verification",
    ),
    ("tol_bil_110_201", "tol_bil_110_201_inject_invoice_schemas"),
    ("tol_bil_210_201", "tol_bil_210_201_mount_invoice_preview"),
    ("tol_bil_310_101", "tol_bil_310_101_unpaid_invoices_bento"),
    ("tol_bil_350_201", "tol_bil_350_201_invoice_slash_embed"),
    (
        "tol_bil_510_501",
        "tol_bil_510_501_register_generate_invoice",
    ),
    (
        "tol_cal_310_201",
        "tol_cal_310_201_compound_interest_1099_estimator",
    ),
    (
        "tol_ldg_010_201",
        "tol_ldg_010_201_ledger_finance_manifest_space_activation",
    ),
    (
        "tol_ldg_110_201",
        "tol_ldg_110_201_inject_transaction_budget_receipt_schemas",
    ),
    (
        "tol_ldg_210_201",
        "tol_ldg_210_201_mount_double_entry_ledger",
    ),
    ("tol_ldg_220_201", "tol_ldg_220_201_mount_receipt_inspector"),
    ("tol_ldg_310_101", "tol_ldg_310_101_net_worth_budget_bento"),
    (
        "tol_ldg_510_501",
        "tol_ldg_510_501_register_categorize_transactions",
    ),
    (
        "tol_tim_110_201",
        "tol_tim_110_201_inject_time_block_schema",
    ),
    ("tol_tim_210_201", "tol_tim_210_201_mount_auto_scheduler"),
    ("tol_tim_310_101", "tol_tim_310_101_active_billable_timer"),
    ("tol_tim_350_201", "tol_tim_350_201_compact_timer_pill"),
    (
        "tol_vot_110_201",
        "tol_vot_110_201_inject_voting_topic_schema",
    ),
    (
        "tol_vot_210_201",
        "tol_vot_210_201_mount_topic_voting_board",
    ),
    ("tol_vot_310_101", "tol_vot_310_101_top_active_polls"),
];
