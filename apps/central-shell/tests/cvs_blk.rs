//! Grouped central-shell integration harness (`cvs_blk`).
//! Each suite case runs in its own process so Slint's testing backend (one init
//! per process) works under the sprint-34 binary grouping.

#[path = "suite/_slint_backend_shim.rs"]
mod i_slint_backend_testing;

#[path = "suite/cvs_blk_010_001_object_editor_scroll_container.rs"]
mod cvs_blk_010_001_object_editor_scroll_container;
#[path = "suite/cvs_blk_110_201_editable_object_title.rs"]
mod cvs_blk_110_201_editable_object_title;
#[path = "suite/cvs_blk_110_202_object_icon_picker.rs"]
mod cvs_blk_110_202_object_icon_picker;
#[path = "suite/cvs_blk_110_203_type_badge_mutation.rs"]
mod cvs_blk_110_203_type_badge_mutation;
#[path = "suite/cvs_blk_110_301.rs"]
mod cvs_blk_110_301;
#[path = "suite/cvs_blk_110_302.rs"]
mod cvs_blk_110_302;
#[path = "suite/cvs_blk_120_101_properties_header.rs"]
mod cvs_blk_120_101_properties_header;
#[path = "suite/cvs_blk_120_201_inline_property_value.rs"]
mod cvs_blk_120_201_inline_property_value;
#[path = "suite/cvs_blk_120_202_add_property_popover.rs"]
mod cvs_blk_120_202_add_property_popover;
#[path = "suite/cvs_blk_420_101_status_value_picker.rs"]
mod cvs_blk_420_101_status_value_picker;
#[path = "suite/cvs_blk_010_001_layout_full_width_gutter.rs"]
mod cvs_blk_010_001_layout_full_width_gutter;
#[path = "suite/cvs_blk_120_401_property_privacy_lock.rs"]
mod cvs_blk_120_401_property_privacy_lock;
#[path = "suite/cvs_blk_140_003.rs"]
mod cvs_blk_140_003;
#[path = "suite/cvs_blk_140_006.rs"]
mod cvs_blk_140_006;
#[path = "suite/cvs_blk_140_101.rs"]
mod cvs_blk_140_101;
#[path = "suite/cvs_blk_140_201.rs"]
mod cvs_blk_140_201;
#[path = "suite/cvs_blk_140_task_basics.rs"]
mod cvs_blk_140_task_basics;
#[path = "suite/cvs_blk_150_101.rs"]
mod cvs_blk_150_101;
#[path = "suite/cvs_blk_150_201.rs"]
mod cvs_blk_150_201;
#[path = "suite/cvs_blk_160_101_version_history.rs"]
mod cvs_blk_160_101_version_history;
#[path = "suite/cvs_blk_210_301_enter_splits_or_inserts_block.rs"]
mod cvs_blk_210_301_enter_splits_or_inserts_block;
#[path = "suite/cvs_blk_210_302_backspace_merges_previous_block.rs"]
mod cvs_blk_210_302_backspace_merges_previous_block;
#[path = "suite/cvs_blk_210_304_reorder_block_down.rs"]
mod cvs_blk_210_304_reorder_block_down;
#[path = "suite/cvs_blk_210_305_delete_selected_block.rs"]
mod cvs_blk_210_305_delete_selected_block;
#[path = "suite/cvs_blk_210_306.rs"]
mod cvs_blk_210_306;
#[path = "suite/cvs_blk_210_307.rs"]
mod cvs_blk_210_307;
#[path = "suite/cvs_blk_210_310.rs"]
mod cvs_blk_210_310;
#[path = "suite/cvs_blk_220_201.rs"]
mod cvs_blk_220_201;
#[path = "suite/cvs_blk_220_202.rs"]
mod cvs_blk_220_202;
#[path = "suite/cvs_blk_230_201.rs"]
mod cvs_blk_230_201;
#[path = "suite/cvs_blk_230_202.rs"]
mod cvs_blk_230_202;
#[path = "suite/cvs_blk_230_203.rs"]
mod cvs_blk_230_203;
#[path = "suite/cvs_blk_240_101.rs"]
mod cvs_blk_240_101;
#[path = "suite/cvs_blk_240_201.rs"]
mod cvs_blk_240_201;
#[path = "suite/cvs_blk_240_202.rs"]
mod cvs_blk_240_202;
#[path = "suite/cvs_blk_240_203.rs"]
mod cvs_blk_240_203;
#[path = "suite/cvs_blk_240_204.rs"]
mod cvs_blk_240_204;
#[path = "suite/cvs_blk_260_201.rs"]
mod cvs_blk_260_201;
#[path = "suite/cvs_blk_400_201_create_types.rs"]
mod cvs_blk_400_201_create_types;
#[path = "suite/cvs_blk_400_201_new_object_dialog.rs"]
mod cvs_blk_400_201_new_object_dialog;
#[path = "suite/cvs_blk_400_301.rs"]
mod cvs_blk_400_301;
#[path = "suite/cvs_blk_400_302.rs"]
mod cvs_blk_400_302;
#[path = "suite/cvs_blk_410_208.rs"]
mod cvs_blk_410_208;
#[path = "suite/cvs_blk_object_page_anytype_layout.rs"]
mod cvs_blk_object_page_anytype_layout;
#[path = "suite/cvs_blk_select_value_popover.rs"]
mod cvs_blk_select_value_popover;
#[path = "suite/cvs_blk_sprint45.rs"]
mod cvs_blk_sprint45;
#[path = "suite/cvs_blk_sprint48.rs"]
mod cvs_blk_sprint48;
#[path = "suite/cvs_blk_sprint52.rs"]
mod cvs_blk_sprint52;
#[path = "suite/editor_layout_preview.rs"]
mod editor_layout_preview;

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
        ("cvs_blk_010_001_object_editor_scroll_container", "cvs_blk_010_001_object_editor_scroll_container") => cvs_blk_010_001_object_editor_scroll_container::cvs_blk_010_001_object_editor_scroll_container(),
        ("cvs_blk_110_201_editable_object_title", "cvs_blk_110_201_editable_object_title") => cvs_blk_110_201_editable_object_title::cvs_blk_110_201_editable_object_title(),
        ("cvs_blk_110_202_object_icon_picker", "cvs_blk_110_202_object_icon_picker") => cvs_blk_110_202_object_icon_picker::cvs_blk_110_202_object_icon_picker(),
        ("cvs_blk_110_203_type_badge_mutation", "cvs_blk_110_203_type_badge_mutation") => cvs_blk_110_203_type_badge_mutation::cvs_blk_110_203_type_badge_mutation(),
        ("cvs_blk_120_101_properties_header", "cvs_blk_120_101_properties_header") => cvs_blk_120_101_properties_header::cvs_blk_120_101_properties_header(),
        ("cvs_blk_120_201_inline_property_value", "cvs_blk_120_201_inline_property_value") => cvs_blk_120_201_inline_property_value::cvs_blk_120_201_inline_property_value(),
        ("cvs_blk_140_003", "cvs_blk_140_003_note_leads_with_title_then_body") => cvs_blk_140_003::cvs_blk_140_003_note_leads_with_title_then_body(),
        ("cvs_blk_140_task_basics", "cvs_blk_140_002_task_done_checkbox") => cvs_blk_140_task_basics::cvs_blk_140_002_task_done_checkbox(),
        ("cvs_blk_140_task_basics", "cvs_blk_140_005_due_date_calendar") => cvs_blk_140_task_basics::cvs_blk_140_005_due_date_calendar(),
        ("cvs_blk_140_006", "cvs_blk_140_006_done_tasks_struck_everywhere") => cvs_blk_140_006::cvs_blk_140_006_done_tasks_struck_everywhere(),
        ("cvs_blk_140_006", "cvs_qry_220_205_set_board_card_per_object") => cvs_blk_140_006::cvs_qry_220_205_set_board_card_per_object(),
        ("cvs_blk_120_202_add_property_popover", "cvs_blk_120_202_add_property_popover") => cvs_blk_120_202_add_property_popover::cvs_blk_120_202_add_property_popover(),
        ("cvs_blk_420_101_status_value_picker", "cvs_blk_420_101_status_value_picker_opens") => cvs_blk_420_101_status_value_picker::cvs_blk_420_101_status_value_picker_opens(),
        ("cvs_blk_010_001_layout_full_width_gutter", "cvs_blk_010_001_layout_full_width_gutter") => cvs_blk_010_001_layout_full_width_gutter::cvs_blk_010_001_layout_full_width_gutter(),
        ("cvs_blk_120_401_property_privacy_lock", "cvs_blk_120_401_property_privacy_lock") => cvs_blk_120_401_property_privacy_lock::cvs_blk_120_401_property_privacy_lock(),
        ("cvs_blk_140_101", "cvs_blk_140_101_open_object_shows_sync_state_and_time") => cvs_blk_140_101::cvs_blk_140_101_open_object_shows_sync_state_and_time(),
        ("cvs_blk_150_101", "cvs_blk_150_101_links_and_backlinks_panel") => cvs_blk_150_101::cvs_blk_150_101_links_and_backlinks_panel(),
        ("cvs_blk_150_201", "cvs_blk_150_201_link_without_block") => cvs_blk_150_201::cvs_blk_150_201_link_without_block(),
        ("cvs_blk_sprint48", "cvs_blk_220_301_toc_jumps_into_collapsed") => cvs_blk_sprint48::cvs_blk_220_301_toc_jumps_into_collapsed(),
        ("cvs_blk_sprint48", "cvs_blk_230_205_columns_round_trip") => cvs_blk_sprint48::cvs_blk_230_205_columns_round_trip(),
        ("cvs_blk_sprint48", "cvs_blk_230_206_paste_link_menu_remembers_choice") => cvs_blk_sprint48::cvs_blk_230_206_paste_link_menu_remembers_choice(),
        ("cvs_blk_sprint48", "cvs_blk_230_207_date_mention_opens_date_object") => cvs_blk_sprint48::cvs_blk_230_207_date_mention_opens_date_object(),
        ("cvs_blk_sprint48", "cvs_blk_230_208_table_multi_cell_actions") => cvs_blk_sprint48::cvs_blk_230_208_table_multi_cell_actions(),
        ("cvs_blk_sprint48", "cvs_blk_sprint48_gate_round_trip") => cvs_blk_sprint48::cvs_blk_sprint48_gate_round_trip(),
        ("cvs_blk_210_301_enter_splits_or_inserts_block", "cvs_blk_210_301_enter_splits_or_inserts_block") => cvs_blk_210_301_enter_splits_or_inserts_block::cvs_blk_210_301_enter_splits_or_inserts_block(),
        ("cvs_blk_210_302_backspace_merges_previous_block", "cvs_blk_210_302_backspace_merges_previous_block") => cvs_blk_210_302_backspace_merges_previous_block::cvs_blk_210_302_backspace_merges_previous_block(),
        ("cvs_blk_210_304_reorder_block_down", "cvs_blk_210_304_reorder_block_down") => cvs_blk_210_304_reorder_block_down::cvs_blk_210_304_reorder_block_down(),
        ("cvs_blk_210_305_delete_selected_block", "cvs_blk_210_305_delete_selected_block") => cvs_blk_210_305_delete_selected_block::cvs_blk_210_305_delete_selected_block(),
        ("cvs_blk_210_306", "cvs_blk_210_306") => cvs_blk_210_306::cvs_blk_210_306(),
        (
            "cvs_blk_210_307",
            "cvs_blk_210_307_drag_blocks_onto_another_object",
        ) => cvs_blk_210_307::cvs_blk_210_307_drag_blocks_onto_another_object(),
        ("cvs_blk_210_310", "cvs_blk_210_310") => cvs_blk_210_310::cvs_blk_210_310(),
        ("cvs_blk_220_201", "cvs_blk_220_201_inline_query_or_collection_block") => cvs_blk_220_201::cvs_blk_220_201_inline_query_or_collection_block(),
        ("cvs_blk_220_202", "cvs_blk_220_202_named_view_groups") => cvs_blk_220_202::cvs_blk_220_202_named_view_groups(),
        ("cvs_blk_140_201", "cvs_blk_140_201_time_is_set_and_kept_when_the_day_changes") => cvs_blk_140_201::cvs_blk_140_201_time_is_set_and_kept_when_the_day_changes(),
        ("cvs_blk_230_201", "cvs_blk_230_201") => cvs_blk_230_201::cvs_blk_230_201(),
        ("cvs_blk_230_202", "cvs_blk_230_202") => cvs_blk_230_202::cvs_blk_230_202(),
        ("cvs_blk_230_203", "cvs_blk_230_203") => cvs_blk_230_203::cvs_blk_230_203(),
        ("cvs_blk_240_101", "cvs_blk_240_101_file_list_for_the_open_object") => cvs_blk_240_101::cvs_blk_240_101_file_list_for_the_open_object(),
        ("cvs_blk_240_201", "cvs_blk_240_201_file_image_audio_video_pdf_link_or_embed") => cvs_blk_240_201::cvs_blk_240_201_file_image_audio_video_pdf_link_or_embed(),
        ("cvs_blk_240_202", "cvs_blk_240_202_bookmark_fetches_title_description_and_image") => cvs_blk_240_202::cvs_blk_240_202_bookmark_fetches_title_description_and_image(),
        ("cvs_blk_240_203", "cvs_blk_240_203_preview_states_and_retry") => cvs_blk_240_203::cvs_blk_240_203_preview_states_and_retry(),
        ("cvs_blk_240_204", "cvs_blk_240_204_offline_drag_paste_and_retry") => cvs_blk_240_204::cvs_blk_240_204_offline_drag_paste_and_retry(),
        ("cvs_blk_260_201", "cvs_blk_260_201_conversation_messages_authors_mark_read") => cvs_blk_260_201::cvs_blk_260_201_conversation_messages_authors_mark_read(),
        ("cvs_blk_sprint52", "cvs_blk_240_301_insert_file_creates_object_and_block") => cvs_blk_sprint52::cvs_blk_240_301_insert_file_creates_object_and_block(),
        ("cvs_blk_sprint52", "cvs_blk_240_302_reuse_existing_file_object") => cvs_blk_sprint52::cvs_blk_240_302_reuse_existing_file_object(),
        ("cvs_blk_sprint52", "cvs_blk_240_303_bookmark_preview_before_save") => cvs_blk_sprint52::cvs_blk_240_303_bookmark_preview_before_save(),
        ("cvs_blk_sprint52", "cvs_blk_220_203_inline_view_local_copy") => cvs_blk_sprint52::cvs_blk_220_203_inline_view_local_copy(),
        ("cvs_blk_sprint52", "cvs_blk_240_304_retry_failed_preview") => cvs_blk_sprint52::cvs_blk_240_304_retry_failed_preview(),
        ("cvs_blk_sprint45", "cvs_blk_180_201_slash_menu_filters_and_inserts") => cvs_blk_sprint45::cvs_blk_180_201_slash_menu_filters_and_inserts(),
        ("cvs_blk_sprint45", "cvs_blk_180_202_markdown_shortcuts") => cvs_blk_sprint45::cvs_blk_180_202_markdown_shortcuts(),
        ("cvs_blk_sprint45", "cvs_blk_180_203_block_menu_actions") => cvs_blk_sprint45::cvs_blk_180_203_block_menu_actions(),
        ("cvs_blk_sprint45", "cvs_blk_180_204_toolbar_applies_marks") => cvs_blk_sprint45::cvs_blk_180_204_toolbar_applies_marks(),
        ("cvs_blk_sprint45", "cvs_blk_180_301_keys_across_nested_lists") => cvs_blk_sprint45::cvs_blk_180_301_keys_across_nested_lists(),
        ("cvs_blk_sprint45", "cvs_blk_210_311_undo_and_redo") => cvs_blk_sprint45::cvs_blk_210_311_undo_and_redo(),
        ("cvs_blk_sprint45", "cvs_blk_210_312_indent_and_outdent_list_item") => cvs_blk_sprint45::cvs_blk_210_312_indent_and_outdent_list_item(),
        ("cvs_blk_sprint45", "cvs_blk_210_313_inline_marks_alignment_and_color") => cvs_blk_sprint45::cvs_blk_210_313_inline_marks_alignment_and_color(),
        ("cvs_blk_sprint45", "cvs_blk_210_314_drag_block_beside_and_into_column") => cvs_blk_sprint45::cvs_blk_210_314_drag_block_beside_and_into_column(),
        ("cvs_blk_sprint45", "cvs_blk_210_315_duplicate_selected_block") => cvs_blk_sprint45::cvs_blk_210_315_duplicate_selected_block(),
        ("cvs_blk_sprint45", "cvs_blk_210_316_paste_keeps_headings_lists_and_links") => cvs_blk_sprint45::cvs_blk_210_316_paste_keeps_headings_lists_and_links(),
        ("cvs_blk_sprint45", "cvs_blk_210_317_choose_code_block_language") => cvs_blk_sprint45::cvs_blk_210_317_choose_code_block_language(),
        ("cvs_blk_sprint45", "cvs_blk_210_318_third_level_heading_collapses_blocks") => cvs_blk_sprint45::cvs_blk_210_318_third_level_heading_collapses_blocks(),
        ("cvs_blk_sprint45", "cvs_blk_210_319") => cvs_blk_sprint45::cvs_blk_210_319(),
        ("cvs_blk_sprint45", "cvs_blk_210_320") => cvs_blk_sprint45::cvs_blk_210_320(),
        ("cvs_blk_sprint45", "cvs_blk_210_308") => cvs_blk_sprint45::cvs_blk_210_308(),
        ("cvs_blk_sprint45", "cvs_blk_210_309") => cvs_blk_sprint45::cvs_blk_210_309(),
        ("cvs_blk_sprint45", "cvs_blk_110_205_one_description_slot") => cvs_blk_sprint45::cvs_blk_110_205_one_description_slot(),
        ("cvs_blk_sprint45", "cvs_blk_170_101_find_and_replace") => cvs_blk_sprint45::cvs_blk_170_101_find_and_replace(),
        ("cvs_blk_sprint45", "cvs_blk_demo_document_not_installed") => cvs_blk_sprint45::cvs_blk_demo_document_not_installed(),
        ("cvs_blk_sprint45", "cvs_blk_sprint45_gate_concurrent_typing") => cvs_blk_sprint45::cvs_blk_sprint45_gate_concurrent_typing(),
        ("cvs_blk_110_301", "cvs_blk_110_301_description_on_user_vault") => {
            cvs_blk_110_301::cvs_blk_110_301_description_on_user_vault()
        }
        ("cvs_blk_110_302", "cvs_blk_110_302_cover_and_width_persist") => {
            cvs_blk_110_302::cvs_blk_110_302_cover_and_width_persist()
        }
        ("cvs_blk_400_201_new_object_dialog", "cvs_blk_400_201_new_object_dialog") => {
            cvs_blk_400_201_new_object_dialog::cvs_blk_400_201_new_object_dialog()
        }
        ("cvs_blk_400_301", "cvs_blk_400_301_locked_template_refuses_edits") => {
            cvs_blk_400_301::cvs_blk_400_301_locked_template_refuses_edits()
        }
        ("cvs_blk_400_302", "cvs_blk_400_302_switch_refused_after_edit") => {
            cvs_blk_400_302::cvs_blk_400_302_switch_refused_after_edit()
        }
        ("cvs_blk_410_208", "cvs_blk_410_208_export_object_as_markdown") => {
            cvs_blk_410_208::cvs_blk_410_208_export_object_as_markdown()
        }
        ("editor_layout_preview", "editor_layout_preview_inspector_and_blocks") => {
            editor_layout_preview::editor_layout_preview_inspector_and_blocks()
        }
        ("cvs_blk_select_value_popover", "select_value_popover_anytype_layout") => {
            cvs_blk_select_value_popover::select_value_popover_anytype_layout()
        }
        ("cvs_blk_160_101_version_history", "cvs_blk_160_101_version_history_panel") => {
            cvs_blk_160_101_version_history::cvs_blk_160_101_version_history_panel()
        }
        ("cvs_blk_160_101_version_history", "cvs_blk_160_201_restore_keeps_later_versions") => {
            cvs_blk_160_101_version_history::cvs_blk_160_201_restore_keeps_later_versions()
        }
        ("cvs_blk_object_page_anytype_layout", "cvs_blk_object_page_anytype_layout") => cvs_blk_object_page_anytype_layout::cvs_blk_object_page_anytype_layout(),
        other => panic!("unhandled test {other:?}"),
    }
}

