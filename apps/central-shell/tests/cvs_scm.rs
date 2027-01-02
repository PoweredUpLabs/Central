//! Grouped central-shell integration harness (`cvs_scm`).
//! Each suite case runs in its own process so Slint's testing backend (one init
//! per process) works under the sprint-34 binary grouping.

#[path = "suite/_slint_backend_shim.rs"]
mod i_slint_backend_testing;

#[path = "suite/cvs_scm_010_003_pages.rs"]
mod cvs_scm_010_003_pages;
#[path = "suite/cvs_scm_110_201.rs"]
mod cvs_scm_110_201;
#[path = "suite/cvs_scm_110_202.rs"]
mod cvs_scm_110_202;
#[path = "suite/cvs_scm_110_203.rs"]
mod cvs_scm_110_203;
#[path = "suite/cvs_scm_210_110.rs"]
mod cvs_scm_210_110;
#[path = "suite/cvs_scm_210_201.rs"]
mod cvs_scm_210_201;
#[path = "suite/cvs_scm_210_202.rs"]
mod cvs_scm_210_202;
#[path = "suite/cvs_scm_210_203.rs"]
mod cvs_scm_210_203;
#[path = "suite/cvs_scm_210_203_catalog.rs"]
mod cvs_scm_210_203_catalog;
#[path = "suite/cvs_scm_220_201.rs"]
mod cvs_scm_220_201;
#[path = "suite/cvs_scm_220_201_share.rs"]
mod cvs_scm_220_201_share;
#[path = "suite/cvs_scm_220_202.rs"]
mod cvs_scm_220_202;
#[path = "suite/cvs_scm_220_203.rs"]
mod cvs_scm_220_203;
#[path = "suite/cvs_scm_220_204.rs"]
mod cvs_scm_220_204;
#[path = "suite/cvs_scm_220_205.rs"]
mod cvs_scm_220_205;
#[path = "suite/cvs_scm_220_301.rs"]
mod cvs_scm_220_301;
#[path = "suite/cvs_scm_230_101.rs"]
mod cvs_scm_230_101;
#[path = "suite/cvs_scm_230_110.rs"]
mod cvs_scm_230_110;
#[path = "suite/cvs_scm_230_201.rs"]
mod cvs_scm_230_201;
#[path = "suite/cvs_scm_230_202.rs"]
mod cvs_scm_230_202;
#[path = "suite/cvs_scm_230_203.rs"]
mod cvs_scm_230_203;
#[path = "suite/cvs_scm_230_204.rs"]
mod cvs_scm_230_204;
#[path = "suite/cvs_scm_230_205.rs"]
mod cvs_scm_230_205;
#[path = "suite/cvs_scm_230_206.rs"]
mod cvs_scm_230_206;
#[path = "suite/cvs_scm_230_207.rs"]
mod cvs_scm_230_207;
#[path = "suite/cvs_scm_230_208.rs"]
mod cvs_scm_230_208;
#[path = "suite/cvs_scm_230_209.rs"]
mod cvs_scm_230_209;
#[path = "suite/cvs_scm_230_probes_hidden.rs"]
mod cvs_scm_230_probes_hidden;
#[path = "suite/cvs_scm_240_201.rs"]
mod cvs_scm_240_201;
#[path = "suite/cvs_scm_250_201.rs"]
mod cvs_scm_250_201;
#[path = "suite/cvs_scm_260_201.rs"]
mod cvs_scm_260_201;
#[path = "suite/cvs_scm_260_202.rs"]
mod cvs_scm_260_202;
#[path = "suite/cvs_scm_260_203.rs"]
mod cvs_scm_260_203;
#[path = "suite/cvs_scm_400_101.rs"]
mod cvs_scm_400_101;
#[path = "suite/cvs_scm_400_101_inline.rs"]
mod cvs_scm_400_101_inline;
#[path = "suite/cvs_scm_400_102.rs"]
mod cvs_scm_400_102;
#[path = "suite/cvs_scm_410_203.rs"]
mod cvs_scm_410_203;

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
        ("cvs_scm_110_201", "cvs_scm_110_201_create_each_format") => {
            cvs_scm_110_201::cvs_scm_110_201_create_each_format()
        }
        ("cvs_scm_110_202", "cvs_scm_110_202_type_delete_keep_or_bin") => {
            cvs_scm_110_202::cvs_scm_110_202_type_delete_keep_or_bin()
        }
        ("cvs_scm_110_203", "cvs_scm_110_203_remove_from_type_keeps_values") => {
            cvs_scm_110_203::cvs_scm_110_203_remove_from_type_keeps_values()
        }
        ("cvs_scm_210_201", "cvs_scm_210_201_custom_object_type_creation") => {
            cvs_scm_210_201::cvs_scm_210_201_custom_object_type_creation()
        }
        ("cvs_scm_210_202", "cvs_scm_210_202_property_schema_designer") => {
            cvs_scm_210_202::cvs_scm_210_202_property_schema_designer()
        }
        ("cvs_scm_210_203", "cvs_scm_210_203_type_library_restore_hidden") => {
            cvs_scm_210_203::cvs_scm_210_203_type_library_restore_hidden()
        }
        ("cvs_scm_210_203_catalog", "cvs_scm_210_203_catalog_adds_and_opens_with_the_mouse") => {
            cvs_scm_210_203_catalog::cvs_scm_210_203_catalog_adds_and_opens_with_the_mouse()
        }
        ("cvs_scm_210_203_catalog", "cvs_scm_210_203_catalog_works_from_the_keyboard") => {
            cvs_scm_210_203_catalog::cvs_scm_210_203_catalog_works_from_the_keyboard()
        }
        ("cvs_scm_210_203_catalog", "cvs_scm_230_101_property_catalog_adds_and_opens") => {
            cvs_scm_210_203_catalog::cvs_scm_230_101_property_catalog_adds_and_opens()
        }
        ("cvs_scm_210_203_catalog", "shl_ent_011_144_strip_jumps_to_a_letter") => {
            cvs_scm_210_203_catalog::shl_ent_011_144_strip_jumps_to_a_letter()
        }
        ("cvs_scm_220_201", "cvs_scm_220_201_template_block_tree_editor") => {
            cvs_scm_220_201::cvs_scm_220_201_template_block_tree_editor()
        }
        ("cvs_scm_220_201", "cvs_scm_220_201_share_marketplace_hidden_when_disabled") => {
            cvs_scm_220_201_share::cvs_scm_220_201_share_marketplace_hidden_when_disabled()
        }
        ("cvs_scm_220_201", "cvs_scm_220_201_share_coming_soon_notices") => {
            cvs_scm_220_201_share::cvs_scm_220_201_share_coming_soon_notices()
        }
        ("cvs_scm_220_201", "cvs_scm_220_201_share_marketplace_notices_when_enabled") => {
            cvs_scm_220_201_share::cvs_scm_220_201_share_marketplace_notices_when_enabled()
        }
        ("cvs_scm_220_202", "cvs_scm_220_202_apply_template_to_new_object") => {
            cvs_scm_220_202::cvs_scm_220_202_apply_template_to_new_object()
        }
        ("cvs_scm_220_203", "cvs_scm_220_203_stamp_readonly_and_copy_newer_template_values") => {
            cvs_scm_220_203::cvs_scm_220_203_stamp_readonly_and_copy_newer_template_values()
        }
        ("cvs_scm_220_204", "cvs_scm_220_204_collection_default_template") => {
            cvs_scm_220_204::cvs_scm_220_204_collection_default_template()
        }
        ("cvs_scm_220_205", "cvs_scm_220_205_template_label") => {
            cvs_scm_220_205::cvs_scm_220_205_template_label()
        }
        ("cvs_scm_220_301", "cvs_scm_220_301_view_default_template_and_prefill") => {
            cvs_scm_220_301::cvs_scm_220_301_view_default_template_and_prefill()
        }
        ("cvs_scm_210_110", "cvs_scm_210_110_object_types_user_first_system_locked") => {
            cvs_scm_210_110::cvs_scm_210_110_object_types_user_first_system_locked()
        }
        ("cvs_scm_230_110", "cvs_scm_230_110_properties_user_first_system_locked") => {
            cvs_scm_230_110::cvs_scm_230_110_properties_user_first_system_locked()
        }
        ("cvs_scm_240_201", "cvs_scm_240_201_default_type_used_by_create") => {
            cvs_scm_240_201::cvs_scm_240_201_default_type_used_by_create()
        }
        ("cvs_scm_230_101", "cvs_scm_230_101_property_library_screen") => {
            cvs_scm_230_101::cvs_scm_230_101_property_library_screen()
        }
        ("cvs_scm_230_probes_hidden", "cvs_scm_230_probes_hidden_in_normal_runs") => {
            cvs_scm_230_probes_hidden::cvs_scm_230_probes_hidden_in_normal_runs()
        }
        ("cvs_scm_230_201", "cvs_scm_230_201_property_formats") => {
            cvs_scm_230_201::cvs_scm_230_201_property_formats()
        }
        ("cvs_scm_230_202", "cvs_scm_230_202_display_formats") => {
            cvs_scm_230_202::cvs_scm_230_202_display_formats()
        }
        ("cvs_scm_230_203", "cvs_scm_230_203_select_option_as_object") => {
            cvs_scm_230_203::cvs_scm_230_203_select_option_as_object()
        }
        ("cvs_scm_230_204", "cvs_scm_230_204_default_and_max_values") => {
            cvs_scm_230_204::cvs_scm_230_204_default_and_max_values()
        }
        ("cvs_scm_230_205", "cvs_scm_230_205_member_property_keeps_departed") => {
            cvs_scm_230_205::cvs_scm_230_205_member_property_keeps_departed()
        }
        ("cvs_scm_230_206", "cvs_scm_230_206_short_long_markdown") => {
            cvs_scm_230_206::cvs_scm_230_206_short_long_markdown()
        }
        ("cvs_scm_230_207", "cvs_scm_230_207_link_picker_types_and_condition") => {
            cvs_scm_230_207::cvs_scm_230_207_link_picker_types_and_condition()
        }
        ("cvs_scm_230_208", "cvs_scm_230_208_number_bar") => {
            cvs_scm_230_208::cvs_scm_230_208_number_bar()
        }
        ("cvs_scm_230_209", "cvs_scm_230_209_select_options_reorder_rename_and_delete") => {
            cvs_scm_230_209::cvs_scm_230_209_select_options_reorder_rename_and_delete()
        }
        ("cvs_scm_250_201", "cvs_scm_250_201_optional_type_bundle_install_and_adopt") => {
            cvs_scm_250_201::cvs_scm_250_201_optional_type_bundle_install_and_adopt()
        }
        ("cvs_scm_260_201", "cvs_scm_260_201_property_limited_to_one_collection") => {
            cvs_scm_260_201::cvs_scm_260_201_property_limited_to_one_collection()
        }
        ("cvs_scm_260_202", "cvs_scm_260_202_reuse_property_template_or_view_in_owner_space") => {
            cvs_scm_260_202::cvs_scm_260_202_reuse_property_template_or_view_in_owner_space()
        }
        ("cvs_scm_260_203", "cvs_scm_260_203_one_collection_is_the_primary_face") => {
            cvs_scm_260_203::cvs_scm_260_203_one_collection_is_the_primary_face()
        }
        ("cvs_scm_400_101", "cvs_scm_400_101_template_picker_lists_titles_and_default") => {
            cvs_scm_400_101::cvs_scm_400_101_template_picker_lists_titles_and_default()
        }
        ("cvs_scm_010_003_pages", "cvs_scm_010_003_type_and_property_pages") => {
            cvs_scm_010_003_pages::cvs_scm_010_003_type_and_property_pages()
        }
        ("cvs_scm_400_101_inline", "cvs_scm_400_101_new_note_offers_its_templates") => {
            cvs_scm_400_101_inline::cvs_scm_400_101_new_note_offers_its_templates()
        }
        ("cvs_scm_400_102", "cvs_scm_400_102_blank_start_in_template_picker") => {
            cvs_scm_400_102::cvs_scm_400_102_blank_start_in_template_picker()
        }
        ("cvs_scm_410_203", "cvs_scm_410_203_type_adds_a_second_document_or_record_list") => {
            cvs_scm_410_203::cvs_scm_410_203_type_adds_a_second_document_or_record_list()
        }
        other => panic!("unhandled test {other:?}"),
    }
}

