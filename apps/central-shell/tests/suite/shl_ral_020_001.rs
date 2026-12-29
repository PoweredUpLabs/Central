//! Dewey: `SHL.RAL.020.001.DSK` — the widgets sidebar in Anytype's layout, with the
//! active space's name in its header.

mod common;

/// The sidebar header shows the active space's name.
fn active_space_title(window: &central_shell::CentralShell) {
    {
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
        common::bind(window, &snapshot);

        let header = common::labeled(window, "SHL.RAL.020.001.DSK#text");
        assert_eq!(header.len(), 1, "one space sidebar container");
        assert_eq!(
            common::accessible_text(header[0].accessible_value()),
            "Studio"
        );
        assert!(
            header[0].size().width >= 199.0,
            "sidebar container width {}",
            header[0].size().width
        );
    }
}

fn one(window: &central_shell::CentralShell, key: &str) -> i_slint_backend_testing::ElementHandle {
    let found = common::labeled(window, key);
    assert_eq!(found.len(), 1, "expected one element for {key}");
    found.into_iter().next().unwrap()
}

fn top(element: &i_slint_backend_testing::ElementHandle) -> f32 {
    element.absolute_position().y
}

fn bottom(element: &i_slint_backend_testing::ElementHandle) -> f32 {
    element.absolute_position().y + element.size().height
}

/// The two elements share a horizontal band (an action sits in its heading row).
fn same_row(
    a: &i_slint_backend_testing::ElementHandle,
    b: &i_slint_backend_testing::ElementHandle,
) -> bool {
    top(a) < bottom(b) && top(b) < bottom(a)
}

/// The Space rail as its frame draws it: the space header with the New split
/// button, then folding sections whose actions sit in the heading row, and Bin
/// last. The old
/// Sprint 19 overlay (bottom 420px) is gone, so its controls sit in the flow.
pub fn shl_ral_020_001_widgets_sidebar_anytype_layout() {
    common::run_shell(|window| async move {
        let sidebar = one(&window, "SHL.RAL.020.001.DSK#text");
        let left = sidebar.absolute_position().x;
        let right = left + sidebar.size().width;
        assert!(
            (sidebar.size().width - 256.0).abs() < 2.0,
            "widgets sidebar is 256 wide, was {}",
            sidebar.size().width
        );

        // Space header first: the name row opens the switcher, the split button adds.
        let header = one(&window, "SHL.RAL.020.001.DSK@switch");
        assert!(
            top(&header) - top(&sidebar) < 80.0,
            "space header sits at the top, under the avatar"
        );
        assert!(
            (header.size().height - 26.0).abs() < 1.0,
            "header row is 26 tall"
        );
        let new = one(&window, "SHL.RAL.120.202.DSK");
        let new_choices = one(&window, "SHL.RAL.210.206.DSK@create");
        assert!(same_row(&new, &header) && same_row(&new_choices, &header));
        assert!(new_choices.absolute_position().x > new.absolute_position().x);
        for half in [&new, &new_choices] {
            assert!(
                half.absolute_position().x >= left - 1.0
                    && half.absolute_position().x + half.size().width <= right + 1.0,
                "New sits inside the sidebar"
            );
        }

        // Widget sections in order: Favorites, Types, Agents, Widgets.
        let favorites = one(&window, "SHL.RAL.210.003.DSK#text");
        let types = one(&window, "SHL.RAL.210.002.DSK@!toggle");
        let agents = one(&window, "SHL.RAL.210.001.DSK@!toggle");
        let widgets = one(&window, "SHL.RAL.350.201.DSK@!toggle");
        assert!(
            top(&favorites) >= bottom(&header),
            "Favorites comes after the header"
        );
        assert!(top(&types) > top(&favorites), "Types after Favorites");
        assert!(top(&agents) > top(&types), "Agents after Types");
        assert!(top(&widgets) > top(&agents), "Widgets after Agents");

        // The rail rows were removed on Powerline's instruction (new ways in are
        // pending); Bin is the last thing on the rail.
        for gone in [
            "SHL.RAL.210.009.DSK",
            "SHL.RAL.210.209.DSK",
            "SHL.RAL.210.207.DSK",
            "SHL.RAL.120.201.DSK",
        ] {
            assert!(
                common::labeled(&window, gone).is_empty(),
                "{gone} is off the rail"
            );
        }
        let bin = one(&window, "SHL.RAL.240.001.DSK");
        assert!(top(&bin) > top(&widgets), "Bin is last");

        // Former overlay controls now live in their sections.
        let account_tree = one(&window, "SHL.DOK.230.201.DSK");
        assert!(
            top(&account_tree) > top(&favorites) && top(&account_tree) < top(&types),
            "account favorites sit in Favorites"
        );
        let bundle = one(&window, "CVS.SCM.250.201.DSK");
        assert!(
            top(&bundle) > top(&types) && top(&bundle) < top(&agents),
            "type bundle sits in Types"
        );

        // Section actions sit in the heading row as small icon buttons.
        let new_type = one(&window, "SHL.RAL.430.002.DSK");
        let show_empty = one(&window, "SHL.RAL.210.102.DSK");
        let new_agent = one(&window, "SHL.RAL.210.204.DSK@closed");
        let add_widget = one(&window, "SHL.RAL.350.204.DSK");
        let widget_mode = one(&window, "SHL.RAL.350.101.DSK");
        assert!(
            same_row(&new_type, &types),
            "+ New type sits in the Types heading"
        );
        assert!(
            same_row(&show_empty, &types),
            "Show empty sits in the Types heading"
        );
        assert!(
            same_row(&new_agent, &agents),
            "+ New agent sits in the Agents heading"
        );
        assert!(
            same_row(&add_widget, &widgets),
            "+ widget sits in the Widgets heading"
        );
        assert!(
            same_row(&widget_mode, &widgets),
            "Board/List sits in the Widgets heading"
        );
        for button in [&new_type, &new_agent, &add_widget] {
            assert!(
                (button.size().width - 22.0).abs() < 1.0
                    && (button.size().height - 22.0).abs() < 1.0,
                "header + buttons are 22x22"
            );
        }
        active_space_title(&window);
    });
}
