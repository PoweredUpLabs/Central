//! Dewey: `CVS.SCM.230.206.DSK` — short text, long text, and markdown property formats.

#[path = "support/sprint22.rs"]
mod support;

use central_shell::Sprint22Surface;
use db_core::sprint22::text_body_token;
use db_core::{LibraryPropertyDraft, PropertyFormat, VaultManager};
use support::{drive, show, SPACE};

fn draft(name: &str, format: PropertyFormat) -> LibraryPropertyDraft {
    LibraryPropertyDraft {
        name: name.to_string(),
        format,
        options: Vec::new(),
        date_includes_time: false,
        relation_type_keys: Vec::new(),
        display_format: None,
        type_keys: vec!["task".to_string()],
    }
}

pub fn cvs_scm_230_206_short_long_markdown() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let brief = vault
        .define_library_property(SPACE, draft("Brief", PropertyFormat::ShortText))
        .expect("brief");
    let body = vault
        .define_library_property(SPACE, draft("Body", PropertyFormat::LongText))
        .expect("body");
    let notes = vault
        .define_library_property(SPACE, draft("Notes", PropertyFormat::Markdown))
        .expect("notes");
    assert_eq!(brief.key, "brief");
    assert_eq!(body.key, "body");
    assert_eq!(notes.key, "notes");
    assert_eq!(text_body_token(&brief.format), Some("short_text"));
    assert_eq!(text_body_token(&body.format), Some("long_text"));
    assert_eq!(text_body_token(&notes.format), Some("markdown"));
    assert_eq!(text_body_token(&PropertyFormat::Text), None);
    let summary = "brief:short_text|body:long_text|notes:markdown".to_string();
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint22Surface {
                text_formats: summary,
                ..Sprint22Surface::default()
            },
            "CVS.SCM.230.206.DSK",
            &expected,
        )
    });
}