const TESTS: &[(&str, &str)] = &[
    ("cvs_scm_110_201", "cvs_scm_110_201_create_each_format"),
    ("cvs_scm_110_202", "cvs_scm_110_202_type_delete_keep_or_bin"),
    (
        "cvs_scm_110_203",
        "cvs_scm_110_203_remove_from_type_keeps_values",
    ),
    (
        "cvs_scm_210_201",
        "cvs_scm_210_201_custom_object_type_creation",
    ),
    (
        "cvs_scm_210_202",
        "cvs_scm_210_202_property_schema_designer",
    ),
    (
        "cvs_scm_210_203",
        "cvs_scm_210_203_type_library_restore_hidden",
    ),
    (
        "cvs_scm_210_203_catalog",
        "cvs_scm_210_203_catalog_adds_and_opens_with_the_mouse",
    ),
    (
        "cvs_scm_210_203_catalog",
        "cvs_scm_210_203_catalog_works_from_the_keyboard",
    ),
    (
        "cvs_scm_210_203_catalog",
        "cvs_scm_230_101_property_catalog_adds_and_opens",
    ),
    (
        "cvs_scm_210_203_catalog",
        "shl_ent_011_144_strip_jumps_to_a_letter",
    ),
    (
        "cvs_scm_220_201",
        "cvs_scm_220_201_template_block_tree_editor",
    ),
    (
        "cvs_scm_220_201",
        "cvs_scm_220_201_share_marketplace_hidden_when_disabled",
    ),
    (
        "cvs_scm_220_201",
        "cvs_scm_220_201_share_coming_soon_notices",
    ),
    (
        "cvs_scm_220_201",
        "cvs_scm_220_201_share_marketplace_notices_when_enabled",
    ),
    (
        "cvs_scm_220_202",
        "cvs_scm_220_202_apply_template_to_new_object",
    ),
    (
        "cvs_scm_220_203",
        "cvs_scm_220_203_stamp_readonly_and_copy_newer_template_values",
    ),
    (
        "cvs_scm_220_204",
        "cvs_scm_220_204_collection_default_template",
    ),
    ("cvs_scm_220_205", "cvs_scm_220_205_template_label"),
    (
        "cvs_scm_220_301",
        "cvs_scm_220_301_view_default_template_and_prefill",
    ),
    ("cvs_scm_230_101", "cvs_scm_230_101_property_library_screen"),
    ("cvs_scm_230_201", "cvs_scm_230_201_property_formats"),
    (
        "cvs_scm_230_probes_hidden",
        "cvs_scm_230_probes_hidden_in_normal_runs",
    ),
    ("cvs_scm_230_202", "cvs_scm_230_202_display_formats"),
    ("cvs_scm_230_203", "cvs_scm_230_203_select_option_as_object"),
    ("cvs_scm_230_204", "cvs_scm_230_204_default_and_max_values"),
    (
        "cvs_scm_230_205",
        "cvs_scm_230_205_member_property_keeps_departed",
    ),
    ("cvs_scm_230_206", "cvs_scm_230_206_short_long_markdown"),
    (
        "cvs_scm_230_207",
        "cvs_scm_230_207_link_picker_types_and_condition",
    ),
    ("cvs_scm_230_208", "cvs_scm_230_208_number_bar"),
    (
        "cvs_scm_230_209",
        "cvs_scm_230_209_select_options_reorder_rename_and_delete",
    ),
    (
        "cvs_scm_210_110",
        "cvs_scm_210_110_object_types_user_first_system_locked",
    ),
    (
        "cvs_scm_230_110",
        "cvs_scm_230_110_properties_user_first_system_locked",
    ),
    (
        "cvs_scm_240_201",
        "cvs_scm_240_201_default_type_used_by_create",
    ),
    (
        "cvs_scm_250_201",
        "cvs_scm_250_201_optional_type_bundle_install_and_adopt",
    ),
    (
        "cvs_scm_260_201",
        "cvs_scm_260_201_property_limited_to_one_collection",
    ),
    (
        "cvs_scm_260_202",
        "cvs_scm_260_202_reuse_property_template_or_view_in_owner_space",
    ),
    (
        "cvs_scm_260_203",
        "cvs_scm_260_203_one_collection_is_the_primary_face",
    ),
    (
        "cvs_scm_400_101",
        "cvs_scm_400_101_template_picker_lists_titles_and_default",
    ),
    (
        "cvs_scm_010_003_pages",
        "cvs_scm_010_003_type_and_property_pages",
    ),
    (
        "cvs_scm_400_101_inline",
        "cvs_scm_400_101_new_note_offers_its_templates",
    ),
    (
        "cvs_scm_400_102",
        "cvs_scm_400_102_blank_start_in_template_picker",
    ),
    (
        "cvs_scm_410_203",
        "cvs_scm_410_203_type_adds_a_second_document_or_record_list",
    ),
];
