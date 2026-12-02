//! Grouped central-shell integration harness (`sprints`).
//! Each suite case runs in its own process so Slint's testing backend (one init
//! per process) works under the sprint-34 binary grouping.

#[path = "suite/_slint_backend_shim.rs"]
mod i_slint_backend_testing;

#[path = "suite/sprint15_object_chrome.rs"]
mod sprint15_object_chrome;
#[path = "suite/sprint25.rs"]
mod sprint25;
#[path = "suite/sprint26_writing.rs"]
mod sprint26_writing;
#[path = "suite/sprint27_media.rs"]
mod sprint27_media;
#[path = "suite/sprint29.rs"]
mod sprint29;
#[path = "suite/sprint30.rs"]
mod sprint30;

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
        ("sprint25", "shl_set_220_202_show_recovery_phrase_and_restore") => {
            sprint25::shl_set_220_202_show_recovery_phrase_and_restore()
        }
        ("sprint25", "shl_set_220_203_switch_vault_account") => {
            sprint25::shl_set_220_203_switch_vault_account()
        }
        ("sprint25", "cvs_shr_220_101_member_card_distinct_identity") => {
            sprint25::cvs_shr_220_101_member_card_distinct_identity()
        }
        ("sprint25", "shl_set_240_101_device_list_presence") => {
            sprint25::shl_set_240_101_device_list_presence()
        }
        ("sprint25", "shl_set_240_201_rename_or_remove_device") => {
            sprint25::shl_set_240_201_rename_or_remove_device()
        }
        ("sprint25", "shl_set_250_201_advertise_or_stay_quiet") => {
            sprint25::shl_set_250_201_advertise_or_stay_quiet()
        }
        ("sprint25", "shl_set_260_101_help_shortcuts_and_commands") => {
            sprint25::shl_set_260_101_help_shortcuts_and_commands()
        }
        ("sprint25", "cvs_blk_260_101_unread_divider_moves_forward") => {
            sprint25::cvs_blk_260_101_unread_divider_moves_forward()
        }
        ("sprint25", "cvs_blk_260_202_reactions_and_author_badge") => {
            sprint25::cvs_blk_260_202_reactions_and_author_badge()
        }
        ("sprint25", "cvs_blk_260_203_reply_edit_delete_own_message") => {
            sprint25::cvs_blk_260_203_reply_edit_delete_own_message()
        }
        ("sprint25", "cvs_blk_260_204_mentions_filter_reply") => {
            sprint25::cvs_blk_260_204_mentions_filter_reply()
        }
        ("sprint25", "cvs_blk_260_205_attach_file_or_object_link") => {
            sprint25::cvs_blk_260_205_attach_file_or_object_link()
        }
        ("sprint25", "cvs_blk_260_102_search_conversation_space_or_all") => {
            sprint25::cvs_blk_260_102_search_conversation_space_or_all()
        }
        ("sprint25", "cvs_blk_260_206_action_line") => sprint25::cvs_blk_260_206_action_line(),
        ("sprint25", "cvs_blk_260_401_notice_level") => sprint25::cvs_blk_260_401_notice_level(),
        ("sprint25", "cvs_blk_260_402_two_person_ucan_note") => {
            sprint25::cvs_blk_260_402_two_person_ucan_note()
        }
        ("sprint25", "cvs_blk_260_403_watched_words_on_device") => {
            sprint25::cvs_blk_260_403_watched_words_on_device()
        }
        ("sprint25", "cvs_blk_270_101_meeting_surfaces") => {
            sprint25::cvs_blk_270_101_meeting_surfaces()
        }
        ("sprint25", "cvs_shr_230_201_incoming_conversation_decline") => {
            sprint25::cvs_shr_230_201_incoming_conversation_decline()
        }
        ("sprint25", "agt_cmd_210_204_choose_scheduled_device") => {
            sprint25::agt_cmd_210_204_choose_scheduled_device()
        }
        ("sprint25", "agt_cmd_210_205_effect_trace_replay") => {
            sprint25::agt_cmd_210_205_effect_trace_replay()
        }
        ("sprint25", "agt_cmd_210_206_background_memory") => {
            sprint25::agt_cmd_210_206_background_memory()
        }
        ("sprint25", "agt_cmd_220_201_schedules_are_objects") => {
            sprint25::agt_cmd_220_201_schedules_are_objects()
        }
        ("sprint25", "agt_cmd_220_202_agent_programs_apply_while_open") => {
            sprint25::agt_cmd_220_202_agent_programs_apply_while_open()
        }
        ("sprint25", "agt_obj_110_405_credentials_stay_on_host") => {
            sprint25::agt_obj_110_405_credentials_stay_on_host()
        }
        ("sprint26_writing", "cvs_blk_210_101") => sprint26_writing::cvs_blk_210_101(),
        ("sprint26_writing", "cvs_blk_210_307") => sprint26_writing::cvs_blk_210_307(),
        ("sprint26_writing", "cvs_blk_210_308") => sprint26_writing::cvs_blk_210_308(),
        ("sprint26_writing", "cvs_blk_210_309") => sprint26_writing::cvs_blk_210_309(),
        ("sprint26_writing", "cvs_blk_210_319") => sprint26_writing::cvs_blk_210_319(),
        ("sprint26_writing", "cvs_blk_210_320") => sprint26_writing::cvs_blk_210_320(),
        ("sprint26_writing", "cvs_blk_170_102") => sprint26_writing::cvs_blk_170_102(),
        ("sprint26_writing", "sprint26_nested_callout_and_toggle") => {
            sprint26_writing::sprint26_nested_callout_and_toggle()
        }
        ("sprint26_writing", "sprint26_paste_link_choice_surface") => {
            sprint26_writing::sprint26_paste_link_choice_surface()
        }
        ("sprint26_writing", "sprint26_synced_block_surface") => {
            sprint26_writing::sprint26_synced_block_surface()
        }
        ("sprint26_writing", "sprint26_table_multi_cell_surface") => {
            sprint26_writing::sprint26_table_multi_cell_surface()
        }
        ("sprint26_writing", "cvs_blk_230_209") => sprint26_writing::cvs_blk_230_209(),
        ("sprint26_writing", "cvs_blk_230_101") => sprint26_writing::cvs_blk_230_101(),
        ("sprint26_writing", "cvs_blk_230_401") => sprint26_writing::cvs_blk_230_401(),
        ("sprint26_writing", "cvs_blk_010_101") => sprint26_writing::cvs_blk_010_101(),
        ("sprint26_writing", "sprint26_inline_query_local_views_surface") => {
            sprint26_writing::sprint26_inline_query_local_views_surface()
        }
        ("sprint26_writing", "cvs_scm_220_205") => sprint26_writing::cvs_scm_220_205(),
        ("sprint26_writing", "cvs_scm_400_102") => sprint26_writing::cvs_scm_400_102(),
        ("sprint27_media", "cvs_blk_240_205") => sprint27_media::cvs_blk_240_205(),
        ("sprint27_media", "cvs_blk_240_206") => sprint27_media::cvs_blk_240_206(),
        ("sprint27_media", "cvs_blk_240_207") => sprint27_media::cvs_blk_240_207(),
        ("sprint27_media", "cvs_blk_240_208") => sprint27_media::cvs_blk_240_208(),
        ("sprint27_media", "cvs_blk_240_209") => sprint27_media::cvs_blk_240_209(),
        ("sprint27_media", "cvs_blk_240_210") => sprint27_media::cvs_blk_240_210(),
        ("sprint27_media", "cvs_blk_280_201") => sprint27_media::cvs_blk_280_201(),
        ("sprint27_media", "cvs_blk_280_202") => sprint27_media::cvs_blk_280_202(),
        ("sprint27_media", "cvs_qry_300_101") => sprint27_media::cvs_qry_300_101(),
        ("sprint27_media", "sprint27_legacy_quick_capture_demo") => {
            sprint27_media::sprint27_legacy_quick_capture_demo()
        }
        ("sprint27_media", "shl_top_160_201") => sprint27_media::shl_top_160_201(),
        ("sprint27_media", "shl_hst_050_201") => sprint27_media::shl_hst_050_201(),
        ("sprint27_media", "shl_hst_050_202_and") => sprint27_media::shl_hst_050_202_and(),
        ("sprint29", "shl_hst_010_004") => sprint29::shl_hst_010_004(),
        ("sprint29", "shl_hst_040_201") => sprint29::shl_hst_040_201(),
        ("sprint29", "shl_hst_040_202") => sprint29::shl_hst_040_202(),
        ("sprint29", "shl_hst_040_203") => sprint29::shl_hst_040_203(),
        ("sprint29", "shl_hst_060_001") => sprint29::shl_hst_060_001(),
        ("sprint29", "shl_chn_210_202") => sprint29::shl_chn_210_202(),
        ("sprint29", "shl_chn_240_101") => sprint29::shl_chn_240_101(),
        ("sprint29", "shl_chn_250_101") => sprint29::shl_chn_250_101(),
        ("sprint29", "shl_chn_410_203") => sprint29::shl_chn_410_203(),
        ("sprint29", "sprint29_legacy_empty_sections_demo") => {
            sprint29::sprint29_legacy_empty_sections_demo()
        }
        ("sprint29", "shl_spc_230_104") => sprint29::shl_spc_230_104(),
        ("sprint29", "shl_spc_240_205") => sprint29::shl_spc_240_205(),
        ("sprint29", "sprint29_legacy_widget_from_object_demo") => {
            sprint29::sprint29_legacy_widget_from_object_demo()
        }
        ("sprint29", "sprint29_legacy_widget_layout_demo") => {
            sprint29::sprint29_legacy_widget_layout_demo()
        }
        ("sprint29", "shl_spc_250_206") => sprint29::shl_spc_250_206(),
        ("sprint29", "shl_spc_260_101") => sprint29::shl_spc_260_101(),
        ("sprint29", "shl_spc_260_202") => sprint29::shl_spc_260_202(),
        ("sprint29", "shl_spc_270_101") => sprint29::shl_spc_270_101(),
        ("sprint29", "cvs_blk_260_207") => sprint29::cvs_blk_260_207(),
        ("sprint29", "cvs_blk_290_201") => sprint29::cvs_blk_290_201(),
        ("sprint30", "shl_set_210_203_editor_font_size_justification") => {
            sprint30::shl_set_210_203_editor_font_size_justification()
        }
        ("sprint30", "shl_set_210_204_typed_as_typed_switch") => {
            sprint30::shl_set_210_204_typed_as_typed_switch()
        }
        ("sprint30", "shl_set_210_205_sidebar_auto_hide") => {
            sprint30::shl_set_210_205_sidebar_auto_hide()
        }
        ("sprint30", "shl_set_210_206_date_format_and_week_start") => {
            sprint30::shl_set_210_206_date_format_and_week_start()
        }
        ("sprint30", "shl_set_220_204_display_name_and_picture") => {
            sprint30::shl_set_220_204_display_name_and_picture()
        }
        ("sprint30", "shl_set_240_102_storage_per_space_with_warning") => {
            sprint30::shl_set_240_102_storage_per_space_with_warning()
        }
        ("sprint30", "shl_set_240_202_vault_folder_picker_after_exists") => {
            sprint30::shl_set_240_202_vault_folder_picker_after_exists()
        }
        ("sprint30", "shl_set_240_203_local_only_confirmation") => {
            sprint30::shl_set_240_203_local_only_confirmation()
        }
        ("sprint30", "shl_set_250_202_numeric_pin_in_os_key_store") => {
            sprint30::shl_set_250_202_numeric_pin_in_os_key_store()
        }
        ("sprint30", "shl_set_270_201_update_notice_download_before_unlock") => {
            sprint30::shl_set_270_201_update_notice_download_before_unlock()
        }
        ("sprint30", "shl_set_800_301_custom_shortcuts_conflict_system_fixed") => {
            sprint30::shl_set_800_301_custom_shortcuts_conflict_system_fixed()
        }
        ("sprint30", "shl_set_500_801_reduce_motion_text_scale_contrast") => {
            sprint30::shl_set_500_801_reduce_motion_text_scale_contrast()
        }
        ("sprint30", "shl_set_800_801_rtl_interface_language") => {
            sprint30::shl_set_800_801_rtl_interface_language()
        }
        ("sprint30", "shl_top_120_105_fuller_search_partial_non_latin_filters") => {
            sprint30::shl_top_120_105_fuller_search_partial_non_latin_filters()
        }
        ("sprint30", "shl_set_230_202_local_key_shell_actions_in_granted_spaces") => {
            sprint30::shl_set_230_202_local_key_shell_actions_in_granted_spaces()
        }
        other => panic!("unhandled test {other:?}"),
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
    (
        "sprint25",
        "shl_set_220_202_show_recovery_phrase_and_restore",
    ),
    ("sprint25", "shl_set_220_203_switch_vault_account"),
    ("sprint25", "cvs_shr_220_101_member_card_distinct_identity"),
    ("sprint25", "shl_set_240_101_device_list_presence"),
    ("sprint25", "shl_set_240_201_rename_or_remove_device"),
    ("sprint25", "shl_set_250_201_advertise_or_stay_quiet"),
    ("sprint25", "shl_set_260_101_help_shortcuts_and_commands"),
    ("sprint25", "cvs_blk_260_101_unread_divider_moves_forward"),
    ("sprint25", "cvs_blk_260_202_reactions_and_author_badge"),
    ("sprint25", "cvs_blk_260_203_reply_edit_delete_own_message"),
    ("sprint25", "cvs_blk_260_204_mentions_filter_reply"),
    ("sprint25", "cvs_blk_260_205_attach_file_or_object_link"),
    (
        "sprint25",
        "cvs_blk_260_102_search_conversation_space_or_all",
    ),
    ("sprint25", "cvs_blk_260_206_action_line"),
    ("sprint25", "cvs_blk_260_401_notice_level"),
    ("sprint25", "cvs_blk_260_402_two_person_ucan_note"),
    ("sprint25", "cvs_blk_260_403_watched_words_on_device"),
    ("sprint25", "cvs_blk_270_101_meeting_surfaces"),
    ("sprint25", "cvs_shr_230_201_incoming_conversation_decline"),
    ("sprint25", "agt_cmd_210_204_choose_scheduled_device"),
    ("sprint25", "agt_cmd_210_205_effect_trace_replay"),
    ("sprint25", "agt_cmd_210_206_background_memory"),
    ("sprint25", "agt_cmd_220_201_schedules_are_objects"),
    (
        "sprint25",
        "agt_cmd_220_202_agent_programs_apply_while_open",
    ),
    ("sprint25", "agt_obj_110_405_credentials_stay_on_host"),
    ("sprint26_writing", "cvs_blk_210_101"),
    ("sprint26_writing", "cvs_blk_210_307"),
    ("sprint26_writing", "cvs_blk_210_308"),
    ("sprint26_writing", "cvs_blk_210_309"),
    ("sprint26_writing", "cvs_blk_210_319"),
    ("sprint26_writing", "cvs_blk_210_320"),
    ("sprint26_writing", "cvs_blk_170_102"),
    ("sprint26_writing", "sprint26_nested_callout_and_toggle"),
    ("sprint26_writing", "sprint26_paste_link_choice_surface"),
    ("sprint26_writing", "sprint26_synced_block_surface"),
    ("sprint26_writing", "sprint26_table_multi_cell_surface"),
    ("sprint26_writing", "cvs_blk_230_209"),
    ("sprint26_writing", "cvs_blk_230_101"),
    ("sprint26_writing", "cvs_blk_230_401"),
    ("sprint26_writing", "cvs_blk_010_101"),
    (
        "sprint26_writing",
        "sprint26_inline_query_local_views_surface",
    ),
    ("sprint26_writing", "cvs_scm_220_205"),
    ("sprint26_writing", "cvs_scm_400_102"),
    ("sprint27_media", "cvs_blk_240_205"),
    ("sprint27_media", "cvs_blk_240_206"),
    ("sprint27_media", "cvs_blk_240_207"),
    ("sprint27_media", "cvs_blk_240_208"),
    ("sprint27_media", "cvs_blk_240_209"),
    ("sprint27_media", "cvs_blk_240_210"),
    ("sprint27_media", "cvs_blk_280_201"),
    ("sprint27_media", "cvs_blk_280_202"),
    ("sprint27_media", "cvs_qry_300_101"),
    ("sprint27_media", "sprint27_legacy_quick_capture_demo"),
    ("sprint27_media", "shl_top_160_201"),
    ("sprint27_media", "shl_hst_050_201"),
    ("sprint27_media", "shl_hst_050_202_and"),
    ("sprint29", "shl_hst_010_004"),
    ("sprint29", "shl_hst_040_201"),
    ("sprint29", "shl_hst_040_202"),
    ("sprint29", "shl_hst_040_203"),
    ("sprint29", "shl_hst_060_001"),
    ("sprint29", "shl_chn_210_202"),
    ("sprint29", "shl_chn_240_101"),
    ("sprint29", "shl_chn_250_101"),
    ("sprint29", "shl_chn_410_203"),
    ("sprint29", "sprint29_legacy_empty_sections_demo"),
    ("sprint29", "shl_spc_230_104"),
    ("sprint29", "shl_spc_240_205"),
    ("sprint29", "sprint29_legacy_widget_from_object_demo"),
    ("sprint29", "sprint29_legacy_widget_layout_demo"),
    ("sprint29", "shl_spc_250_206"),
    ("sprint29", "shl_spc_260_101"),
    ("sprint29", "shl_spc_260_202"),
    ("sprint29", "shl_spc_270_101"),
    ("sprint29", "cvs_blk_260_207"),
    ("sprint29", "cvs_blk_290_201"),
    ("sprint30", "shl_set_210_203_editor_font_size_justification"),
    ("sprint30", "shl_set_210_204_typed_as_typed_switch"),
    ("sprint30", "shl_set_210_205_sidebar_auto_hide"),
    ("sprint30", "shl_set_210_206_date_format_and_week_start"),
    ("sprint30", "shl_set_220_204_display_name_and_picture"),
    ("sprint30", "shl_set_240_102_storage_per_space_with_warning"),
    (
        "sprint30",
        "shl_set_240_202_vault_folder_picker_after_exists",
    ),
    ("sprint30", "shl_set_240_203_local_only_confirmation"),
    ("sprint30", "shl_set_250_202_numeric_pin_in_os_key_store"),
    (
        "sprint30",
        "shl_set_270_201_update_notice_download_before_unlock",
    ),
    (
        "sprint30",
        "shl_set_800_301_custom_shortcuts_conflict_system_fixed",
    ),
    (
        "sprint30",
        "shl_set_500_801_reduce_motion_text_scale_contrast",
    ),
    ("sprint30", "shl_set_800_801_rtl_interface_language"),
    (
        "sprint30",
        "shl_top_120_105_fuller_search_partial_non_latin_filters",
    ),
    (
        "sprint30",
        "shl_set_230_202_local_key_shell_actions_in_granted_spaces",
    ),
];
