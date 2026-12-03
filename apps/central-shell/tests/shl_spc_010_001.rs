//! Dewey: `SHL.SPC.010.001.DSK` — space sidebar container and active space title.

mod common;

#[test]
fn shl_spc_010_001_space_sidebar_shows_active_space_title() {
    common::run_shell(|window| async move {
        let (_dir, mut vault) = common::personal_vault();
        let snapshot = common::apply(
            &mut vault,
            &ui_bridge::UiIntent::CreateSpace {
                name: "Studio".to_string(),
                is_private: true,
            },
        );
        let active = snapshot
            .ui_spaces
            .iter()
            .find(|space| space.is_active)
            .expect("active space");
        assert_eq!(active.name, "Studio");
        common::bind(&window, &snapshot);

        let header = common::labeled(&window, "SHL.SPC.010.001.DSK#text");
        assert_eq!(header.len(), 1, "one space sidebar container");
        assert_eq!(
            common::accessible_text(header[0].accessible_value()),
            "Studio"
        );
        assert!(
            header[0].size().width > 200.0,
            "sidebar container width {}",
            header[0].size().width
        );
    });
}
