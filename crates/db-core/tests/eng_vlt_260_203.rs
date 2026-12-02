//! Dewey: `ENG.VLT.260.203.COR` — import Markdown, HTML, plain text, CSV, or a
//! folder of notes, and keep a report of the rows that failed.

use db_core::{ImportSource, ObjectType, PropertyValue, QueryCapability, VaultManager};
use std::fs;

#[test]
fn eng_vlt_260_203_import_notes_with_failure_report() {
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let space = "space-personal-vault";
    let owner = QueryCapability::owner();

    let folder = tempfile::tempdir().expect("notes");
    fs::write(
        folder.path().join("field.md"),
        "# Field notes\n\nThe soil is dry.\n",
    )
    .expect("md");
    fs::write(folder.path().join("empty.md"), "   \n").expect("empty md");
    fs::write(
        folder.path().join("garden.html"),
        "<html><head><title>Garden</title></head><body><p>Tomatoes &amp; basil</p></body></html>",
    )
    .expect("html");
    fs::write(folder.path().join("shopping.txt"), "Shopping\neggs\nmilk\n").expect("txt");
    fs::write(
        folder.path().join("rows.csv"),
        "title,body,place\nMarket,buy oats,town\n,missing title,nowhere\nonly-one-column\n",
    )
    .expect("csv");
    fs::write(folder.path().join("photo.png"), "not a note").expect("png");
    fs::create_dir(folder.path().join("nested")).expect("nested");
    fs::write(
        folder.path().join("nested").join("later.txt"),
        "Later\npack the seeds\n",
    )
    .expect("nested txt");

    let report = vault
        .import_notes(space, &ImportSource::Folder(folder.path().to_path_buf()))
        .expect("import");

    let docs = vault
        .query_objects(space, Some(&ObjectType::Note), &[], Some(&owner))
        .expect("notes");
    let titles: Vec<_> = docs.iter().map(|doc| doc.title().to_string()).collect();
    for expected in ["Field notes", "Garden", "Shopping", "Market", "Later"] {
        assert!(
            titles.iter().any(|title| title == expected),
            "missing imported note {expected}; saw {titles:?}"
        );
    }
    assert_eq!(report.created_ids.len(), 5);

    let garden = docs
        .iter()
        .find(|doc| doc.title() == "Garden")
        .expect("garden");
    let body = garden
        .public_properties
        .get("body")
        .and_then(PropertyValue::as_text)
        .unwrap_or("");
    assert!(body.contains("Tomatoes & basil"), "html body was {body}");

    let market = docs
        .iter()
        .find(|doc| doc.title() == "Market")
        .expect("market");
    assert_eq!(
        market
            .public_properties
            .get("place")
            .and_then(PropertyValue::as_text),
        Some("town")
    );

    let reasons: Vec<_> = report
        .failures
        .iter()
        .map(|failure| {
            format!(
                "{}:{}:{}",
                failure.source,
                failure
                    .row
                    .map(|row| row.to_string())
                    .unwrap_or_else(|| "-".into()),
                failure.reason
            )
        })
        .collect();
    assert!(
        reasons.iter().any(|row| row == "empty.md:-:empty note"),
        "{reasons:?}"
    );
    assert!(
        reasons
            .iter()
            .any(|row| row == "photo.png:-:unsupported note file"),
        "{reasons:?}"
    );
    assert!(
        reasons.iter().any(|row| row == "rows.csv:3:missing title"),
        "{reasons:?}"
    );
    assert!(
        reasons
            .iter()
            .any(|row| row == "rows.csv:4:wrong column count"),
        "{reasons:?}"
    );
}
