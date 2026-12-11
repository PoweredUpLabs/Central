//! Dewey: `SHL.SPC.010.001.DSK` — the widgets sidebar in Anytype's layout, with the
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

        let header = common::labeled(window, "SHL.SPC.010.001.DSK#text");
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

/// Anytype layout of the widgets sidebar: space header, flat navigation rows,
/// then folding widget sections whose actions sit in the heading row. The old
/// Sprint 19 overlay (bottom 420px) is gone, so its controls sit in the flow.
pub fn shl_spc_010_001_widgets_sidebar_anytype_layout() {
    common::run_shell(|window| async move {
        let sidebar = one(&window, "SHL.SPC.010.001.DSK#text");
        let left = sidebar.absolute_position().x;
        let right = left + sidebar.size().width;
        assert!(
            (sidebar.size().width - 200.0).abs() < 2.0,
            "widgets sidebar is 200 wide, was {}",
            sidebar.size().width
        );

        // Space header first: one row that opens the switcher.
        let header = one(&window, "SHL.SPC.010.001.DSK@switch");
        assert!(
            top(&header) - top(&sidebar) < 16.0,
            "space header sits at the top"
        );
        assert!(
            (header.size().height - 36.0).abs() < 1.0,
            "header row is 36 tall"
        );

        // Flat navigation rows, 28 tall, in Anytype's order, inside the sidebar.
        let rows = [
            "SHL.SPC.110.201.DSK",
            "SHL.SPC.220.204.DSK@create",
            "SHL.SPC.320.201.DSK",
            "SHL.SPC.230.105.DSK",
        ];
        let mut last = bottom(&header);
        for key in rows {
            let row = one(&window, key);
            assert!(
                (row.size().height - 28.0).abs() < 1.0,
                "{key} is a 28px row"
            );
            assert!(top(&row) >= last - 0.5, "{key} follows the row above it");
            assert!(
                row.absolute_position().x >= left - 1.0
                    && row.absolute_position().x + row.size().width <= right + 1.0,
                "{key} sits inside the sidebar"
            );
            last = bottom(&row);
        }

        // Widget sections in order: Favorites, Types, Agents, Widgets.
        let favorites = one(&window, "SHL.SPC.230.101.DSK#text");
        let types = one(&window, "SHL.SPC.220.101.DSK@!toggle");
        let agents = one(&window, "SHL.SPC.210.101.DSK@!toggle");
        let widgets = one(&window, "SHL.SPC.250.302.DSK@!toggle");
        assert!(top(&favorites) >= last, "Favorites comes after the rows");
        assert!(top(&types) > top(&favorites), "Types after Favorites");
        assert!(top(&agents) > top(&types), "Agents after Types");
        assert!(top(&widgets) > top(&agents), "Widgets after Agents");

        // Former overlay controls now live in their sections.
        let account_tree = one(&window, "SHL.CHN.230.201.DSK");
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
        let new_type = one(&window, "SHL.SPC.220.202.DSK");
        let show_empty = one(&window, "SHL.SPC.220.203.DSK");
        let new_agent = one(&window, "SHL.SPC.210.202.DSK@closed");
        let add_widget = one(&window, "SHL.SPC.250.204.DSK");
        let widget_mode = one(&window, "SHL.SPC.250.101.DSK");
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
