//! Grouped central-shell integration harness (`agt_ext_tol`).
//! Each suite case runs in its own process so Slint's testing backend (one init
//! per process) works under the sprint-34 binary grouping.

#[path = "suite/_slint_backend_shim.rs"]
mod i_slint_backend_testing;

#[path = "suite/app_ldg_010_201.rs"]
mod app_ldg_010_201;
#[path = "suite/app_ldg_110_201.rs"]
mod app_ldg_110_201;
#[path = "suite/app_ldg_210_201.rs"]
mod app_ldg_210_201;
#[path = "suite/app_ldg_220_201.rs"]
mod app_ldg_220_201;
#[path = "suite/app_ldg_310_101.rs"]
mod app_ldg_310_101;
#[path = "suite/app_ldg_510_501.rs"]
mod app_ldg_510_501;
#[path = "suite/ext_mgr_010_001.rs"]
mod ext_mgr_010_001;
#[path = "suite/ext_mkt_010_001.rs"]
mod ext_mkt_010_001;
#[path = "suite/ext_mkt_110_101.rs"]
mod ext_mkt_110_101;
#[path = "suite/ext_mkt_113_101.rs"]
mod ext_mkt_113_101;
#[path = "suite/ext_mkt_211_201.rs"]
mod ext_mkt_211_201;
#[path = "suite/ext_mkt_212_201.rs"]
mod ext_mkt_212_201;
#[path = "suite/ext_mkt_212_202.rs"]
mod ext_mkt_212_202;
#[path = "suite/ext_mkt_212_203.rs"]
mod ext_mkt_212_203;
#[path = "suite/ext_mkt_213_101.rs"]
mod ext_mkt_213_101;
#[path = "suite/ext_mkt_213_201.rs"]
mod ext_mkt_213_201;
#[path = "suite/ext_mkt_214_101.rs"]
mod ext_mkt_214_101;
#[path = "suite/ext_mkt_214_201.rs"]
mod ext_mkt_214_201;
#[path = "suite/ext_mkt_313_101.rs"]
mod ext_mkt_313_101;
#[path = "suite/ext_mkt_314_101.rs"]
mod ext_mkt_314_101;
#[path = "suite/ext_mkt_913_101.rs"]
mod ext_mkt_913_101;
#[path = "suite/ext_mkt_914_101.rs"]
mod ext_mkt_914_101;
#[path = "suite/hub_cus_010_401.rs"]
mod hub_cus_010_401;
#[path = "suite/pck_crm_110_201.rs"]
mod pck_crm_110_201;
#[path = "suite/pck_jrn_110_201.rs"]
mod pck_jrn_110_201;
#[path = "suite/plg_atp_610_201.rs"]
mod plg_atp_610_201;
#[path = "suite/plg_gcl_610_201.rs"]
mod plg_gcl_610_201;
#[path = "suite/plg_gml_610_201.rs"]
mod plg_gml_610_201;
#[path = "suite/plg_inv_110_201.rs"]
mod plg_inv_110_201;
#[path = "suite/plg_inv_210_201.rs"]
mod plg_inv_210_201;
#[path = "suite/plg_inv_310_101.rs"]
mod plg_inv_310_101;
#[path = "suite/plg_inv_350_201.rs"]
mod plg_inv_350_201;
#[path = "suite/plg_inv_510_501.rs"]
mod plg_inv_510_501;
#[path = "suite/plg_med_610_201.rs"]
mod plg_med_610_201;
#[path = "suite/plg_nfc_410_401.rs"]
mod plg_nfc_410_401;
#[path = "suite/plg_tpo_110_201.rs"]
mod plg_tpo_110_201;
#[path = "suite/plg_tpo_210_201.rs"]
mod plg_tpo_210_201;
#[path = "suite/plg_tpo_310_101.rs"]
mod plg_tpo_310_101;
#[path = "suite/plg_tpo_350_201.rs"]
mod plg_tpo_350_201;
#[path = "suite/tol_clc_310_201.rs"]
mod tol_clc_310_201;
#[path = "suite/tol_pol_110_201.rs"]
mod tol_pol_110_201;
#[path = "suite/tol_pol_210_201.rs"]
mod tol_pol_210_201;
#[path = "suite/tol_pol_310_101.rs"]
mod tol_pol_310_101;

