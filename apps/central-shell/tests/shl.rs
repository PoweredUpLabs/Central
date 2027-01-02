//! Grouped central-shell integration harness (`shl`).
//! Each suite case runs in its own process so Slint's testing backend (one init
//! per process) works under the sprint-34 binary grouping.

#[path = "suite/_slint_backend_shim.rs"]
mod i_slint_backend_testing;

#[path = "suite/cvs_gph_410_101.rs"]
mod cvs_gph_410_101;
#[path = "suite/cvs_qry_210_101.rs"]
mod cvs_qry_210_101;
#[path = "suite/regression_first_launch_wires_shell.rs"]
mod regression_first_launch_wires_shell;
#[path = "suite/shl_bnt_410_101.rs"]
mod shl_bnt_410_101;
#[path = "suite/shl_dok_010_001.rs"]
mod shl_dok_010_001;
#[path = "suite/shl_dok_110_201.rs"]
mod shl_dok_110_201;
#[path = "suite/shl_dok_210_101.rs"]
mod shl_dok_210_101;
#[path = "suite/shl_dok_210_201.rs"]
mod shl_dok_210_201;
#[path = "suite/shl_dok_220_101.rs"]
mod shl_dok_220_101;
#[path = "suite/shl_dok_230_201.rs"]
mod shl_dok_230_201;
#[path = "suite/shl_dok_410_201.rs"]
mod shl_dok_410_201;
#[path = "suite/shl_dok_410_202.rs"]
mod shl_dok_410_202;
#[path = "suite/shl_ent_010_001.rs"]
mod shl_ent_010_001;
#[path = "suite/shl_ent_010_002.rs"]
mod shl_ent_010_002;
#[path = "suite/shl_ent_010_003.rs"]
mod shl_ent_010_003;
#[path = "suite/shl_ent_011_203.rs"]
mod shl_ent_011_203;
#[path = "suite/shl_ent_020_001.rs"]
mod shl_ent_020_001;
#[path = "suite/shl_ent_030_001.rs"]
mod shl_ent_030_001;
#[path = "suite/shl_ent_030_002.rs"]
mod shl_ent_030_002;
#[path = "suite/shl_ent_040_201_vault_key_field.rs"]
mod shl_ent_040_201_vault_key_field;
#[path = "suite/shl_ent_070_003.rs"]
mod shl_ent_070_003;
#[path = "suite/shl_ent_070_005.rs"]
mod shl_ent_070_005;
#[path = "suite/shl_ent_095.rs"]
mod shl_ent_095;
#[path = "suite/shl_ent_096.rs"]
mod shl_ent_096;
#[path = "suite/shl_ent_097.rs"]
mod shl_ent_097;
#[path = "suite/shl_ent_410_201.rs"]
mod shl_ent_410_201;
#[path = "suite/shl_ent_lnx.rs"]
mod shl_ent_lnx;
#[path = "suite/shl_ntf_010_001.rs"]
mod shl_ntf_010_001;
#[path = "suite/shl_ral_001_301.rs"]
mod shl_ral_001_301;
#[path = "suite/shl_ral_020_001.rs"]
mod shl_ral_020_001;
#[path = "suite/shl_ral_020_001_b.rs"]
mod shl_ral_020_001_b;
#[path = "suite/shl_ral_020_201.rs"]
mod shl_ral_020_201;
#[path = "suite/shl_ral_040_001.rs"]
mod shl_ral_040_001;
#[path = "suite/shl_ral_210_002.rs"]
mod shl_ral_210_002;
#[path = "suite/shl_ral_210_003.rs"]
mod shl_ral_210_003;
#[path = "suite/shl_ral_210_004.rs"]
mod shl_ral_210_004;
#[path = "suite/shl_ral_210_005.rs"]
mod shl_ral_210_005;
#[path = "suite/shl_ral_210_009.rs"]
mod shl_ral_210_009;
#[path = "suite/shl_ral_210_011.rs"]
mod shl_ral_210_011;
#[path = "suite/shl_ral_210_102.rs"]
mod shl_ral_210_102;
#[path = "suite/shl_ral_210_205.rs"]
mod shl_ral_210_205;
#[path = "suite/shl_ral_210_206.rs"]
mod shl_ral_210_206;
#[path = "suite/shl_ral_210_207.rs"]
mod shl_ral_210_207;
#[path = "suite/shl_ral_210_208.rs"]
mod shl_ral_210_208;
#[path = "suite/shl_ral_210_209.rs"]
mod shl_ral_210_209;
#[path = "suite/shl_ral_210_210.rs"]
mod shl_ral_210_210;
#[path = "suite/shl_ral_240_001.rs"]
mod shl_ral_240_001;
#[path = "suite/shl_ral_240_001_bin_page.rs"]
mod shl_ral_240_001_bin_page;
#[path = "suite/shl_ral_240_202.rs"]
mod shl_ral_240_202;
#[path = "suite/shl_ral_240_203.rs"]
mod shl_ral_240_203;
#[path = "suite/shl_ral_240_204.rs"]
mod shl_ral_240_204;
#[path = "suite/shl_ral_250.rs"]
mod shl_ral_250;
#[path = "suite/shl_ral_260_001.rs"]
mod shl_ral_260_001;
#[path = "suite/shl_ral_270_001.rs"]
mod shl_ral_270_001;
#[path = "suite/shl_ral_270_002.rs"]
mod shl_ral_270_002;
#[path = "suite/shl_ral_270_401.rs"]
mod shl_ral_270_401;
#[path = "suite/shl_ral_320.rs"]
mod shl_ral_320;
#[path = "suite/shl_ral_320_205.rs"]
mod shl_ral_320_205;
#[path = "suite/shl_ral_330.rs"]
mod shl_ral_330;
#[path = "suite/shl_ral_340.rs"]
mod shl_ral_340;
#[path = "suite/shl_ral_350_101.rs"]
mod shl_ral_350_101;
#[path = "suite/shl_ral_350_102.rs"]
mod shl_ral_350_102;
#[path = "suite/shl_ral_350_201.rs"]
mod shl_ral_350_201;
#[path = "suite/shl_ral_350_202.rs"]
mod shl_ral_350_202;
#[path = "suite/shl_ral_350_203.rs"]
mod shl_ral_350_203;
#[path = "suite/shl_ral_350_204.rs"]
mod shl_ral_350_204;
#[path = "suite/shl_ral_350_205.rs"]
mod shl_ral_350_205;
#[path = "suite/shl_ral_350_207.rs"]
mod shl_ral_350_207;
#[path = "suite/shl_ral_360_001.rs"]
mod shl_ral_360_001;
#[path = "suite/shl_ral_410_101.rs"]
mod shl_ral_410_101;
#[path = "suite/shl_ral_410_102.rs"]
mod shl_ral_410_102;
#[path = "suite/shl_ral_410_103.rs"]
mod shl_ral_410_103;
#[path = "suite/shl_ral_420_101.rs"]
mod shl_ral_420_101;
#[path = "suite/shl_ral_420_201.rs"]
mod shl_ral_420_201;
#[path = "suite/shl_ral_420_202.rs"]
mod shl_ral_420_202;
#[path = "suite/shl_ral_430_002.rs"]
mod shl_ral_430_002;
#[path = "suite/shl_ral_440_401.rs"]
mod shl_ral_440_401;
#[path = "suite/shl_ral_dashboard_openers.rs"]
mod shl_ral_dashboard_openers;
#[path = "suite/shl_ral_sprint51.rs"]
mod shl_ral_sprint51;
#[path = "suite/shl_set_010_vault_screens.rs"]
mod shl_set_010_vault_screens;
#[path = "suite/shl_set_070_012.rs"]
mod shl_set_070_012;
#[path = "suite/shl_set_070_settings_window.rs"]
mod shl_set_070_settings_window;
#[path = "suite/shl_set_210_201.rs"]
mod shl_set_210_201;
#[path = "suite/shl_set_210_202.rs"]
mod shl_set_210_202;
#[path = "suite/shl_set_210_301.rs"]
mod shl_set_210_301;
#[path = "suite/shl_set_220_101.rs"]
mod shl_set_220_101;
#[path = "suite/shl_set_220_201.rs"]
mod shl_set_220_201;
#[path = "suite/shl_set_230_201.rs"]
mod shl_set_230_201;
#[path = "suite/shl_spc_260_301.rs"]
mod shl_spc_260_301;
#[path = "suite/shl_text_input_appends.rs"]
mod shl_text_input_appends;
#[path = "suite/shl_top_010_001.rs"]
mod shl_top_010_001;
#[path = "suite/shl_top_020_001_status_bar.rs"]
mod shl_top_020_001_status_bar;
#[path = "suite/shl_top_110_101.rs"]
mod shl_top_110_101;
#[path = "suite/shl_top_110_102.rs"]
mod shl_top_110_102;
#[path = "suite/shl_top_120_101.rs"]
mod shl_top_120_101;
#[path = "suite/shl_top_120_102.rs"]
mod shl_top_120_102;
#[path = "suite/shl_top_120_103.rs"]
mod shl_top_120_103;
#[path = "suite/shl_top_120_201.rs"]
mod shl_top_120_201;
#[path = "suite/shl_top_120_301.rs"]
mod shl_top_120_301;
#[path = "suite/shl_top_120_302.rs"]
mod shl_top_120_302;
#[path = "suite/shl_top_120_401.rs"]
mod shl_top_120_401;
#[path = "suite/shl_top_130_201.rs"]
mod shl_top_130_201;
#[path = "suite/shl_top_130_202.rs"]
mod shl_top_130_202;
#[path = "suite/shl_top_140_101.rs"]
mod shl_top_140_101;
#[path = "suite/shl_top_140_102.rs"]
mod shl_top_140_102;
#[path = "suite/shl_top_140_202.rs"]
mod shl_top_140_202;
#[path = "suite/shl_top_140_301.rs"]
mod shl_top_140_301;
#[path = "suite/shl_top_140_401.rs"]
mod shl_top_140_401;
#[path = "suite/shl_top_160_101.rs"]
mod shl_top_160_101;
#[path = "suite/shl_top_170_101.rs"]
mod shl_top_170_101;
#[path = "suite/shl_top_anytype_layout.rs"]
mod shl_top_anytype_layout;
#[path = "suite/shl_ttl_115_101.rs"]
mod shl_ttl_115_101;
#[path = "suite/shl_ttl_410_101.rs"]
mod shl_ttl_410_101;
#[path = "suite/shl_ttl_410_102.rs"]
mod shl_ttl_410_102;
#[path = "suite/shl_ttl_410_103.rs"]
mod shl_ttl_410_103;
#[path = "suite/sprint50_onboarding_settings.rs"]
mod sprint50_onboarding_settings;
#[path = "suite/vault_entry_create_space.rs"]
mod vault_entry_create_space;
#[path = "suite/vault_entry_groups.rs"]
mod vault_entry_groups;
#[path = "suite/vault_entry_just_me.rs"]
mod vault_entry_just_me;
#[path = "suite/vault_entry_parts.rs"]
mod vault_entry_parts;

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
        ("vault_entry_create_space", "cntrl_f_286_continue_waits_for_a_choice") => {
            vault_entry_create_space::cntrl_f_286_continue_waits_for_a_choice()
        }
        ("vault_entry_create_space", "cntrl_f_286_keyboard_alone") => {
            vault_entry_create_space::cntrl_f_286_keyboard_alone()
        }
        ("vault_entry_create_space", "cntrl_f_286_fits_the_smallest_window") => {
            vault_entry_create_space::cntrl_f_286_fits_the_smallest_window()
        }
        ("vault_entry_create_space", "cntrl_f_286_screen_carries_its_code") => {
            vault_entry_create_space::cntrl_f_286_screen_carries_its_code()
        }
        ("vault_entry_just_me", "cntrl_f_287_template_can_be_picked_or_skipped") => {
            vault_entry_just_me::cntrl_f_287_template_can_be_picked_or_skipped()
        }
        ("vault_entry_just_me", "cntrl_f_287_basic_setup_by_keyboard") => {
            vault_entry_just_me::cntrl_f_287_basic_setup_by_keyboard()
        }
        ("vault_entry_just_me", "cntrl_f_287_setup_done_continues_with_enter") => {
            vault_entry_just_me::cntrl_f_287_setup_done_continues_with_enter()
        }
        ("vault_entry_just_me", "cntrl_f_292_vault_key_warning_and_no_keychain_copy") => {
            vault_entry_just_me::cntrl_f_292_vault_key_warning_and_no_keychain_copy()
        }
        ("vault_entry_just_me", "cntrl_f_287_just_me_screens_match_figma_places") => {
            vault_entry_just_me::cntrl_f_287_just_me_screens_match_figma_places()
        }
        ("vault_entry_groups", "cntrl_f_305_lists_pick_and_continue") => {
            vault_entry_groups::cntrl_f_305_lists_pick_and_continue()
        }
        ("vault_entry_groups", "cntrl_f_305_switches_start_as_in_figma") => {
            vault_entry_groups::cntrl_f_305_switches_start_as_in_figma()
        }
        ("vault_entry_groups", "cntrl_f_305_group_needs_a_name") => {
            vault_entry_groups::cntrl_f_305_group_needs_a_name()
        }
        ("vault_entry_groups", "cntrl_f_305_invites_are_added_and_removed") => {
            vault_entry_groups::cntrl_f_305_invites_are_added_and_removed()
        }
        ("vault_entry_groups", "cntrl_f_305_tab_scrolls_to_the_buttons") => {
            vault_entry_groups::cntrl_f_305_tab_scrolls_to_the_buttons()
        }
        ("vault_entry_parts", "cntrl_f_268_placeholder_hides_on_the_first_character") => {
            vault_entry_parts::cntrl_f_268_placeholder_hides_on_the_first_character()
        }
        ("vault_entry_parts", "cntrl_f_268_error_line_moves_nothing") => {
            vault_entry_parts::cntrl_f_268_error_line_moves_nothing()
        }
        ("vault_entry_parts", "cntrl_f_269_one_choice_by_mouse") => {
            vault_entry_parts::cntrl_f_269_one_choice_by_mouse()
        }
        ("vault_entry_parts", "cntrl_f_269_choices_by_keyboard") => {
            vault_entry_parts::cntrl_f_269_choices_by_keyboard()
        }
        ("vault_entry_parts", "cntrl_f_269_switch_by_mouse_and_keyboard") => {
            vault_entry_parts::cntrl_f_269_switch_by_mouse_and_keyboard()
        }
        ("shl_dok_010_001", "shl_dok_010_001_rail_surface_right_border_and_collapse") => {
            shl_dok_010_001::shl_dok_010_001_rail_surface_right_border_and_collapse()
        }
        ("shl_dok_010_001", "shl_dok_010_001_dock_tiles") => {
            shl_dok_010_001::shl_dok_010_001_dock_tiles()
        }
        ("shl_dok_110_201", "shl_dok_110_201_command_center_pin") => {
            shl_dok_110_201::shl_dok_110_201_command_center_pin()
        }
        ("shl_dok_210_101", "shl_dok_210_101_spaces_list_bound_to_vec_model") => {
            shl_dok_210_101::shl_dok_210_101_spaces_list_bound_to_vec_model()
        }
        ("shl_dok_210_201", "shl_dok_210_201_select_space_switches_vault_partition") => {
            shl_dok_210_201::shl_dok_210_201_select_space_switches_vault_partition()
        }
        ("shl_dok_220_101", "shl_dok_220_101_joined_community_hubs_list") => {
            shl_dok_220_101::shl_dok_220_101_joined_community_hubs_list()
        }
        (
            "shl_dok_230_201",
            "shl_dok_230_201_account_favorites_tree_synced_apart_from_space_pins",
        ) => shl_dok_230_201::shl_dok_230_201_account_favorites_tree_synced_apart_from_space_pins(),
        ("shl_dok_410_201", "shl_dok_410_201_new_space_modal_initializes_ucan_root") => {
            shl_dok_410_201::shl_dok_410_201_new_space_modal_initializes_ucan_root()
        }
        ("shl_dok_410_202", "shl_dok_410_202_delete_a_space_after_typing_its_name") => {
            shl_dok_410_202::shl_dok_410_202_delete_a_space_after_typing_its_name()
        }
        ("shl_ent_010_001", "shl_ent_010_001_four_zone_window_frame") => {
            shl_ent_010_001::shl_ent_010_001_four_zone_window_frame()
        }
        ("shl_ent_010_002", "shl_ent_010_002_surface_tokens") => {
            shl_ent_010_002::shl_ent_010_002_surface_tokens()
        }
        ("shl_ent_010_003", "shl_ent_010_003_typography_and_icon_loader") => {
            shl_ent_010_003::shl_ent_010_003_typography_and_icon_loader()
        }
        ("shl_ent_020_001", "shl_ent_020_001_mobile_bottom_navigation") => {
            shl_ent_020_001::shl_ent_020_001_mobile_bottom_navigation()
        }
        ("shl_ent_030_001", "shl_ent_030_001_win11_native_exe_without_webview2") => {
            shl_ent_030_001::shl_ent_030_001_win11_native_exe_without_webview2()
        }
        ("shl_ent_030_002", "shl_ent_030_002_windows_app_dirs") => {
            shl_ent_030_002::shl_ent_030_002_windows_app_dirs()
        }
        ("shl_ent_410_201", "shl_ent_410_201_link_opens_space_object_block_file_or_member") => {
            shl_ent_410_201::shl_ent_410_201_link_opens_space_object_block_file_or_member()
        }
        ("shl_ent_070_003", "shl_ent_070_003_layout_holds_at_tile_sizes") => {
            shl_ent_070_003::shl_ent_070_003_layout_holds_at_tile_sizes()
        }
        ("shl_ent_070_005", "shl_ent_070_005_scale_factor_change_keeps_layout") => {
            shl_ent_070_005::shl_ent_070_005_scale_factor_change_keeps_layout()
        }
        ("shl_ent_lnx", "shl_ent_070_001_backend_prefers_wayland") => {
            shl_ent_lnx::shl_ent_070_001_backend_prefers_wayland()
        }
        ("shl_ent_lnx", "shl_ent_070_002_app_id_is_stable") => {
            shl_ent_lnx::shl_ent_070_002_app_id_is_stable()
        }
        ("shl_ent_lnx", "shl_ent_070_004_no_second_top_level_window") => {
            shl_ent_lnx::shl_ent_070_004_no_second_top_level_window()
        }
        ("shl_ent_lnx", "shl_ent_070_006_no_super_key_shortcuts") => {
            shl_ent_lnx::shl_ent_070_006_no_super_key_shortcuts()
        }
        ("shl_ent_lnx", "shl_ent_080_201_xdg_dirs_honour_overrides") => {
            shl_ent_lnx::shl_ent_080_201_xdg_dirs_honour_overrides()
        }
        ("shl_ent_lnx", "shl_ent_080_202_legacy_vault_is_moved_once") => {
            shl_ent_lnx::shl_ent_080_202_legacy_vault_is_moved_once()
        }
        ("shl_ent_lnx", "shl_ent_080_203_second_instance_forwards_link") => {
            shl_ent_lnx::shl_ent_080_203_second_instance_forwards_link()
        }
        ("shl_ent_lnx", "shl_ent_090_201_file_dialog_uses_portal") => {
            shl_ent_lnx::shl_ent_090_201_file_dialog_uses_portal()
        }
        ("shl_ent_lnx", "shl_ent_090_202_clipboard_round_trip") => {
            shl_ent_lnx::shl_ent_090_202_clipboard_round_trip()
        }
        ("shl_ent_lnx", "shl_ent_900_201_panic_report_has_no_object_content") => {
            shl_ent_lnx::shl_ent_900_201_panic_report_has_no_object_content()
        }
        ("shl_ent_097", "shl_ent_097_201_shell_type_renamed") => {
            shl_ent_097::shl_ent_097_201_shell_type_renamed()
        }
        ("shl_ent_097", "shl_ent_097_202_acceptance_doc_exists_and_is_linked") => {
            shl_ent_097::shl_ent_097_202_acceptance_doc_exists_and_is_linked()
        }
        ("shl_ent_095", "shl_ent_095_001_desktop_entry_matches_app_id") => {
            shl_ent_095::shl_ent_095_001_desktop_entry_matches_app_id()
        }
        ("shl_ent_095", "shl_ent_095_002_icons_exist_and_are_valid") => {
            shl_ent_095::shl_ent_095_002_icons_exist_and_are_valid()
        }
        ("shl_ent_095", "shl_ent_095_201_scheme_handler_declared") => {
            shl_ent_095::shl_ent_095_201_scheme_handler_declared()
        }
        ("shl_ent_095", "shl_ent_095_202_cli_flags") => shl_ent_095::shl_ent_095_202_cli_flags(),
        ("shl_ent_096", "shl_ent_096_201_theme_follow_maps_and_falls_back") => {
            shl_ent_096::shl_ent_096_201_theme_follow_maps_and_falls_back()
        }
        ("shl_ent_096", "shl_ent_096_202_update_notice_does_not_touch_vault") => {
            shl_ent_096::shl_ent_096_202_update_notice_does_not_touch_vault()
        }
        ("shl_ent_096", "shl_ent_096_101_no_super_shortcuts") => {
            shl_ent_096::shl_ent_096_101_no_super_shortcuts()
        }
        ("shl_set_210_201", "shl_set_210_201_appearance_accent_theme") => {
            shl_set_210_201::shl_set_210_201_appearance_accent_theme()
        }
        ("shl_set_210_301", "shl_set_210_301_theme_toggle") => {
            shl_set_210_301::shl_set_210_301_theme_toggle()
        }
        ("shl_set_210_202", "shl_set_210_202_rail_collapse_preferences") => {
            shl_set_210_202::shl_set_210_202_rail_collapse_preferences()
        }
        ("shl_set_220_101", "shl_set_220_101_ed25519_vault_key_inspector") => {
            shl_set_220_101::shl_set_220_101_ed25519_vault_key_inspector()
        }
        ("shl_set_220_201", "shl_set_220_201_reset_wipe_local_vault") => {
            shl_set_220_201::shl_set_220_201_reset_wipe_local_vault()
        }
        ("shl_set_230_201", "shl_set_230_201_local_api_keys_scoped_to_spaces_and_access") => {
            shl_set_230_201::shl_set_230_201_local_api_keys_scoped_to_spaces_and_access()
        }
        ("shl_set_070_settings_window", "shl_set_070_001_settings_window_pages") => {
            shl_set_070_settings_window::shl_set_070_001_settings_window_pages()
        }
        ("shl_set_070_settings_window", "shl_set_410_003_sign_out_dialog") => {
            shl_set_070_settings_window::shl_set_410_003_sign_out_dialog()
        }
        ("shl_set_070_settings_window", "shl_set_410_001_pin_dialog") => {
            shl_set_070_settings_window::shl_set_410_001_pin_dialog()
        }
        ("shl_set_010_vault_screens", "shl_set_010_001_create_vault_through_the_screens") => {
            shl_set_010_vault_screens::shl_set_010_001_create_vault_through_the_screens()
        }
        ("shl_set_010_vault_screens", "shl_set_010_002_welcome_by_keyboard") => {
            shl_set_010_vault_screens::shl_set_010_002_welcome_by_keyboard()
        }
        ("shl_set_010_vault_screens", "shl_set_010_003_preferences_behind_the_gear") => {
            shl_set_010_vault_screens::shl_set_010_003_preferences_behind_the_gear()
        }
        ("shl_set_010_vault_screens", "shl_set_010_004_each_lane_to_name_your_vault") => {
            shl_set_010_vault_screens::shl_set_010_004_each_lane_to_name_your_vault()
        }
        ("shl_set_010_vault_screens", "shl_set_060_003_add_login_security") => {
            shl_set_010_vault_screens::shl_set_060_003_add_login_security()
        }
        ("shl_set_010_vault_screens", "shl_set_050_002_a_good_key_opens_the_vault") => {
            shl_set_010_vault_screens::shl_set_050_002_a_good_key_opens_the_vault()
        }
        ("shl_set_010_vault_screens", "shl_set_050_001_open_with_key_screen") => {
            shl_set_010_vault_screens::shl_set_050_001_open_with_key_screen()
        }
        ("shl_set_010_vault_screens", "shl_set_060_001_unlock_screen_follows_the_lock") => {
            shl_set_010_vault_screens::shl_set_060_001_unlock_screen_follows_the_lock()
        }
        (
            "shl_ent_040_201_vault_key_field",
            "shl_ent_040_201_vault_key_field_blur_default_and_eye",
        ) => {
            shl_ent_040_201_vault_key_field::shl_ent_040_201_vault_key_field_blur_default_and_eye()
        }
        ("sprint50_onboarding_settings", "shl_onb_010_201_create_shows_phrase_once") => {
            sprint50_onboarding_settings::shl_onb_010_201_create_shows_phrase_once()
        }
        ("sprint50_onboarding_settings", "shl_onb_010_202_restore_opens_same_account") => {
            sprint50_onboarding_settings::shl_onb_010_202_restore_opens_same_account()
        }
        ("sprint50_onboarding_settings", "shl_set_250_301_reveal_phrase") => {
            sprint50_onboarding_settings::shl_set_250_301_reveal_phrase()
        }
        ("sprint50_onboarding_settings", "shl_set_250_302_revoke_device") => {
            sprint50_onboarding_settings::shl_set_250_302_revoke_device()
        }
        ("sprint50_onboarding_settings", "shl_set_260_201_import_node_config") => {
            sprint50_onboarding_settings::shl_set_260_201_import_node_config()
        }
        ("sprint50_onboarding_settings", "shl_set_260_202_local_only_confirmation") => {
            sprint50_onboarding_settings::shl_set_260_202_local_only_confirmation()
        }
        ("sprint50_onboarding_settings", "shl_set_250_303_pin_round_trip") => {
            sprint50_onboarding_settings::shl_set_250_303_pin_round_trip()
        }
        ("sprint50_onboarding_settings", "shl_set_250_305_password_round_trip") => {
            sprint50_onboarding_settings::shl_set_250_305_password_round_trip()
        }
        ("shl_set_070_settings_window", "shl_set_410_002_password_dialog") => {
            shl_set_070_settings_window::shl_set_410_002_password_dialog()
        }
        ("sprint50_onboarding_settings", "shl_set_250_304_autolock_fires") => {
            sprint50_onboarding_settings::shl_set_250_304_autolock_fires()
        }
        ("sprint50_onboarding_settings", "shl_set_sprint50_no_separate_sprint_vault_dirs") => {
            sprint50_onboarding_settings::shl_set_sprint50_no_separate_sprint_vault_dirs()
        }
        ("shl_ral_020_001", "shl_ral_020_001_left_side_rail_anytype_layout") => {
            shl_ral_020_001::shl_ral_020_001_left_side_rail_anytype_layout()
        }
        ("shl_ral_020_201", "shl_ral_020_201_edit_space_name_icon_and_description") => {
            shl_ral_020_201::shl_ral_020_201_edit_space_name_icon_and_description()
        }
        ("shl_ral_dashboard_openers", "shl_ral_dashboard_openers") => {
            shl_ral_dashboard_openers::shl_ral_dashboard_openers()
        }
        ("shl_top_020_001_status_bar", "shl_top_020_001_status_bar") => {
            shl_top_020_001_status_bar::shl_top_020_001_status_bar()
        }
        ("shl_ral_240_001_bin_page", "shl_ral_240_001_bin_page") => {
            shl_ral_240_001_bin_page::shl_ral_240_001_bin_page()
        }
        ("shl_ral_240_001_bin_page", "shl_ral_240_001_bin_view_bar") => {
            shl_ral_240_001_bin_page::shl_ral_240_001_bin_view_bar()
        }
        ("shl_ral_360_001", "shl_ral_360_001_arrow_keys_step_between_rail_rows") => {
            shl_ral_360_001::shl_ral_360_001_arrow_keys_step_between_rail_rows()
        }
        ("shl_ral_410_102", "shl_ral_410_102_space_menu_opens_from_the_header") => {
            shl_ral_410_102::shl_ral_410_102_space_menu_opens_from_the_header()
        }
        ("shl_ral_410_103", "shl_ral_410_103_section_menus_open_from_the_heading") => {
            shl_ral_410_103::shl_ral_410_103_section_menus_open_from_the_heading()
        }
        ("shl_ral_210_011", "shl_ral_210_011_pinned_objects_open_from_the_rail") => {
            shl_ral_210_011::shl_ral_210_011_pinned_objects_open_from_the_rail()
        }
        ("shl_ral_210_009", "shl_ral_210_009_space_overview_opens_from_pin") => {
            shl_ral_210_009::shl_ral_210_009_space_overview_opens_from_pin()
        }
        ("shl_ral_210_210", "shl_ral_210_210_choose_space_home_board_graph_or_object") => {
            shl_ral_210_210::shl_ral_210_210_choose_space_home_board_graph_or_object()
        }
        ("shl_ral_sprint51", "shl_ral_420_001_create_menu_uses_default_template") => {
            shl_ral_sprint51::shl_ral_420_001_create_menu_uses_default_template()
        }
        ("shl_ral_sprint51", "shl_ral_210_102_empty_types_hidden_by_default") => {
            shl_ral_sprint51::shl_ral_210_102_empty_types_hidden_by_default()
        }
        ("shl_ral_sprint51", "shl_ral_350_204_bento_from_drop") => {
            shl_ral_sprint51::shl_ral_350_204_bento_from_drop()
        }
        ("shl_ral_sprint51", "shl_ral_350_201_bento_kinds_open_targets") => {
            shl_ral_sprint51::shl_ral_350_201_bento_kinds_open_targets()
        }
        ("shl_ral_sprint51", "shl_ral_240_204_bin_bulk_actions") => {
            shl_ral_sprint51::shl_ral_240_204_bin_bulk_actions()
        }
        ("shl_ral_sprint51", "shl_ral_410_201_delete_space_confirmed") => {
            shl_ral_sprint51::shl_ral_410_201_delete_space_confirmed()
        }
        ("shl_ral_210_102", "shl_ral_210_102_show_empty_types_toggle") => {
            shl_ral_210_102::shl_ral_210_102_show_empty_types_toggle()
        }
        ("shl_ral_210_206", "shl_ral_210_206_new_object_creates_and_opens_task") => {
            shl_ral_210_206::shl_ral_210_206_new_object_creates_and_opens_task()
        }
        ("shl_ral_210_002", "shl_ral_210_002_type_tree_shows_live_sqlite_counts") => {
            shl_ral_210_002::shl_ral_210_002_type_tree_shows_live_sqlite_counts()
        }
        ("shl_ral_210_205", "shl_ral_210_205_click_type_routes_zone4_to_query_view") => {
            shl_ral_210_205::shl_ral_210_205_click_type_routes_zone4_to_query_view()
        }
        ("shl_ral_430_002", "shl_ral_430_002_new_type_popover_creates_custom_type") => {
            shl_ral_430_002::shl_ral_430_002_new_type_popover_creates_custom_type()
        }
        ("shl_ral_210_003", "shl_ral_210_003_pinned_favorites_list") => {
            shl_ral_210_003::shl_ral_210_003_pinned_favorites_list()
        }
        ("shl_ral_210_004", "shl_ral_210_004_saved_view_nav_opens_layout") => {
            shl_ral_210_004::shl_ral_210_004_saved_view_nav_opens_layout()
        }
        ("shl_ral_210_005", "shl_ral_210_005_installed_tool_shortcut_opens") => {
            shl_ral_210_005::shl_ral_210_005_installed_tool_shortcut_opens()
        }
        ("shl_ral_210_207", "shl_ral_210_207_shared_data_opens_privacy") => {
            shl_ral_210_207::shl_ral_210_207_shared_data_opens_privacy()
        }
        ("shl_ral_240_202", "shl_ral_240_202_restore_from_bin") => {
            shl_ral_240_202::shl_ral_240_202_restore_from_bin()
        }
        ("shl_ral_240_203", "shl_ral_240_203_purge_from_bin") => {
            shl_ral_240_203::shl_ral_240_203_purge_from_bin()
        }
        ("shl_ral_240_204", "shl_ral_240_204_restore_or_purge_several_bin_items") => {
            shl_ral_240_204::shl_ral_240_204_restore_or_purge_several_bin_items()
        }
        ("shl_ral_350_101", "shl_ral_350_101_sidebar_bento_board_or_compact_links") => {
            shl_ral_350_101::shl_ral_350_101_sidebar_bento_board_or_compact_links()
        }
        ("shl_ral_350_201", "shl_ral_350_201_sidebar_bentos_open_link_tree_or_list") => {
            shl_ral_350_201::shl_ral_350_201_sidebar_bentos_open_link_tree_or_list()
        }
        ("shl_ral_350_202", "shl_ral_350_202_type_bento_can_be_hidden_or_removed") => {
            shl_ral_350_202::shl_ral_350_202_type_bento_can_be_hidden_or_removed()
        }
        ("shl_ral_350_203", "shl_ral_350_203_drag_sidebar_entries_to_reorder_them") => {
            shl_ral_350_203::shl_ral_350_203_drag_sidebar_entries_to_reorder_them()
        }
        ("shl_ral_350_204", "shl_ral_350_204_bento_from_open_or_drop") => {
            shl_ral_350_204::shl_ral_350_204_bento_from_open_or_drop()
        }
        ("shl_ral_350_205", "shl_ral_350_205_bento_calendar_board_gallery") => {
            shl_ral_350_205::shl_ral_350_205_bento_calendar_board_gallery()
        }
        ("shl_ral_020_001_b", "shl_ral_020_001_create_a_folder_in_the_wiki_tree") => {
            shl_ral_020_001_b::shl_ral_020_001_create_a_folder_in_the_wiki_tree()
        }
        ("shl_spc_260_301", "shl_spc_260_301_drag_a_wiki_page_to_a_new_parent_or_position") => {
            shl_spc_260_301::shl_spc_260_301_drag_a_wiki_page_to_a_new_parent_or_position()
        }
        ("shl_ral_210_208", "shl_ral_210_208_open_todays_journal_page") => {
            shl_ral_210_208::shl_ral_210_208_open_todays_journal_page()
        }
        ("shl_ral_350_102", "shl_ral_350_102_manage_bentos_rail_sections") => {
            shl_ral_350_102::shl_ral_350_102_manage_bentos_rail_sections()
        }
        ("shl_ral_350_207", "shl_ral_350_207_edit_bentos_control_opens_manage_sections") => {
            shl_ral_350_207::shl_ral_350_207_edit_bentos_control_opens_manage_sections()
        }
        ("shl_ral_210_209", "shl_ral_210_209_space_conversation_entry") => {
            shl_ral_210_209::shl_ral_210_209_space_conversation_entry()
        }
        ("shl_ral_410_101", "shl_ral_410_101_space_switcher_popover") => {
            shl_ral_410_101::shl_ral_410_101_space_switcher_popover()
        }
        ("shl_ral_420_101", "shl_ral_420_101_create_menu_row_actions") => {
            shl_ral_420_101::shl_ral_420_101_create_menu_row_actions()
        }
        ("shl_ral_420_201", "shl_ral_420_201_set_default_type_and_create") => {
            shl_ral_420_201::shl_ral_420_201_set_default_type_and_create()
        }
        ("shl_ral_420_202", "shl_ral_420_202_open_type_page") => {
            shl_ral_420_202::shl_ral_420_202_open_type_page()
        }
        (
            "regression_first_launch_wires_shell",
            "regression_first_launch_wires_shell_without_restart",
        ) => {
            regression_first_launch_wires_shell::regression_first_launch_wires_shell_without_restart(
            )
        }
        ("shl_text_input_appends", "text_fields_append_past_the_first_character") => {
            shl_text_input_appends::text_fields_append_past_the_first_character()
        }
        ("shl_top_010_001", "shl_top_010_001_sticky_topbar_layout") => {
            shl_top_010_001::shl_top_010_001_sticky_topbar_layout()
        }
        ("shl_top_110_101", "shl_top_110_101_breadcrumb_trail_display") => {
            shl_top_110_101::shl_top_110_101_breadcrumb_trail_display()
        }
        ("shl_top_110_102", "shl_top_110_102_back_forward_navigation_stack") => {
            shl_top_110_102::shl_top_110_102_back_forward_navigation_stack()
        }
        ("shl_top_120_101", "shl_top_120_101_command_and_i8_search") => {
            shl_top_120_101::shl_top_120_101_command_and_i8_search()
        }
        ("shl_top_120_102", "shl_top_120_102_search_leads_with_title_then_snippet") => {
            shl_top_120_102::shl_top_120_102_search_leads_with_title_then_snippet()
        }
        ("shl_top_120_103", "shl_top_120_103_search_every_space_then_one_author") => {
            shl_top_120_103::shl_top_120_103_search_every_space_then_one_author()
        }
        ("shl_top_120_201", "shl_top_120_201_save_search_as_collection") => {
            shl_top_120_201::shl_top_120_201_save_search_as_collection()
        }
        ("shl_ttl_115_101", "shl_ttl_115_101_object_tab_strip") => {
            shl_ttl_115_101::shl_ttl_115_101_object_tab_strip()
        }
        ("shl_top_120_301", "shl_top_120_301_ctrl_k_no_super") => {
            shl_top_120_301::shl_top_120_301_ctrl_k_no_super()
        }
        ("shl_top_120_301", "shl_top_120_301_ctrl_p_opens_palette_ctrl_f_does_not") => {
            shl_top_120_301::shl_top_120_301_ctrl_p_opens_palette_ctrl_f_does_not()
        }
        ("shl_top_120_302", "shl_top_120_302_body_hit_opens_block") => {
            shl_top_120_302::shl_top_120_302_body_hit_opens_block()
        }
        ("shl_top_120_301", "shl_top_120_301_arrow_keys_scroll_to_the_highlighted_row") => {
            shl_top_120_301::shl_top_120_301_arrow_keys_scroll_to_the_highlighted_row()
        }
        ("shl_top_120_301", "shl_top_120_301_footer_stays_at_the_bottom") => {
            shl_top_120_301::shl_top_120_301_footer_stays_at_the_bottom()
        }
        ("shl_top_120_401", "shl_top_120_401_anytype_style_search_window") => {
            shl_top_120_401::shl_top_120_401_anytype_style_search_window()
        }
        ("shl_top_130_201", "shl_top_130_201_new_object_button") => {
            shl_top_130_201::shl_top_130_201_new_object_button()
        }
        ("shl_top_anytype_layout", "shl_top_anytype_layout") => {
            shl_top_anytype_layout::shl_top_anytype_layout()
        }
        ("shl_top_130_202", "shl_top_130_202_default_type_used_by_create") => {
            shl_top_130_202::shl_top_130_202_default_type_used_by_create()
        }
        ("shl_ttl_410_101", "shl_ttl_410_101_central_menu_clickthrough") => {
            shl_ttl_410_101::shl_ttl_410_101_central_menu_clickthrough()
        }
        ("shl_ttl_410_102", "shl_ttl_410_102_window_menu") => {
            shl_ttl_410_102::shl_ttl_410_102_window_menu()
        }
        ("shl_ntf_010_001", "shl_ntf_010_001_notification_inbox_clickthrough") => {
            shl_ntf_010_001::shl_ntf_010_001_notification_inbox_clickthrough()
        }
        ("cvs_qry_210_101", "cvs_qry_210_101_all_objects_page_clickthrough") => {
            cvs_qry_210_101::cvs_qry_210_101_all_objects_page_clickthrough()
        }
        ("shl_ttl_410_103", "shl_ttl_410_103_recently_opened") => {
            shl_ttl_410_103::shl_ttl_410_103_recently_opened()
        }
        ("shl_bnt_410_101", "shl_bnt_410_101_bento_layout_keeps_place_and_target") => {
            shl_bnt_410_101::shl_bnt_410_101_bento_layout_keeps_place_and_target()
        }
        ("cvs_gph_410_101", "cvs_gph_410_101_graph_local_toggle_defaults_off") => {
            cvs_gph_410_101::cvs_gph_410_101_graph_local_toggle_defaults_off()
        }
        ("shl_top_140_101", "shl_top_140_101_sync_status_pill") => {
            shl_top_140_101::shl_top_140_101_sync_status_pill()
        }
        ("shl_top_140_301", "shl_top_140_301_pill_tracks_status") => {
            shl_top_140_301::shl_top_140_301_pill_tracks_status()
        }
        ("shl_top_140_102", "shl_top_140_102_sync_detail_shows_phase_and_peer_counts") => {
            shl_top_140_102::shl_top_140_102_sync_detail_shows_phase_and_peer_counts()
        }
        ("shl_top_140_202", "shl_top_140_202_sync_the_open_space_now") => {
            shl_top_140_202::shl_top_140_202_sync_the_open_space_now()
        }
        ("shl_top_140_401", "shl_top_140_401_share_ucan_trigger") => {
            shl_top_140_401::shl_top_140_401_share_ucan_trigger()
        }
        (
            "shl_top_160_101",
            "shl_top_160_101_long_running_work_shows_progress_and_can_be_cancelled",
        ) => {
            shl_top_160_101::shl_top_160_101_long_running_work_shows_progress_and_can_be_cancelled()
        }
        ("shl_top_170_101", "shl_top_170_101_notice_clears_when_any_owner_device_reads_it") => {
            shl_top_170_101::shl_top_170_101_notice_clears_when_any_owner_device_reads_it()
        }
        ("shl_ral_040_001", "shl_ral_040_001_right_sidebar_frame") => {
            shl_ral_040_001::shl_ral_040_001_right_sidebar_frame()
        }
        ("shl_ral_001_301", "shl_ral_001_301_left_rail_resize_handle") => {
            shl_ral_001_301::shl_ral_001_301_left_rail_resize_handle()
        }
        ("shl_ral_001_301", "shl_ral_001_301_right_rail_resize_handle") => {
            shl_ral_001_301::shl_ral_001_301_right_rail_resize_handle()
        }
        ("shl_ral_260_001", "shl_ral_260_001_name_opens_property_options") => {
            shl_ral_260_001::shl_ral_260_001_name_opens_property_options()
        }
        ("shl_ent_011_203", "shl_ent_011_203_properties_toggle_and_ctrl_shift_r") => {
            shl_ent_011_203::shl_ent_011_203_properties_toggle_and_ctrl_shift_r()
        }
        ("shl_ral_270_001", "shl_ral_270_001_properties_sidebar") => {
            shl_ral_270_001::shl_ral_270_001_properties_sidebar()
        }
        ("shl_ral_270_401", "shl_ral_270_401_shared_with_row") => {
            shl_ral_270_401::shl_ral_270_401_shared_with_row()
        }
        ("shl_ral_440_401", "shl_ral_440_401_shared_with_popover") => {
            shl_ral_440_401::shl_ral_440_401_shared_with_popover()
        }
        ("shl_set_070_012", "shl_set_070_012_privacy_sharing_page") => {
            shl_set_070_012::shl_set_070_012_privacy_sharing_page()
        }
        ("shl_ral_250", "shl_ral_250_001_editing_type_sidebar") => {
            shl_ral_250::shl_ral_250_001_editing_type_sidebar()
        }
        ("shl_ral_250", "shl_ral_250_001_keyboard_only") => {
            shl_ral_250::shl_ral_250_001_keyboard_only()
        }
        ("shl_ral_250", "shl_ral_250_001_smallest_window") => {
            shl_ral_250::shl_ral_250_001_smallest_window()
        }
        ("shl_ral_250", "cvs_scm_210_120_type_page") => shl_ral_250::cvs_scm_210_120_type_page(),
        ("shl_ral_250", "shl_ral_250_207_save_and_cancel") => {
            shl_ral_250::shl_ral_250_207_save_and_cancel()
        }
        ("shl_ral_250", "shl_ral_310_201_type_names") => shl_ral_250::shl_ral_310_201_type_names(),
        ("shl_ral_320", "shl_ral_320_001_layout_panel") => {
            shl_ral_320::shl_ral_320_001_layout_panel()
        }
        ("shl_ral_320", "shl_ral_320_206_layout") => shl_ral_320::shl_ral_320_206_layout(),
        ("shl_ral_330", "shl_ral_330_101_template_cards") => {
            shl_ral_330::shl_ral_330_101_template_cards()
        }
        ("shl_ral_330", "shl_ral_330_101_type_draft_survives_opening_template") => {
            shl_ral_330::shl_ral_330_101_type_draft_survives_opening_template()
        }
        ("shl_ral_330", "shl_ral_330_101_space_settings_hides_when_template_opens") => {
            shl_ral_330::shl_ral_330_101_space_settings_hides_when_template_opens()
        }
        ("shl_ral_330", "shl_ral_330_201_add_template") => {
            shl_ral_330::shl_ral_330_201_add_template()
        }
        ("shl_ral_330", "shl_ral_330_202_set_default_template") => {
            shl_ral_330::shl_ral_330_202_set_default_template()
        }
        ("shl_ral_340", "shl_ral_340_001_properties_panel") => {
            shl_ral_340::shl_ral_340_001_properties_panel()
        }
        ("shl_ral_340", "shl_ral_340_101_header_section") => {
            shl_ral_340::shl_ral_340_101_header_section()
        }
        ("shl_ral_340", "shl_ral_340_102_properties_panel_section") => {
            shl_ral_340::shl_ral_340_102_properties_panel_section()
        }
        ("shl_ral_340", "shl_ral_340_103_hidden_section") => {
            shl_ral_340::shl_ral_340_103_hidden_section()
        }
        ("shl_ral_340", "shl_ral_340_104_found_in_objects") => {
            shl_ral_340::shl_ral_340_104_found_in_objects()
        }
        ("shl_ral_340", "shl_ral_340_201_add_and_remove") => {
            shl_ral_340::shl_ral_340_201_add_and_remove()
        }
        ("shl_ral_340", "shl_ral_340_301_drag_between_sections") => {
            shl_ral_340::shl_ral_340_301_drag_between_sections()
        }
        ("shl_ral_320", "shl_ral_320_202_header_position") => {
            shl_ral_320::shl_ral_320_202_header_position()
        }
        ("shl_ral_320", "shl_ral_320_203_properties_view") => {
            shl_ral_320::shl_ral_320_203_properties_view()
        }
        ("shl_ral_320", "shl_ral_320_204_full_width") => shl_ral_320::shl_ral_320_204_full_width(),
        ("shl_ral_320", "cvs_blk_430_104_layout_width_slider") => {
            shl_ral_320::cvs_blk_430_104_layout_width_slider()
        }
        ("shl_ral_320_205", "shl_ral_320_205_description_switch_and_note_header") => {
            shl_ral_320_205::shl_ral_320_205_description_switch_and_note_header()
        }
        ("shl_ral_270_002", "shl_ral_270_002_in_space_picker_without_type_editor") => {
            shl_ral_270_002::shl_ral_270_002_in_space_picker_without_type_editor()
        }
        ("shl_ral_270_002", "shl_ral_270_002_keyboard_only") => {
            shl_ral_270_002::shl_ral_270_002_keyboard_only()
        }
        ("shl_ral_270_002", "shl_ral_270_002_local_properties") => {
            shl_ral_270_002::shl_ral_270_002_local_properties()
        }
        other => panic!("unhandled test {other:?}"),
    }
}

