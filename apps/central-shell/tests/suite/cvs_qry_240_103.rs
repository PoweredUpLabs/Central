//! Dewey: `CVS.QRY.240.103.DSK` — gallery card size, cover, fit, and icon.

#[path = "support/sprint22.rs"]
mod support;

use central_shell::Sprint22Surface;
use db_core::sprint22::{gallery_label, normalize_gallery, GalleryOptions};
use db_core::{ObjectType, PropertyValue, QueryCapability, VaultManager};
use support::{drive, show, SPACE};

pub fn cvs_qry_240_103_gallery_card_options() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let owner = QueryCapability::owner();
    let apple = vault
        .create_object(SPACE, ObjectType::Task, "Apple", Some("Todo"))
        .expect("apple");
    vault
        .set_typed_property(
            &apple.id,
            "cover",
            PropertyValue::Text("fig".to_string()),
            true,
        )
        .expect("cover");
    let normalized = normalize_gallery(GalleryOptions {
        size: "huge".to_string(),
        cover_property: "cover".to_string(),
        fit: "stretch".to_string(),
        show_icon: true,
    });
    assert_eq!(normalized.size, "medium");
    assert_eq!(normalized.fit, "fit");
    let options = GalleryOptions {
        size: "large".to_string(),
        cover_property: "cover".to_string(),
        fit: "fill".to_string(),
        show_icon: true,
    };
    let saved = normalize_gallery(options.clone());
    assert_eq!(saved, options);
    let docs = vault
        .query_objects(SPACE, Some(&ObjectType::Task), &[], Some(&owner))
        .expect("tasks");
    let summary = gallery_label(&docs, &saved);
    assert_eq!(summary, "large|cover|fill|icon:1|Apple=fig");
    let view = vault
        .create_object(SPACE, ObjectType::View, "Gallery", None)
        .expect("view");
    vault.save_gallery(&view.id, &options).expect("save");
    assert_eq!(vault.load_gallery(&view.id).expect("load"), options);

    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint22Surface {
                gallery: summary,
                ..Sprint22Surface::default()
            },
            "CVS.QRY.240.103.DSK",
            &expected,
        )
    });
}