#[cfg(feature = "plugin-ai")]
#[path = "suite/agt_cmd_210_201.rs"]
mod agt_cmd_210_201;
#[path = "suite/agt_cmd_210_201_off.rs"]
mod agt_cmd_210_201_off;
#[cfg(feature = "plugin-ai")]
#[path = "suite/agt_cmd_210_207.rs"]
mod agt_cmd_210_207;
#[cfg(feature = "plugin-ai")]
#[path = "suite/agt_prf_210_503.rs"]
mod agt_prf_210_503;
#[cfg(feature = "plugin-ai")]
#[path = "suite/shl_dok_120_201.rs"]
mod shl_dok_120_201;
#[cfg(feature = "plugin-ai")]
#[path = "suite/shl_ral_210_001.rs"]
mod shl_ral_210_001;
#[cfg(feature = "plugin-ai")]
#[path = "suite/shl_ral_210_203.rs"]
mod shl_ral_210_203;
#[cfg(feature = "plugin-ai")]
#[path = "suite/shl_ral_210_204.rs"]
mod shl_ral_210_204;
#[cfg(feature = "plugin-ai")]
#[path = "suite/shl_top_150_201.rs"]
mod shl_top_150_201;

use std::process::{Command, ExitCode};

fn for_each_test(mut f: impl FnMut(&str, &str)) {
    for &(module, test) in TESTS {
        f(module, test);
    }
    #[cfg(feature = "plugin-ai")]
    for &(module, test) in PLUGIN_AI_TESTS {
        f(module, test);
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--list") {
        for_each_test(|module, test| {
            println!("{module}::{test}: test");
        });
        println!();
        return ExitCode::SUCCESS;
    }

    if let Ok(child) = std::env::var("CENTRAL_SHELL_TEST_CHILD") {
        let mut found = false;
        for_each_test(|module, test| {
            if found {
                return;
            }
            let key = format!("{module}::{test}");
            if key == child {
                dispatch(module, test);
                found = true;
            }
        });
        if found {
            return ExitCode::SUCCESS;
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
    for_each_test(|module, test| {
        let key = format!("{module}::{test}");
        if let Some(ref f) = filter {
            if exact {
                if &key != f && test != f.as_str() {
                    return;
                }
            } else if !key.contains(f) && !test.contains(f) {
                return;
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
    });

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
        ("hub_cus_010_401", "hub_cus_010_401_custom_hub_join_host") => {
            hub_cus_010_401::hub_cus_010_401_custom_hub_join_host()
        }
        ("ext_mgr_010_001", "ext_mgr_010_001_hub_lists_and_removes_what_is_installed") => {
            ext_mgr_010_001::ext_mgr_010_001_hub_lists_and_removes_what_is_installed()
        }
        ("ext_mkt_010_001", "ext_mkt_010_001_marketplace_overlay_frame") => {
            ext_mkt_010_001::ext_mkt_010_001_marketplace_overlay_frame()
        }
        ("ext_mkt_110_101", "ext_mkt_110_101_marketplace_search_field") => {
            ext_mkt_110_101::ext_mkt_110_101_marketplace_search_field()
        }
        ("ext_mkt_211_201", "ext_mkt_211_201_browse_join_community_hubs") => {
            ext_mkt_211_201::ext_mkt_211_201_browse_join_community_hubs()
        }
        ("ext_mkt_212_201", "ext_mkt_212_201_preview_inject_pack_templates") => {
            ext_mkt_212_201::ext_mkt_212_201_preview_inject_pack_templates()
        }
        ("ext_mkt_212_202", "ext_mkt_212_202_install_and_remove_type_pack") => {
            ext_mkt_212_202::ext_mkt_212_202_install_and_remove_type_pack()
        }
        ("ext_mkt_212_203", "ext_mkt_212_203_plugin_install_offers_packs") => {
            ext_mkt_212_203::ext_mkt_212_203_plugin_install_offers_packs()
        }
        ("ext_mkt_213_201", "ext_mkt_213_201_install_plugins") => {
            ext_mkt_213_201::ext_mkt_213_201_install_plugins()
        }
        ("ext_mkt_113_101", "ext_mkt_113_101_category_chips") => {
            ext_mkt_113_101::ext_mkt_113_101_category_chips()
        }
        ("ext_mkt_213_101", "ext_mkt_213_101_plugin_order") => {
            ext_mkt_213_101::ext_mkt_213_101_plugin_order()
        }
        ("ext_mkt_313_101", "ext_mkt_313_101_plugin_card") => {
            ext_mkt_313_101::ext_mkt_313_101_plugin_card()
        }
        ("ext_mkt_913_101", "ext_mkt_913_101_empty_and_incompatible") => {
            ext_mkt_913_101::ext_mkt_913_101_empty_and_incompatible()
        }
        ("ext_mkt_214_101", "ext_mkt_214_101_tool_order") => {
            ext_mkt_214_101::ext_mkt_214_101_tool_order()
        }
        ("ext_mkt_214_201", "ext_mkt_214_201_install_tools") => {
            ext_mkt_214_201::ext_mkt_214_201_install_tools()
        }
        ("ext_mkt_314_101", "ext_mkt_314_101_tool_card") => {
            ext_mkt_314_101::ext_mkt_314_101_tool_card()
        }
        ("ext_mkt_914_101", "ext_mkt_914_101_empty_and_incompatible") => {
            ext_mkt_914_101::ext_mkt_914_101_empty_and_incompatible()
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
        ("plg_inv_110_201", "plg_inv_110_201_inject_invoice_schemas") => {
            plg_inv_110_201::plg_inv_110_201_inject_invoice_schemas()
        }
        ("plg_inv_210_201", "plg_inv_210_201_mount_invoice_preview") => {
            plg_inv_210_201::plg_inv_210_201_mount_invoice_preview()
        }
        ("plg_inv_310_101", "plg_inv_310_101_unpaid_invoices_bento") => {
            plg_inv_310_101::plg_inv_310_101_unpaid_invoices_bento()
        }
        ("plg_inv_350_201", "plg_inv_350_201_invoice_slash_embed") => {
            plg_inv_350_201::plg_inv_350_201_invoice_slash_embed()
        }
        ("plg_inv_510_501", "plg_inv_510_501_register_generate_invoice") => {
            plg_inv_510_501::plg_inv_510_501_register_generate_invoice()
        }
        ("tol_clc_310_201", "tol_clc_310_201_compound_interest_1099_estimator") => {
            tol_clc_310_201::tol_clc_310_201_compound_interest_1099_estimator()
        }
        ("app_ldg_010_201", "app_ldg_010_201_ledger_finance_manifest_space_activation") => {
            app_ldg_010_201::app_ldg_010_201_ledger_finance_manifest_space_activation()
        }
        ("app_ldg_110_201", "app_ldg_110_201_inject_transaction_budget_receipt_schemas") => {
            app_ldg_110_201::app_ldg_110_201_inject_transaction_budget_receipt_schemas()
        }
        ("app_ldg_210_201", "app_ldg_210_201_mount_double_entry_ledger") => {
            app_ldg_210_201::app_ldg_210_201_mount_double_entry_ledger()
        }
        ("app_ldg_220_201", "app_ldg_220_201_mount_receipt_inspector") => {
            app_ldg_220_201::app_ldg_220_201_mount_receipt_inspector()
        }
        ("app_ldg_310_101", "app_ldg_310_101_net_worth_budget_bento") => {
            app_ldg_310_101::app_ldg_310_101_net_worth_budget_bento()
        }
        ("app_ldg_510_501", "app_ldg_510_501_register_categorize_transactions") => {
            app_ldg_510_501::app_ldg_510_501_register_categorize_transactions()
        }
        ("plg_tpo_110_201", "plg_tpo_110_201_inject_time_block_schema") => {
            plg_tpo_110_201::plg_tpo_110_201_inject_time_block_schema()
        }
        ("plg_tpo_210_201", "plg_tpo_210_201_mount_auto_scheduler") => {
            plg_tpo_210_201::plg_tpo_210_201_mount_auto_scheduler()
        }
        ("plg_tpo_310_101", "plg_tpo_310_101_active_billable_timer") => {
            plg_tpo_310_101::plg_tpo_310_101_active_billable_timer()
        }
        ("plg_tpo_350_201", "plg_tpo_350_201_compact_timer_pill") => {
            plg_tpo_350_201::plg_tpo_350_201_compact_timer_pill()
        }
        ("tol_pol_110_201", "tol_pol_110_201_inject_voting_topic_schema") => {
            tol_pol_110_201::tol_pol_110_201_inject_voting_topic_schema()
        }
        ("tol_pol_210_201", "tol_pol_210_201_mount_topic_voting_board") => {
            tol_pol_210_201::tol_pol_210_201_mount_topic_voting_board()
        }
        ("tol_pol_310_101", "tol_pol_310_101_top_active_polls") => {
            tol_pol_310_101::tol_pol_310_101_top_active_polls()
        }
        #[cfg(feature = "plugin-ai")]
        ("shl_top_150_201", "shl_top_150_201_central_talk_drawer_toggle") => {
            shl_top_150_201::shl_top_150_201_central_talk_drawer_toggle()
        }
        #[cfg(feature = "plugin-ai")]
        ("shl_dok_120_201", "shl_dok_120_201_agent_cc_pin") => {
            shl_dok_120_201::shl_dok_120_201_agent_cc_pin()
        }
        #[cfg(feature = "plugin-ai")]
        ("shl_ral_210_001", "shl_ral_210_001_agents_section_lists_system_agents") => {
            shl_ral_210_001::shl_ral_210_001_agents_section_lists_system_agents()
        }
        #[cfg(feature = "plugin-ai")]
        ("shl_ral_210_203", "shl_ral_210_203_click_agent_opens_agent_chat") => {
            shl_ral_210_203::shl_ral_210_203_click_agent_opens_agent_chat()
        }
        #[cfg(feature = "plugin-ai")]
        ("shl_ral_210_204", "shl_ral_210_204_new_agent_creates_system_agent") => {
            shl_ral_210_204::shl_ral_210_204_new_agent_creates_system_agent()
        }
        #[cfg(feature = "plugin-ai")]
        ("agt_cmd_210_207", "agt_cmd_210_207_ai_surfaces_absent_until_turned_on") => {
            agt_cmd_210_207::agt_cmd_210_207_ai_surfaces_absent_until_turned_on()
        }
        #[cfg(feature = "plugin-ai")]
        ("agt_prf_210_503", "agt_prf_210_503_create_and_bulk_edit_in_invited_space") => {
            agt_prf_210_503::agt_prf_210_503_create_and_bulk_edit_in_invited_space()
        }
        #[cfg(feature = "plugin-ai")]
        ("agt_cmd_210_201", "agt_cmd_210_201_pages_show_real_agents_and_go_back") => {
            agt_cmd_210_201::agt_cmd_210_201_pages_show_real_agents_and_go_back()
        }
        #[cfg(feature = "plugin-ai")]
        ("agt_cmd_210_201", "agt_cmd_210_208_allow_and_stop_all_reach_the_agent") => {
            agt_cmd_210_201::agt_cmd_210_208_allow_and_stop_all_reach_the_agent()
        }
        #[cfg(feature = "plugin-ai")]
        ("agt_cmd_210_201", "agt_cmd_010_001_chat_takes_the_right_rail_beside_an_object") => {
            agt_cmd_210_201::agt_cmd_010_001_chat_takes_the_right_rail_beside_an_object()
        }
        ("agt_cmd_210_201_off", "agt_cmd_210_201_off_leaves_the_shell_as_it_was") => {
            agt_cmd_210_201_off::agt_cmd_210_201_off_leaves_the_shell_as_it_was()
        }
        #[cfg(feature = "plugin-ai")]
        ("agt_cmd_210_201", "agt_cmd_210_205_run_page_undoes_what_the_agent_changed") => {
            agt_cmd_210_201::agt_cmd_210_205_run_page_undoes_what_the_agent_changed()
        }
        other => panic!("unhandled test {other:?}"),
    }
}

#[cfg(feature = "plugin-ai")]
const PLUGIN_AI_TESTS: &[(&str, &str)] = &[
    (
        "agt_cmd_210_201",
        "agt_cmd_210_205_run_page_undoes_what_the_agent_changed",
    ),
    (
        "agt_cmd_210_201",
        "agt_cmd_210_201_pages_show_real_agents_and_go_back",
    ),
    (
        "agt_cmd_210_201",
        "agt_cmd_210_208_allow_and_stop_all_reach_the_agent",
    ),
    (
        "agt_cmd_210_201",
        "agt_cmd_010_001_chat_takes_the_right_rail_beside_an_object",
    ),
    (
        "shl_top_150_201",
        "shl_top_150_201_central_talk_drawer_toggle",
    ),
    ("shl_dok_120_201", "shl_dok_120_201_agent_cc_pin"),
    (
        "shl_ral_210_001",
        "shl_ral_210_001_agents_section_lists_system_agents",
    ),
    (
        "shl_ral_210_203",
        "shl_ral_210_203_click_agent_opens_agent_chat",
    ),
    (
        "shl_ral_210_204",
        "shl_ral_210_204_new_agent_creates_system_agent",
    ),
    (
        "agt_cmd_210_207",
        "agt_cmd_210_207_ai_surfaces_absent_until_turned_on",
    ),
    (
        "agt_prf_210_503",
        "agt_prf_210_503_create_and_bulk_edit_in_invited_space",
    ),
];

const TESTS: &[(&str, &str)] = &[
    (
        "agt_cmd_210_201_off",
        "agt_cmd_210_201_off_leaves_the_shell_as_it_was",
    ),
    ("hub_cus_010_401", "hub_cus_010_401_custom_hub_join_host"),
    (
        "ext_mgr_010_001",
        "ext_mgr_010_001_hub_lists_and_removes_what_is_installed",
    ),
    (
        "ext_mkt_010_001",
        "ext_mkt_010_001_marketplace_overlay_frame",
    ),
    (
        "ext_mkt_110_101",
        "ext_mkt_110_101_marketplace_search_field",
    ),
    (
        "ext_mkt_211_201",
        "ext_mkt_211_201_browse_join_community_hubs",
    ),
    (
        "ext_mkt_212_201",
        "ext_mkt_212_201_preview_inject_pack_templates",
    ),
    (
        "ext_mkt_212_202",
        "ext_mkt_212_202_install_and_remove_type_pack",
    ),
    (
        "ext_mkt_212_203",
        "ext_mkt_212_203_plugin_install_offers_packs",
    ),
    ("ext_mkt_213_201", "ext_mkt_213_201_install_plugins"),
    ("ext_mkt_113_101", "ext_mkt_113_101_category_chips"),
    ("ext_mkt_213_101", "ext_mkt_213_101_plugin_order"),
    ("ext_mkt_313_101", "ext_mkt_313_101_plugin_card"),
    ("ext_mkt_913_101", "ext_mkt_913_101_empty_and_incompatible"),
    ("ext_mkt_214_101", "ext_mkt_214_101_tool_order"),
    ("ext_mkt_214_201", "ext_mkt_214_201_install_tools"),
    ("ext_mkt_314_101", "ext_mkt_314_101_tool_card"),
    ("ext_mkt_914_101", "ext_mkt_914_101_empty_and_incompatible"),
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
        "plg_gcl_610_201",
        "plg_gcl_610_201_google_calendar_timeblock_sync",
    ),
    ("plg_gml_610_201", "plg_gml_610_201_gmail_wasm_oauth_imap"),
    ("plg_med_610_201", "plg_med_610_201_media_automation_ipc"),
    (
        "plg_nfc_410_401",
        "plg_nfc_410_401_ntag424_tag_tap_verification",
    ),
    ("plg_inv_110_201", "plg_inv_110_201_inject_invoice_schemas"),
    ("plg_inv_210_201", "plg_inv_210_201_mount_invoice_preview"),
    ("plg_inv_310_101", "plg_inv_310_101_unpaid_invoices_bento"),
    ("plg_inv_350_201", "plg_inv_350_201_invoice_slash_embed"),
    (
        "plg_inv_510_501",
        "plg_inv_510_501_register_generate_invoice",
    ),
    (
        "tol_clc_310_201",
        "tol_clc_310_201_compound_interest_1099_estimator",
    ),
    (
        "app_ldg_010_201",
        "app_ldg_010_201_ledger_finance_manifest_space_activation",
    ),
    (
        "app_ldg_110_201",
        "app_ldg_110_201_inject_transaction_budget_receipt_schemas",
    ),
    (
        "app_ldg_210_201",
        "app_ldg_210_201_mount_double_entry_ledger",
    ),
    ("app_ldg_220_201", "app_ldg_220_201_mount_receipt_inspector"),
    ("app_ldg_310_101", "app_ldg_310_101_net_worth_budget_bento"),
    (
        "app_ldg_510_501",
        "app_ldg_510_501_register_categorize_transactions",
    ),
    (
        "plg_tpo_110_201",
        "plg_tpo_110_201_inject_time_block_schema",
    ),
    ("plg_tpo_210_201", "plg_tpo_210_201_mount_auto_scheduler"),
    ("plg_tpo_310_101", "plg_tpo_310_101_active_billable_timer"),
    ("plg_tpo_350_201", "plg_tpo_350_201_compact_timer_pill"),
    (
        "tol_pol_110_201",
        "tol_pol_110_201_inject_voting_topic_schema",
    ),
    (
        "tol_pol_210_201",
        "tol_pol_210_201_mount_topic_voting_board",
    ),
    ("tol_pol_310_101", "tol_pol_310_101_top_active_polls"),
];