const TESTS: &[(&str, &str)] = &[
    (
        "shl_dok_010_001",
        "shl_dok_010_001_rail_surface_right_border_and_collapse",
    ),
    ("shl_dok_010_001", "shl_dok_010_001_dock_tiles"),
    ("shl_dok_110_201", "shl_dok_110_201_command_center_pin"),
    (
        "shl_dok_210_101",
        "shl_dok_210_101_spaces_list_bound_to_vec_model",
    ),
    (
        "shl_dok_210_201",
        "shl_dok_210_201_select_space_switches_vault_partition",
    ),
    (
        "shl_dok_220_101",
        "shl_dok_220_101_joined_community_hubs_list",
    ),
    (
        "shl_dok_230_201",
        "shl_dok_230_201_account_favorites_tree_synced_apart_from_space_pins",
    ),
    (
        "shl_dok_410_201",
        "shl_dok_410_201_new_space_modal_initializes_ucan_root",
    ),
    (
        "shl_dok_410_202",
        "shl_dok_410_202_delete_a_space_after_typing_its_name",
    ),
    ("shl_ent_010_001", "shl_ent_010_001_four_zone_window_frame"),
    ("shl_ent_010_002", "shl_ent_010_002_surface_tokens"),
    (
        "shl_ent_010_003",
        "shl_ent_010_003_typography_and_icon_loader",
    ),
    (
        "shl_ent_020_001",
        "shl_ent_020_001_mobile_bottom_navigation",
    ),
    (
        "shl_ent_030_001",
        "shl_ent_030_001_win11_native_exe_without_webview2",
    ),
    ("shl_ent_030_002", "shl_ent_030_002_windows_app_dirs"),
    (
        "shl_ent_410_201",
        "shl_ent_410_201_link_opens_space_object_block_file_or_member",
    ),
    (
        "shl_ent_070_003",
        "shl_ent_070_003_layout_holds_at_tile_sizes",
    ),
    (
        "shl_ent_070_005",
        "shl_ent_070_005_scale_factor_change_keeps_layout",
    ),
    ("shl_ent_lnx", "shl_ent_070_001_backend_prefers_wayland"),
    ("shl_ent_lnx", "shl_ent_070_002_app_id_is_stable"),
    ("shl_ent_lnx", "shl_ent_070_004_no_second_top_level_window"),
    ("shl_ent_lnx", "shl_ent_070_006_no_super_key_shortcuts"),
    ("shl_ent_lnx", "shl_ent_080_201_xdg_dirs_honour_overrides"),
    ("shl_ent_lnx", "shl_ent_080_202_legacy_vault_is_moved_once"),
    (
        "shl_ent_lnx",
        "shl_ent_080_203_second_instance_forwards_link",
    ),
    ("shl_ent_lnx", "shl_ent_090_201_file_dialog_uses_portal"),
    ("shl_ent_lnx", "shl_ent_090_202_clipboard_round_trip"),
    (
        "shl_ent_lnx",
        "shl_ent_900_201_panic_report_has_no_object_content",
    ),
    ("shl_ent_097", "shl_ent_097_201_shell_type_renamed"),
    (
        "shl_ent_097",
        "shl_ent_097_202_acceptance_doc_exists_and_is_linked",
    ),
    (
        "shl_ent_095",
        "shl_ent_095_001_desktop_entry_matches_app_id",
    ),
    ("shl_ent_095", "shl_ent_095_002_icons_exist_and_are_valid"),
    ("shl_ent_095", "shl_ent_095_201_scheme_handler_declared"),
    ("shl_ent_095", "shl_ent_095_202_cli_flags"),
    (
        "shl_ent_096",
        "shl_ent_096_201_theme_follow_maps_and_falls_back",
    ),
    (
        "shl_ent_096",
        "shl_ent_096_202_update_notice_does_not_touch_vault",
    ),
    ("shl_ent_096", "shl_ent_096_101_no_super_shortcuts"),
    ("shl_set_210_201", "shl_set_210_201_appearance_accent_theme"),
    ("shl_set_210_301", "shl_set_210_301_theme_toggle"),
    (
        "shl_set_210_202",
        "shl_set_210_202_rail_collapse_preferences",
    ),
    (
        "shl_set_220_101",
        "shl_set_220_101_ed25519_vault_key_inspector",
    ),
    ("shl_set_220_201", "shl_set_220_201_reset_wipe_local_vault"),
    (
        "shl_set_070_settings_window",
        "shl_set_070_001_settings_window_pages",
    ),
    ("shl_set_070_settings_window", "shl_set_410_001_pin_dialog"),
    (
        "shl_set_070_settings_window",
        "shl_set_410_003_sign_out_dialog",
    ),
    (
        "shl_set_230_201",
        "shl_set_230_201_local_api_keys_scoped_to_spaces_and_access",
    ),
    (
        "shl_set_010_vault_screens",
        "shl_set_010_001_create_vault_through_the_screens",
    ),
    (
        "shl_set_010_vault_screens",
        "shl_set_010_002_welcome_by_keyboard",
    ),
    (
        "shl_set_010_vault_screens",
        "shl_set_010_003_preferences_behind_the_gear",
    ),
    (
        "shl_set_010_vault_screens",
        "shl_set_010_004_each_lane_to_name_your_vault",
    ),
    (
        "shl_set_010_vault_screens",
        "shl_set_060_003_add_login_security",
    ),
    (
        "shl_set_010_vault_screens",
        "shl_set_050_002_a_good_key_opens_the_vault",
    ),
    (
        "shl_set_010_vault_screens",
        "shl_set_050_001_open_with_key_screen",
    ),
    (
        "shl_set_010_vault_screens",
        "shl_set_060_001_unlock_screen_follows_the_lock",
    ),
    (
        "shl_ent_040_201_vault_key_field",
        "shl_ent_040_201_vault_key_field_blur_default_and_eye",
    ),
    (
        "sprint50_onboarding_settings",
        "shl_onb_010_201_create_shows_phrase_once",
    ),
    (
        "sprint50_onboarding_settings",
        "shl_onb_010_202_restore_opens_same_account",
    ),
    (
        "sprint50_onboarding_settings",
        "shl_set_250_301_reveal_phrase",
    ),
    (
        "sprint50_onboarding_settings",
        "shl_set_250_302_revoke_device",
    ),
    (
        "sprint50_onboarding_settings",
        "shl_set_260_201_import_node_config",
    ),
    (
        "sprint50_onboarding_settings",
        "shl_set_260_202_local_only_confirmation",
    ),
    (
        "sprint50_onboarding_settings",
        "shl_set_250_303_pin_round_trip",
    ),
    (
        "sprint50_onboarding_settings",
        "shl_set_250_305_password_round_trip",
    ),
    (
        "shl_set_070_settings_window",
        "shl_set_410_002_password_dialog",
    ),
    (
        "sprint50_onboarding_settings",
        "shl_set_250_304_autolock_fires",
    ),
    (
        "sprint50_onboarding_settings",
        "shl_set_sprint50_no_separate_sprint_vault_dirs",
    ),
    (
        "shl_ral_020_001",
        "shl_ral_020_001_left_side_rail_anytype_layout",
    ),
    (
        "shl_ral_020_201",
        "shl_ral_020_201_edit_space_name_icon_and_description",
    ),
    (
        "shl_ral_210_009",
        "shl_ral_210_009_space_overview_opens_from_pin",
    ),
    (
        "shl_ral_360_001",
        "shl_ral_360_001_arrow_keys_step_between_rail_rows",
    ),
    (
        "shl_ral_410_102",
        "shl_ral_410_102_space_menu_opens_from_the_header",
    ),
    (
        "shl_ral_410_103",
        "shl_ral_410_103_section_menus_open_from_the_heading",
    ),
    (
        "shl_ral_210_011",
        "shl_ral_210_011_pinned_objects_open_from_the_rail",
    ),
    ("shl_ral_dashboard_openers", "shl_ral_dashboard_openers"),
    ("shl_ral_240_001_bin_page", "shl_ral_240_001_bin_page"),
    ("shl_ral_240_001_bin_page", "shl_ral_240_001_bin_view_bar"),
    ("shl_top_020_001_status_bar", "shl_top_020_001_status_bar"),
    (
        "shl_ral_210_210",
        "shl_ral_210_210_choose_space_home_board_graph_or_object",
    ),
    (
        "shl_ral_sprint51",
        "shl_ral_420_001_create_menu_uses_default_template",
    ),
    (
        "shl_ral_sprint51",
        "shl_ral_210_102_empty_types_hidden_by_default",
    ),
    ("shl_ral_sprint51", "shl_ral_350_204_bento_from_drop"),
    (
        "shl_ral_sprint51",
        "shl_ral_350_201_bento_kinds_open_targets",
    ),
    ("shl_ral_sprint51", "shl_ral_240_204_bin_bulk_actions"),
    ("shl_ral_sprint51", "shl_ral_410_201_delete_space_confirmed"),
    ("shl_ral_210_102", "shl_ral_210_102_show_empty_types_toggle"),
    (
        "shl_ral_210_206",
        "shl_ral_210_206_new_object_creates_and_opens_task",
    ),
    (
        "shl_ral_210_002",
        "shl_ral_210_002_type_tree_shows_live_sqlite_counts",
    ),
    (
        "shl_ral_210_205",
        "shl_ral_210_205_click_type_routes_zone4_to_query_view",
    ),
    (
        "shl_ral_430_002",
        "shl_ral_430_002_new_type_popover_creates_custom_type",
    ),
    ("shl_ral_210_003", "shl_ral_210_003_pinned_favorites_list"),
    (
        "shl_ral_210_004",
        "shl_ral_210_004_saved_view_nav_opens_layout",
    ),
    (
        "shl_ral_210_005",
        "shl_ral_210_005_installed_tool_shortcut_opens",
    ),
    (
        "shl_ral_210_207",
        "shl_ral_210_207_shared_data_opens_privacy",
    ),
    ("shl_ral_240_202", "shl_ral_240_202_restore_from_bin"),
    ("shl_ral_240_203", "shl_ral_240_203_purge_from_bin"),
    (
        "shl_ral_240_204",
        "shl_ral_240_204_restore_or_purge_several_bin_items",
    ),
    (
        "shl_ral_350_101",
        "shl_ral_350_101_sidebar_bento_board_or_compact_links",
    ),
    (
        "shl_ral_350_201",
        "shl_ral_350_201_sidebar_bentos_open_link_tree_or_list",
    ),
    (
        "shl_ral_350_202",
        "shl_ral_350_202_type_bento_can_be_hidden_or_removed",
    ),
    (
        "shl_ral_350_203",
        "shl_ral_350_203_drag_sidebar_entries_to_reorder_them",
    ),
    ("shl_ral_350_204", "shl_ral_350_204_bento_from_open_or_drop"),
    (
        "shl_ral_350_205",
        "shl_ral_350_205_bento_calendar_board_gallery",
    ),
    (
        "shl_ral_020_001_b",
        "shl_ral_020_001_create_a_folder_in_the_wiki_tree",
    ),
    (
        "shl_spc_260_301",
        "shl_spc_260_301_drag_a_wiki_page_to_a_new_parent_or_position",
    ),
    (
        "shl_ral_210_208",
        "shl_ral_210_208_open_todays_journal_page",
    ),
    (
        "shl_ral_350_102",
        "shl_ral_350_102_manage_bentos_rail_sections",
    ),
    (
        "shl_ral_350_207",
        "shl_ral_350_207_edit_bentos_control_opens_manage_sections",
    ),
    (
        "shl_ral_210_209",
        "shl_ral_210_209_space_conversation_entry",
    ),
    ("shl_ral_410_101", "shl_ral_410_101_space_switcher_popover"),
    ("shl_ral_420_101", "shl_ral_420_101_create_menu_row_actions"),
    (
        "shl_ral_420_201",
        "shl_ral_420_201_set_default_type_and_create",
    ),
    ("shl_ral_420_202", "shl_ral_420_202_open_type_page"),
    (
        "shl_text_input_appends",
        "text_fields_append_past_the_first_character",
    ),
    (
        "regression_first_launch_wires_shell",
        "regression_first_launch_wires_shell_without_restart",
    ),
    ("shl_top_010_001", "shl_top_010_001_sticky_topbar_layout"),
    (
        "shl_top_110_101",
        "shl_top_110_101_breadcrumb_trail_display",
    ),
    (
        "shl_top_110_102",
        "shl_top_110_102_back_forward_navigation_stack",
    ),
    ("shl_top_120_101", "shl_top_120_101_command_and_i8_search"),
    (
        "shl_top_120_102",
        "shl_top_120_102_search_leads_with_title_then_snippet",
    ),
    (
        "shl_top_120_103",
        "shl_top_120_103_search_every_space_then_one_author",
    ),
    (
        "shl_top_120_201",
        "shl_top_120_201_save_search_as_collection",
    ),
    ("shl_ttl_115_101", "shl_ttl_115_101_object_tab_strip"),
    ("shl_top_120_301", "shl_top_120_301_ctrl_k_no_super"),
    (
        "shl_top_120_301",
        "shl_top_120_301_ctrl_p_opens_palette_ctrl_f_does_not",
    ),
    (
        "shl_top_120_301",
        "shl_top_120_301_footer_stays_at_the_bottom",
    ),
    (
        "shl_top_120_301",
        "shl_top_120_301_arrow_keys_scroll_to_the_highlighted_row",
    ),
    ("shl_top_120_302", "shl_top_120_302_body_hit_opens_block"),
    (
        "shl_top_120_401",
        "shl_top_120_401_anytype_style_search_window",
    ),
    ("shl_top_130_201", "shl_top_130_201_new_object_button"),
    ("shl_top_anytype_layout", "shl_top_anytype_layout"),
    (
        "shl_top_130_202",
        "shl_top_130_202_default_type_used_by_create",
    ),
    ("shl_top_140_101", "shl_top_140_101_sync_status_pill"),
    (
        "cvs_gph_410_101",
        "cvs_gph_410_101_graph_local_toggle_defaults_off",
    ),
    (
        "shl_ttl_410_101",
        "shl_ttl_410_101_central_menu_clickthrough",
    ),
    ("shl_ttl_410_102", "shl_ttl_410_102_window_menu"),
    (
        "shl_ntf_010_001",
        "shl_ntf_010_001_notification_inbox_clickthrough",
    ),
    (
        "cvs_qry_210_101",
        "cvs_qry_210_101_all_objects_page_clickthrough",
    ),
    ("shl_ttl_410_103", "shl_ttl_410_103_recently_opened"),
    (
        "shl_bnt_410_101",
        "shl_bnt_410_101_bento_layout_keeps_place_and_target",
    ),
    ("shl_top_140_301", "shl_top_140_301_pill_tracks_status"),
    (
        "shl_top_140_102",
        "shl_top_140_102_sync_detail_shows_phase_and_peer_counts",
    ),
    ("shl_top_140_202", "shl_top_140_202_sync_the_open_space_now"),
    ("shl_top_140_401", "shl_top_140_401_share_ucan_trigger"),
    (
        "shl_top_160_101",
        "shl_top_160_101_long_running_work_shows_progress_and_can_be_cancelled",
    ),
    (
        "shl_top_170_101",
        "shl_top_170_101_notice_clears_when_any_owner_device_reads_it",
    ),
    ("shl_ral_040_001", "shl_ral_040_001_right_sidebar_frame"),
    ("shl_ral_001_301", "shl_ral_001_301_left_rail_resize_handle"),
    (
        "shl_ral_001_301",
        "shl_ral_001_301_right_rail_resize_handle",
    ),
    (
        "shl_ral_260_001",
        "shl_ral_260_001_name_opens_property_options",
    ),
    (
        "shl_ent_011_203",
        "shl_ent_011_203_properties_toggle_and_ctrl_shift_r",
    ),
    ("shl_ral_270_001", "shl_ral_270_001_properties_sidebar"),
    ("shl_ral_270_401", "shl_ral_270_401_shared_with_row"),
    ("shl_ral_440_401", "shl_ral_440_401_shared_with_popover"),
    ("shl_set_070_012", "shl_set_070_012_privacy_sharing_page"),
    ("shl_ral_250", "shl_ral_250_001_editing_type_sidebar"),
    ("shl_ral_250", "shl_ral_250_001_keyboard_only"),
    ("shl_ral_250", "shl_ral_250_001_smallest_window"),
    ("shl_ral_250", "cvs_scm_210_120_type_page"),
    ("shl_ral_250", "shl_ral_250_207_save_and_cancel"),
    ("shl_ral_250", "shl_ral_310_201_type_names"),
    ("shl_ral_320", "shl_ral_320_001_layout_panel"),
    ("shl_ral_320", "shl_ral_320_206_layout"),
    ("shl_ral_330", "shl_ral_330_101_template_cards"),
    (
        "shl_ral_330",
        "shl_ral_330_101_type_draft_survives_opening_template",
    ),
    (
        "shl_ral_330",
        "shl_ral_330_101_space_settings_hides_when_template_opens",
    ),
    ("shl_ral_330", "shl_ral_330_202_set_default_template"),
    ("shl_ral_330", "shl_ral_330_201_add_template"),
    ("shl_ral_340", "shl_ral_340_001_properties_panel"),
    ("shl_ral_340", "shl_ral_340_101_header_section"),
    ("shl_ral_340", "shl_ral_340_102_properties_panel_section"),
    ("shl_ral_340", "shl_ral_340_103_hidden_section"),
    ("shl_ral_340", "shl_ral_340_104_found_in_objects"),
    ("shl_ral_340", "shl_ral_340_201_add_and_remove"),
    ("shl_ral_340", "shl_ral_340_301_drag_between_sections"),
    ("shl_ral_320", "shl_ral_320_202_header_position"),
    ("shl_ral_320", "shl_ral_320_203_properties_view"),
    ("shl_ral_320", "shl_ral_320_204_full_width"),
    ("shl_ral_320", "cvs_blk_430_104_layout_width_slider"),
    (
        "shl_ral_320_205",
        "shl_ral_320_205_description_switch_and_note_header",
    ),
    (
        "shl_ral_270_002",
        "shl_ral_270_002_in_space_picker_without_type_editor",
    ),
    ("shl_ral_270_002", "shl_ral_270_002_keyboard_only"),
    ("shl_ral_270_002", "shl_ral_270_002_local_properties"),
    (
        "vault_entry_create_space",
        "cntrl_f_286_continue_waits_for_a_choice",
    ),
    ("vault_entry_create_space", "cntrl_f_286_keyboard_alone"),
    (
        "vault_entry_create_space",
        "cntrl_f_286_screen_carries_its_code",
    ),
    (
        "vault_entry_create_space",
        "cntrl_f_286_fits_the_smallest_window",
    ),
    (
        "vault_entry_just_me",
        "cntrl_f_287_template_can_be_picked_or_skipped",
    ),
    (
        "vault_entry_just_me",
        "cntrl_f_292_vault_key_warning_and_no_keychain_copy",
    ),
    ("vault_entry_just_me", "cntrl_f_287_basic_setup_by_keyboard"),
    (
        "vault_entry_just_me",
        "cntrl_f_287_setup_done_continues_with_enter",
    ),
    (
        "vault_entry_just_me",
        "cntrl_f_287_just_me_screens_match_figma_places",
    ),
    ("vault_entry_groups", "cntrl_f_305_lists_pick_and_continue"),
    (
        "vault_entry_groups",
        "cntrl_f_305_switches_start_as_in_figma",
    ),
    ("vault_entry_groups", "cntrl_f_305_group_needs_a_name"),
    (
        "vault_entry_groups",
        "cntrl_f_305_invites_are_added_and_removed",
    ),
    (
        "vault_entry_groups",
        "cntrl_f_305_tab_scrolls_to_the_buttons",
    ),
    (
        "vault_entry_parts",
        "cntrl_f_268_placeholder_hides_on_the_first_character",
    ),
    ("vault_entry_parts", "cntrl_f_268_error_line_moves_nothing"),
    ("vault_entry_parts", "cntrl_f_269_one_choice_by_mouse"),
    ("vault_entry_parts", "cntrl_f_269_choices_by_keyboard"),
    (
        "vault_entry_parts",
        "cntrl_f_269_switch_by_mouse_and_keyboard",
    ),
];
