//! Grouped central-shell integration harness (`cvs_qry`).
//! Each suite case runs in its own process so Slint's testing backend (one init
//! per process) works under the sprint-34 binary grouping.

#[path = "suite/_slint_backend_shim.rs"]
mod i_slint_backend_testing;

#[path = "suite/cvs_qry_010_001.rs"]
mod cvs_qry_010_001;
#[path = "suite/cvs_qry_010_201.rs"]
mod cvs_qry_010_201;
#[path = "suite/cvs_qry_010_202.rs"]
mod cvs_qry_010_202;
#[path = "suite/cvs_qry_010_203.rs"]
mod cvs_qry_010_203;
#[path = "suite/cvs_qry_110_201.rs"]
mod cvs_qry_110_201;
#[path = "suite/cvs_qry_110_202.rs"]
mod cvs_qry_110_202;
#[path = "suite/cvs_qry_110_203.rs"]
mod cvs_qry_110_203;
#[path = "suite/cvs_qry_110_204.rs"]
mod cvs_qry_110_204;
#[path = "suite/cvs_qry_110_205.rs"]
mod cvs_qry_110_205;
#[path = "suite/cvs_qry_110_206.rs"]
mod cvs_qry_110_206;
#[path = "suite/cvs_qry_120_201.rs"]
mod cvs_qry_120_201;
#[path = "suite/cvs_qry_120_202.rs"]
mod cvs_qry_120_202;
#[path = "suite/cvs_qry_120_203.rs"]
mod cvs_qry_120_203;
#[path = "suite/cvs_qry_130_101.rs"]
mod cvs_qry_130_101;
#[path = "suite/cvs_qry_210_105.rs"]
mod cvs_qry_210_105;
#[path = "suite/cvs_qry_210_106.rs"]
mod cvs_qry_210_106;
#[path = "suite/cvs_qry_210_201.rs"]
mod cvs_qry_210_201;
#[path = "suite/cvs_qry_210_202.rs"]
mod cvs_qry_210_202;
#[path = "suite/cvs_qry_210_203.rs"]
mod cvs_qry_210_203;
#[path = "suite/cvs_qry_210_204.rs"]
mod cvs_qry_210_204;
#[path = "suite/cvs_qry_210_205.rs"]
mod cvs_qry_210_205;
#[path = "suite/cvs_qry_220_201.rs"]
mod cvs_qry_220_201;
#[path = "suite/cvs_qry_220_202.rs"]
mod cvs_qry_220_202;
#[path = "suite/cvs_qry_220_203.rs"]
mod cvs_qry_220_203;
#[path = "suite/cvs_qry_220_204.rs"]
mod cvs_qry_220_204;
#[path = "suite/cvs_qry_220_301.rs"]
mod cvs_qry_220_301;
#[path = "suite/cvs_qry_230_101.rs"]
mod cvs_qry_230_101;
#[path = "suite/cvs_qry_230_102.rs"]
mod cvs_qry_230_102;
#[path = "suite/cvs_qry_230_201.rs"]
mod cvs_qry_230_201;
#[path = "suite/cvs_qry_230_202.rs"]
mod cvs_qry_230_202;
#[path = "suite/cvs_qry_230_301.rs"]
mod cvs_qry_230_301;
#[path = "suite/cvs_qry_230_302.rs"]
mod cvs_qry_230_302;
#[path = "suite/cvs_qry_230_901.rs"]
mod cvs_qry_230_901;
#[path = "suite/cvs_qry_240_101.rs"]
mod cvs_qry_240_101;
#[path = "suite/cvs_qry_240_102.rs"]
mod cvs_qry_240_102;
#[path = "suite/cvs_qry_240_103.rs"]
mod cvs_qry_240_103;
#[path = "suite/cvs_qry_240_104.rs"]
mod cvs_qry_240_104;
#[path = "suite/cvs_qry_240_301.rs"]
mod cvs_qry_240_301;
#[path = "suite/cvs_qry_250_101.rs"]
mod cvs_qry_250_101;
#[path = "suite/cvs_qry_250_103.rs"]
mod cvs_qry_250_103;
#[path = "suite/cvs_qry_250_202.rs"]
mod cvs_qry_250_202;
#[path = "suite/cvs_qry_250_203.rs"]
mod cvs_qry_250_203;
#[path = "suite/cvs_qry_250_204.rs"]
mod cvs_qry_250_204;
#[path = "suite/cvs_qry_250_205.rs"]
mod cvs_qry_250_205;
#[path = "suite/cvs_qry_250_206.rs"]
mod cvs_qry_250_206;
#[path = "suite/cvs_qry_250_301.rs"]
mod cvs_qry_250_301;
#[path = "suite/cvs_qry_260_102.rs"]
mod cvs_qry_260_102;
#[path = "suite/cvs_qry_260_201.rs"]
mod cvs_qry_260_201;
#[path = "suite/cvs_qry_260_202.rs"]
mod cvs_qry_260_202;
#[path = "suite/cvs_qry_260_203.rs"]
mod cvs_qry_260_203;
#[path = "suite/cvs_qry_260_204.rs"]
mod cvs_qry_260_204;
#[path = "suite/cvs_qry_260_301.rs"]
mod cvs_qry_260_301;
#[path = "suite/cvs_qry_260_302.rs"]
mod cvs_qry_260_302;
#[path = "suite/cvs_qry_270_101.rs"]
mod cvs_qry_270_101;
#[path = "suite/cvs_qry_270_201.rs"]
mod cvs_qry_270_201;
#[path = "suite/cvs_qry_270_202.rs"]
mod cvs_qry_270_202;
#[path = "suite/cvs_qry_280_101.rs"]
mod cvs_qry_280_101;
#[path = "suite/cvs_qry_280_201.rs"]
mod cvs_qry_280_201;
#[path = "suite/cvs_qry_280_202.rs"]
mod cvs_qry_280_202;
#[path = "suite/cvs_qry_280_203.rs"]
mod cvs_qry_280_203;
#[path = "suite/cvs_qry_280_204.rs"]
mod cvs_qry_280_204;
#[path = "suite/cvs_qry_280_301.rs"]
mod cvs_qry_280_301;
#[path = "suite/cvs_qry_290_101.rs"]
mod cvs_qry_290_101;
#[path = "suite/cvs_qry_290_102.rs"]
mod cvs_qry_290_102;
#[path = "suite/cvs_qry_290_202.rs"]
mod cvs_qry_290_202;
#[path = "suite/cvs_qry_290_301.rs"]
mod cvs_qry_290_301;
#[path = "suite/cvs_qry_290_302.rs"]
mod cvs_qry_290_302;
#[path = "suite/cvs_qry_290_901.rs"]
mod cvs_qry_290_901;
#[path = "suite/cvs_qry_310_101.rs"]
mod cvs_qry_310_101;
#[path = "suite/cvs_qry_320_201.rs"]
mod cvs_qry_320_201;
#[path = "suite/cvs_qry_410_101.rs"]
mod cvs_qry_410_101;
#[path = "suite/cvs_qry_420_001.rs"]
mod cvs_qry_420_001;
#[path = "suite/cvs_qry_910_001.rs"]
mod cvs_qry_910_001;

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
        ("cvs_qry_010_001", "cvs_qry_010_001_anytype_view_bar_layout") => cvs_qry_010_001::cvs_qry_010_001_anytype_view_bar_layout(),
        ("cvs_qry_010_201", "cvs_qry_010_201_new_view_button") => cvs_qry_010_201::cvs_qry_010_201_new_view_button(),
        ("cvs_qry_010_202", "cvs_qry_010_202_row_uses_view_default_type_and_template") => cvs_qry_010_202::cvs_qry_010_202_row_uses_view_default_type_and_template(),
        ("cvs_qry_010_203", "cvs_qry_010_203_new_view_copies_filters_sorts_and_columns") => cvs_qry_010_203::cvs_qry_010_203_new_view_copies_filters_sorts_and_columns(),
        ("cvs_qry_110_201", "cvs_qry_110_201_status_filter_bar") => cvs_qry_110_201::cvs_qry_110_201_status_filter_bar(),
        ("cvs_qry_110_202", "cvs_qry_110_202_sort_toggle") => cvs_qry_110_202::cvs_qry_110_202_sort_toggle(),
        ("cvs_qry_110_203", "cvs_qry_110_203_group_by_control") => cvs_qry_110_203::cvs_qry_110_203_group_by_control(),
        ("cvs_qry_120_201", "cvs_qry_120_201_two_sorts_order_the_grid") => cvs_qry_120_201::cvs_qry_120_201_two_sorts_order_the_grid(),
        ("cvs_qry_120_202", "cvs_qry_120_202_view_tab_rename_duplicate_delete_reorder") => cvs_qry_120_202::cvs_qry_120_202_view_tab_rename_duplicate_delete_reorder(),
        ("cvs_qry_120_203", "cvs_qry_120_203_layout_chooser_lists_six_layouts") => cvs_qry_120_203::cvs_qry_120_203_layout_chooser_lists_six_layouts(),
        ("cvs_qry_130_101", "cvs_qry_130_101_filter_chips_and_clear") => cvs_qry_130_101::cvs_qry_130_101_filter_chips_and_clear(),
        ("cvs_qry_210_106", "cvs_qry_210_106_extra_summaries") => cvs_qry_210_106::cvs_qry_210_106_extra_summaries(),
        ("cvs_qry_910_001", "cvs_qry_910_001_empty_state_creates_a_row") => cvs_qry_910_001::cvs_qry_910_001_empty_state_creates_a_row(),
        ("cvs_qry_110_204", "cvs_qry_110_204_filter_builder") => cvs_qry_110_204::cvs_qry_110_204_filter_builder(),
        ("cvs_qry_110_205", "cvs_qry_110_205_group_date_by_day_week_month_year") => cvs_qry_110_205::cvs_qry_110_205_group_date_by_day_week_month_year(),
        ("cvs_qry_110_206", "cvs_qry_110_206_search_inside_view_matches_titles_and_body") => cvs_qry_110_206::cvs_qry_110_206_search_inside_view_matches_titles_and_body(),
        ("cvs_qry_210_105", "cvs_qry_210_105_column_summaries") => cvs_qry_210_105::cvs_qry_210_105_column_summaries(),
        ("cvs_qry_210_201", "cvs_qry_210_201_table_grid") => cvs_qry_210_201::cvs_qry_210_201_table_grid(),
        ("cvs_qry_210_202", "cvs_qry_210_202_inline_title_edit") => cvs_qry_210_202::cvs_qry_210_202_inline_title_edit(),
        ("cvs_qry_210_203", "cvs_qry_210_203_table_columns") => cvs_qry_210_203::cvs_qry_210_203_table_columns(),
        ("cvs_qry_210_204", "cvs_qry_210_204_set_property_on_selected_rows") => cvs_qry_210_204::cvs_qry_210_204_set_property_on_selected_rows(),
        ("cvs_qry_210_205", "cvs_qry_210_205_batch_edit_adds_or_removes_one_value") => cvs_qry_210_205::cvs_qry_210_205_batch_edit_adds_or_removes_one_value(),
        ("cvs_qry_220_201", "cvs_qry_220_201_kanban_columns") => cvs_qry_220_201::cvs_qry_220_201_kanban_columns(),
        ("cvs_qry_220_202", "cvs_qry_220_202_kanban_move_status") => cvs_qry_220_202::cvs_qry_220_202_kanban_move_status(),
        ("cvs_qry_220_203", "cvs_qry_220_203_board_hide_color_order") => cvs_qry_220_203::cvs_qry_220_203_board_hide_color_order(),
        ("cvs_qry_220_204", "cvs_qry_220_204_kanban_cards_show_object_cover") => cvs_qry_220_204::cvs_qry_220_204_kanban_cards_show_object_cover(),
        ("cvs_qry_220_301", "cvs_qry_220_301_kanban_hide_colour_restore") => cvs_qry_220_301::cvs_qry_220_301_kanban_hide_colour_restore(),
        ("cvs_qry_230_102", "cvs_qry_230_102_day_splits_timed_all_day_and_unscheduled") => cvs_qry_230_102::cvs_qry_230_102_day_splits_timed_all_day_and_unscheduled(),
        ("cvs_qry_230_202", "cvs_qry_230_202_drag_creates_a_block") => cvs_qry_230_202::cvs_qry_230_202_drag_creates_a_block(),
        ("cvs_qry_230_301", "cvs_qry_230_301_drag_moves_resizes_and_places") => cvs_qry_230_301::cvs_qry_230_301_drag_moves_resizes_and_places(),
        ("cvs_qry_230_302", "cvs_qry_230_302_step_days_and_now_line") => cvs_qry_230_302::cvs_qry_230_302_step_days_and_now_line(),
        ("cvs_qry_230_901", "cvs_qry_230_901_empty_day_says_so") => cvs_qry_230_901::cvs_qry_230_901_empty_day_says_so(),
        ("cvs_qry_280_203", "cvs_qry_280_203_timeline_shows_the_range") => cvs_qry_280_203::cvs_qry_280_203_timeline_shows_the_range(),
        ("cvs_qry_280_204", "cvs_qry_280_204_bar_spans_the_dates") => cvs_qry_280_204::cvs_qry_280_204_bar_spans_the_dates(),
        ("cvs_qry_290_102", "cvs_qry_290_102_undated_rows_sit_below") => cvs_qry_290_102::cvs_qry_290_102_undated_rows_sit_below(),
        ("cvs_qry_290_202", "cvs_qry_290_202_date_an_undated_row") => cvs_qry_290_202::cvs_qry_290_202_date_an_undated_row(),
        ("cvs_qry_290_302", "cvs_qry_290_302_scale_is_saved_and_today_returns") => cvs_qry_290_302::cvs_qry_290_302_scale_is_saved_and_today_returns(),
        ("cvs_qry_290_901", "cvs_qry_290_901_empty_range_says_so") => cvs_qry_290_901::cvs_qry_290_901_empty_range_says_so(),
        ("cvs_qry_230_101", "cvs_qry_230_101_start_and_end_are_saved_on_the_view") => cvs_qry_230_101::cvs_qry_230_101_start_and_end_are_saved_on_the_view(),
        ("cvs_qry_290_301", "cvs_qry_290_301_move_and_resize_by_days") => cvs_qry_290_301::cvs_qry_290_301_move_and_resize_by_days(),
        ("cvs_qry_230_201", "cvs_qry_230_201_timeline_grid") => cvs_qry_230_201::cvs_qry_230_201_timeline_grid(),
        ("cvs_qry_240_101", "cvs_qry_240_101_gallery_grid") => cvs_qry_240_101::cvs_qry_240_101_gallery_grid(),
        ("cvs_qry_240_102", "cvs_qry_240_102_gallery_thumbnail_slot") => cvs_qry_240_102::cvs_qry_240_102_gallery_thumbnail_slot(),
        ("cvs_qry_240_103", "cvs_qry_240_103_gallery_card_options") => cvs_qry_240_103::cvs_qry_240_103_gallery_card_options(),
        ("cvs_qry_240_104", "cvs_qry_240_104_play_audio_or_video_from_gallery_card") => cvs_qry_240_104::cvs_qry_240_104_play_audio_or_video_from_gallery_card(),
        ("cvs_qry_240_301", "cvs_qry_240_301_gallery_options") => cvs_qry_240_301::cvs_qry_240_301_gallery_options(),
        ("cvs_qry_250_101", "cvs_qry_250_101_list_view") => cvs_qry_250_101::cvs_qry_250_101_list_view(),
        ("cvs_qry_250_103", "cvs_qry_250_103_list_row_single_or_description") => cvs_qry_250_103::cvs_qry_250_103_list_row_single_or_description(),
        ("cvs_qry_250_202", "cvs_qry_250_202_saved_view_stores_shared_fields_device_choices_stay_local") => cvs_qry_250_202::cvs_qry_250_202_saved_view_stores_shared_fields_device_choices_stay_local(),
        ("cvs_qry_250_203", "cvs_qry_250_203_drag_into_collection_and_reorder") => cvs_qry_250_203::cvs_qry_250_203_drag_into_collection_and_reorder(),
        ("cvs_qry_250_204", "cvs_qry_250_204_edit_query_watch") => cvs_qry_250_204::cvs_qry_250_204_edit_query_watch(),
        ("cvs_qry_250_205", "cvs_qry_250_205_view_stays_editable_when_property_gone") => cvs_qry_250_205::cvs_qry_250_205_view_stays_editable_when_property_gone(),
        ("cvs_qry_250_206", "cvs_qry_250_206_list_rows_show_properties_beside_or_before_name") => cvs_qry_250_206::cvs_qry_250_206_list_rows_show_properties_beside_or_before_name(),
        ("cvs_qry_250_301", "cvs_qry_250_301_list_styles_switch") => cvs_qry_250_301::cvs_qry_250_301_list_styles_switch(),
        ("cvs_qry_260_102", "cvs_qry_260_102_open_calendar_day") => cvs_qry_260_102::cvs_qry_260_102_open_calendar_day(),
        ("cvs_qry_260_204", "cvs_qry_260_204_week_lists_seven_days_with_times") => cvs_qry_260_204::cvs_qry_260_204_week_lists_seven_days_with_times(),
        ("cvs_qry_260_302", "cvs_qry_260_302_switch_and_step_by_week") => cvs_qry_260_302::cvs_qry_260_302_switch_and_step_by_week(),
        ("cvs_qry_260_201", "cvs_qry_260_201_calendar_grouped_by_one_date_property") => cvs_qry_260_201::cvs_qry_260_201_calendar_grouped_by_one_date_property(),
        ("cvs_qry_260_202", "cvs_qry_260_202_drag_calendar_card_changes_date") => cvs_qry_260_202::cvs_qry_260_202_drag_calendar_card_changes_date(),
        ("cvs_qry_260_203", "cvs_qry_260_203_create_object_on_chosen_calendar_day") => cvs_qry_260_203::cvs_qry_260_203_create_object_on_chosen_calendar_day(),
        ("cvs_qry_260_301", "cvs_qry_260_301_day_list_opens_date_object") => cvs_qry_260_301::cvs_qry_260_301_day_list_opens_date_object(),
        ("cvs_qry_270_101", "cvs_qry_270_101_graph_canvas") => cvs_qry_270_101::cvs_qry_270_101_graph_canvas(),
        ("cvs_qry_270_201", "cvs_qry_270_201_graph_settings_panel") => cvs_qry_270_201::cvs_qry_270_201_graph_settings_panel(),
        ("cvs_qry_270_202", "cvs_qry_270_202_graph_search") => cvs_qry_270_202::cvs_qry_270_202_graph_search(),
        ("cvs_qry_280_101", "cvs_qry_280_101_filter_can_use_current_user_or_this_object") => cvs_qry_280_101::cvs_qry_280_101_filter_can_use_current_user_or_this_object(),
        ("cvs_qry_280_201", "cvs_qry_280_201_manual_order_clears_conflicting_sort_and_empty_sorts_last") => cvs_qry_280_201::cvs_qry_280_201_manual_order_clears_conflicting_sort_and_empty_sorts_last(),
        ("cvs_qry_280_202", "cvs_qry_280_202_drop_onto_view_writes_filtered_properties") => cvs_qry_280_202::cvs_qry_280_202_drop_onto_view_writes_filtered_properties(),
        ("cvs_qry_280_301", "cvs_qry_280_301_drop_onto_filtered_view") => cvs_qry_280_301::cvs_qry_280_301_drop_onto_filtered_view(),
        ("cvs_qry_290_101", "cvs_qry_290_101_range_timeline_spans_more_than_one_day") => cvs_qry_290_101::cvs_qry_290_101_range_timeline_spans_more_than_one_day(),
        ("cvs_qry_310_101", "cvs_qry_310_101_matrix_view_crosses_two_properties") => cvs_qry_310_101::cvs_qry_310_101_matrix_view_crosses_two_properties(),
        ("cvs_qry_320_201", "cvs_qry_320_201_export_current_view_to_spreadsheet") => cvs_qry_320_201::cvs_qry_320_201_export_current_view_to_spreadsheet(),
        ("cvs_qry_410_101", "cvs_qry_410_101_open_row_beside_list") => cvs_qry_410_101::cvs_qry_410_101_open_row_beside_list(),
        ("cvs_qry_420_001", "cvs_qry_420_001_radial_clock") => cvs_qry_420_001::cvs_qry_420_001_radial_clock(),
        other => panic!("unhandled test {other:?}"),
    }
}