const TESTS: &[(&str, &str)] = &[
    (
        "cvs_blk_select_value_popover",
        "select_value_popover_anytype_layout",
    ),
    (
        "cvs_blk_160_101_version_history",
        "cvs_blk_160_101_version_history_panel",
    ),
    (
        "cvs_blk_160_101_version_history",
        "cvs_blk_160_201_restore_keeps_later_versions",
    ),
    (
        "cvs_blk_object_page_anytype_layout",
        "cvs_blk_object_page_anytype_layout",
    ),
    (
        "editor_layout_preview",
        "editor_layout_preview_inspector_and_blocks",
    ),
    (
        "cvs_blk_010_001_object_editor_scroll_container",
        "cvs_blk_010_001_object_editor_scroll_container",
    ),
    (
        "cvs_blk_110_201_editable_object_title",
        "cvs_blk_110_201_editable_object_title",
    ),
    (
        "cvs_blk_110_202_object_icon_picker",
        "cvs_blk_110_202_object_icon_picker",
    ),
    (
        "cvs_blk_110_203_type_badge_mutation",
        "cvs_blk_110_203_type_badge_mutation",
    ),
    (
        "cvs_blk_110_301",
        "cvs_blk_110_301_description_on_user_vault",
    ),
    ("cvs_blk_110_302", "cvs_blk_110_302_cover_and_width_persist"),
    (
        "cvs_blk_400_201_new_object_dialog",
        "cvs_blk_400_201_new_object_dialog",
    ),
    (
        "cvs_blk_400_301",
        "cvs_blk_400_301_locked_template_refuses_edits",
    ),
    (
        "cvs_blk_400_302",
        "cvs_blk_400_302_switch_refused_after_edit",
    ),
    (
        "cvs_blk_120_101_properties_header",
        "cvs_blk_120_101_properties_header",
    ),
    (
        "cvs_blk_120_201_inline_property_value",
        "cvs_blk_120_201_inline_property_value",
    ),
    (
        "cvs_blk_140_003",
        "cvs_blk_140_003_note_leads_with_title_then_body",
    ),
    (
        "cvs_blk_140_task_basics",
        "cvs_blk_140_002_task_done_checkbox",
    ),
    (
        "cvs_blk_140_task_basics",
        "cvs_blk_140_005_due_date_calendar",
    ),
    (
        "cvs_blk_140_006",
        "cvs_blk_140_006_done_tasks_struck_everywhere",
    ),
    (
        "cvs_blk_140_006",
        "cvs_qry_220_205_set_board_card_per_object",
    ),
    (
        "cvs_blk_120_202_add_property_popover",
        "cvs_blk_120_202_add_property_popover",
    ),
    (
        "cvs_blk_420_101_status_value_picker",
        "cvs_blk_420_101_status_value_picker_opens",
    ),
    (
        "cvs_blk_010_001_layout_full_width_gutter",
        "cvs_blk_010_001_layout_full_width_gutter",
    ),
    (
        "cvs_blk_120_401_property_privacy_lock",
        "cvs_blk_120_401_property_privacy_lock",
    ),
    (
        "cvs_blk_140_101",
        "cvs_blk_140_101_open_object_shows_sync_state_and_time",
    ),
    (
        "cvs_blk_150_101",
        "cvs_blk_150_101_links_and_backlinks_panel",
    ),
    ("cvs_blk_150_201", "cvs_blk_150_201_link_without_block"),
    (
        "cvs_blk_sprint48",
        "cvs_blk_220_301_toc_jumps_into_collapsed",
    ),
    ("cvs_blk_sprint48", "cvs_blk_230_205_columns_round_trip"),
    (
        "cvs_blk_sprint48",
        "cvs_blk_230_206_paste_link_menu_remembers_choice",
    ),
    (
        "cvs_blk_sprint48",
        "cvs_blk_230_207_date_mention_opens_date_object",
    ),
    (
        "cvs_blk_sprint48",
        "cvs_blk_230_208_table_multi_cell_actions",
    ),
    ("cvs_blk_sprint48", "cvs_blk_sprint48_gate_round_trip"),
    (
        "cvs_blk_210_301_enter_splits_or_inserts_block",
        "cvs_blk_210_301_enter_splits_or_inserts_block",
    ),
    (
        "cvs_blk_210_302_backspace_merges_previous_block",
        "cvs_blk_210_302_backspace_merges_previous_block",
    ),
    (
        "cvs_blk_210_304_reorder_block_down",
        "cvs_blk_210_304_reorder_block_down",
    ),
    (
        "cvs_blk_210_305_delete_selected_block",
        "cvs_blk_210_305_delete_selected_block",
    ),
    ("cvs_blk_210_306", "cvs_blk_210_306"),
    (
        "cvs_blk_210_307",
        "cvs_blk_210_307_drag_blocks_onto_another_object",
    ),
    ("cvs_blk_210_310", "cvs_blk_210_310"),
    (
        "cvs_blk_220_201",
        "cvs_blk_220_201_inline_query_or_collection_block",
    ),
    ("cvs_blk_220_202", "cvs_blk_220_202_named_view_groups"),
    (
        "cvs_blk_140_201",
        "cvs_blk_140_201_time_is_set_and_kept_when_the_day_changes",
    ),
    ("cvs_blk_230_201", "cvs_blk_230_201"),
    ("cvs_blk_230_202", "cvs_blk_230_202"),
    ("cvs_blk_230_203", "cvs_blk_230_203"),
    (
        "cvs_blk_240_101",
        "cvs_blk_240_101_file_list_for_the_open_object",
    ),
    (
        "cvs_blk_240_201",
        "cvs_blk_240_201_file_image_audio_video_pdf_link_or_embed",
    ),
    (
        "cvs_blk_240_202",
        "cvs_blk_240_202_bookmark_fetches_title_description_and_image",
    ),
    (
        "cvs_blk_240_203",
        "cvs_blk_240_203_preview_states_and_retry",
    ),
    (
        "cvs_blk_240_204",
        "cvs_blk_240_204_offline_drag_paste_and_retry",
    ),
    (
        "cvs_blk_260_201",
        "cvs_blk_260_201_conversation_messages_authors_mark_read",
    ),
    (
        "cvs_blk_sprint52",
        "cvs_blk_240_301_insert_file_creates_object_and_block",
    ),
    (
        "cvs_blk_sprint52",
        "cvs_blk_240_302_reuse_existing_file_object",
    ),
    (
        "cvs_blk_sprint52",
        "cvs_blk_240_303_bookmark_preview_before_save",
    ),
    ("cvs_blk_sprint52", "cvs_blk_220_203_inline_view_local_copy"),
    ("cvs_blk_sprint52", "cvs_blk_240_304_retry_failed_preview"),
    (
        "cvs_blk_sprint45",
        "cvs_blk_180_201_slash_menu_filters_and_inserts",
    ),
    ("cvs_blk_sprint45", "cvs_blk_180_202_markdown_shortcuts"),
    ("cvs_blk_sprint45", "cvs_blk_180_203_block_menu_actions"),
    ("cvs_blk_sprint45", "cvs_blk_180_204_toolbar_applies_marks"),
    (
        "cvs_blk_sprint45",
        "cvs_blk_180_301_keys_across_nested_lists",
    ),
    ("cvs_blk_sprint45", "cvs_blk_210_311_undo_and_redo"),
    (
        "cvs_blk_sprint45",
        "cvs_blk_210_312_indent_and_outdent_list_item",
    ),
    (
        "cvs_blk_sprint45",
        "cvs_blk_210_313_inline_marks_alignment_and_color",
    ),
    (
        "cvs_blk_sprint45",
        "cvs_blk_210_314_drag_block_beside_and_into_column",
    ),
    (
        "cvs_blk_sprint45",
        "cvs_blk_210_315_duplicate_selected_block",
    ),
    (
        "cvs_blk_sprint45",
        "cvs_blk_210_316_paste_keeps_headings_lists_and_links",
    ),
    (
        "cvs_blk_sprint45",
        "cvs_blk_210_317_choose_code_block_language",
    ),
    (
        "cvs_blk_sprint45",
        "cvs_blk_210_318_third_level_heading_collapses_blocks",
    ),
    ("cvs_blk_sprint45", "cvs_blk_210_319"),
    ("cvs_blk_sprint45", "cvs_blk_210_320"),
    ("cvs_blk_sprint45", "cvs_blk_210_308"),
    ("cvs_blk_sprint45", "cvs_blk_210_309"),
    ("cvs_blk_sprint45", "cvs_blk_110_205_one_description_slot"),
    ("cvs_blk_sprint45", "cvs_blk_170_101_find_and_replace"),
    ("cvs_blk_sprint45", "cvs_blk_demo_document_not_installed"),
    (
        "cvs_blk_sprint45",
        "cvs_blk_sprint45_gate_concurrent_typing",
    ),
    (
        "cvs_blk_410_208",
        "cvs_blk_410_208_export_object_as_markdown",
    ),
];