const TESTS: &[(&str, &str)] = &[
    ("cvs_qry_010_001", "cvs_qry_010_001_anytype_view_bar_layout"),
    ("cvs_qry_010_201", "cvs_qry_010_201_new_view_button"),
    (
        "cvs_qry_010_202",
        "cvs_qry_010_202_row_uses_view_default_type_and_template",
    ),
    (
        "cvs_qry_010_203",
        "cvs_qry_010_203_new_view_copies_filters_sorts_and_columns",
    ),
    ("cvs_qry_110_201", "cvs_qry_110_201_status_filter_bar"),
    ("cvs_qry_110_202", "cvs_qry_110_202_sort_toggle"),
    ("cvs_qry_110_203", "cvs_qry_110_203_group_by_control"),
    (
        "cvs_qry_120_201",
        "cvs_qry_120_201_two_sorts_order_the_grid",
    ),
    (
        "cvs_qry_120_202",
        "cvs_qry_120_202_view_tab_rename_duplicate_delete_reorder",
    ),
    (
        "cvs_qry_120_203",
        "cvs_qry_120_203_layout_chooser_lists_six_layouts",
    ),
    ("cvs_qry_130_101", "cvs_qry_130_101_filter_chips_and_clear"),
    ("cvs_qry_210_106", "cvs_qry_210_106_extra_summaries"),
    (
        "cvs_qry_910_001",
        "cvs_qry_910_001_empty_state_creates_a_row",
    ),
    ("cvs_qry_110_204", "cvs_qry_110_204_filter_builder"),
    (
        "cvs_qry_110_205",
        "cvs_qry_110_205_group_date_by_day_week_month_year",
    ),
    (
        "cvs_qry_110_206",
        "cvs_qry_110_206_search_inside_view_matches_titles_and_body",
    ),
    ("cvs_qry_210_105", "cvs_qry_210_105_column_summaries"),
    ("cvs_qry_210_201", "cvs_qry_210_201_table_grid"),
    ("cvs_qry_210_202", "cvs_qry_210_202_inline_title_edit"),
    ("cvs_qry_210_203", "cvs_qry_210_203_table_columns"),
    (
        "cvs_qry_210_204",
        "cvs_qry_210_204_set_property_on_selected_rows",
    ),
    (
        "cvs_qry_210_205",
        "cvs_qry_210_205_batch_edit_adds_or_removes_one_value",
    ),
    ("cvs_qry_220_201", "cvs_qry_220_201_kanban_columns"),
    ("cvs_qry_220_202", "cvs_qry_220_202_kanban_move_status"),
    ("cvs_qry_220_203", "cvs_qry_220_203_board_hide_color_order"),
    (
        "cvs_qry_220_204",
        "cvs_qry_220_204_kanban_cards_show_object_cover",
    ),
    (
        "cvs_qry_220_301",
        "cvs_qry_220_301_kanban_hide_colour_restore",
    ),
    (
        "cvs_qry_230_102",
        "cvs_qry_230_102_day_splits_timed_all_day_and_unscheduled",
    ),
    ("cvs_qry_230_202", "cvs_qry_230_202_drag_creates_a_block"),
    (
        "cvs_qry_230_301",
        "cvs_qry_230_301_drag_moves_resizes_and_places",
    ),
    ("cvs_qry_230_302", "cvs_qry_230_302_step_days_and_now_line"),
    ("cvs_qry_230_901", "cvs_qry_230_901_empty_day_says_so"),
    (
        "cvs_qry_280_203",
        "cvs_qry_280_203_timeline_shows_the_range",
    ),
    ("cvs_qry_280_204", "cvs_qry_280_204_bar_spans_the_dates"),
    ("cvs_qry_290_102", "cvs_qry_290_102_undated_rows_sit_below"),
    ("cvs_qry_290_202", "cvs_qry_290_202_date_an_undated_row"),
    (
        "cvs_qry_290_302",
        "cvs_qry_290_302_scale_is_saved_and_today_returns",
    ),
    ("cvs_qry_290_901", "cvs_qry_290_901_empty_range_says_so"),
    (
        "cvs_qry_230_101",
        "cvs_qry_230_101_start_and_end_are_saved_on_the_view",
    ),
    ("cvs_qry_290_301", "cvs_qry_290_301_move_and_resize_by_days"),
    ("cvs_qry_230_201", "cvs_qry_230_201_timeline_grid"),
    ("cvs_qry_240_101", "cvs_qry_240_101_gallery_grid"),
    ("cvs_qry_240_102", "cvs_qry_240_102_gallery_thumbnail_slot"),
    ("cvs_qry_240_103", "cvs_qry_240_103_gallery_card_options"),
    (
        "cvs_qry_240_104",
        "cvs_qry_240_104_play_audio_or_video_from_gallery_card",
    ),
    ("cvs_qry_240_301", "cvs_qry_240_301_gallery_options"),
    ("cvs_qry_250_101", "cvs_qry_250_101_list_view"),
    (
        "cvs_qry_250_103",
        "cvs_qry_250_103_list_row_single_or_description",
    ),
    (
        "cvs_qry_250_202",
        "cvs_qry_250_202_saved_view_stores_shared_fields_device_choices_stay_local",
    ),
    (
        "cvs_qry_250_203",
        "cvs_qry_250_203_drag_into_collection_and_reorder",
    ),
    ("cvs_qry_250_204", "cvs_qry_250_204_edit_query_watch"),
    (
        "cvs_qry_250_205",
        "cvs_qry_250_205_view_stays_editable_when_property_gone",
    ),
    (
        "cvs_qry_250_206",
        "cvs_qry_250_206_list_rows_show_properties_beside_or_before_name",
    ),
    ("cvs_qry_250_301", "cvs_qry_250_301_list_styles_switch"),
    ("cvs_qry_260_102", "cvs_qry_260_102_open_calendar_day"),
    (
        "cvs_qry_260_204",
        "cvs_qry_260_204_week_lists_seven_days_with_times",
    ),
    ("cvs_qry_260_302", "cvs_qry_260_302_switch_and_step_by_week"),
    (
        "cvs_qry_260_201",
        "cvs_qry_260_201_calendar_grouped_by_one_date_property",
    ),
    (
        "cvs_qry_260_202",
        "cvs_qry_260_202_drag_calendar_card_changes_date",
    ),
    (
        "cvs_qry_260_203",
        "cvs_qry_260_203_create_object_on_chosen_calendar_day",
    ),
    (
        "cvs_qry_260_301",
        "cvs_qry_260_301_day_list_opens_date_object",
    ),
    ("cvs_qry_270_101", "cvs_qry_270_101_graph_canvas"),
    ("cvs_qry_270_201", "cvs_qry_270_201_graph_settings_panel"),
    ("cvs_qry_270_202", "cvs_qry_270_202_graph_search"),
    (
        "cvs_qry_280_101",
        "cvs_qry_280_101_filter_can_use_current_user_or_this_object",
    ),
    (
        "cvs_qry_280_201",
        "cvs_qry_280_201_manual_order_clears_conflicting_sort_and_empty_sorts_last",
    ),
    (
        "cvs_qry_280_202",
        "cvs_qry_280_202_drop_onto_view_writes_filtered_properties",
    ),
    ("cvs_qry_280_301", "cvs_qry_280_301_drop_onto_filtered_view"),
    (
        "cvs_qry_290_101",
        "cvs_qry_290_101_range_timeline_spans_more_than_one_day",
    ),
    (
        "cvs_qry_310_101",
        "cvs_qry_310_101_matrix_view_crosses_two_properties",
    ),
    (
        "cvs_qry_320_201",
        "cvs_qry_320_201_export_current_view_to_spreadsheet",
    ),
    ("cvs_qry_410_101", "cvs_qry_410_101_open_row_beside_list"),
    ("cvs_qry_420_001", "cvs_qry_420_001_radial_clock"),
];
