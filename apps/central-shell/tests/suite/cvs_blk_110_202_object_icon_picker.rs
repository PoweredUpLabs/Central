#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

/// Dewey: `CVS.BLK.110.202.DSK` — the object icon picker in Anytype's layout
/// (Team Library "icon-picker", 320px): Icons / Emoji tabs, a search field, an
/// 8-column grid of 32px cells on a 36px pitch, a colour row of 16px dots for
/// icons, and "Remove icon".
pub fn cvs_blk_110_202_object_icon_picker() {
    let _guard = lock_slint();
    slint::spawn_local(async move {
        icon_picker_steps().await;
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}

fn one_of(window: &central_shell::CentralShell, key: &str) -> ElementHandle {
    let found = by_label(window, key);
    assert_eq!(found.len(), 1, "{key}: expected 1, found {}", found.len());
    found.into_iter().next().unwrap()
}

async fn icon_picker_steps() {
    let window = open_editor(vec![text_prop("alpha", true)], vec![block("b0", 0, "")]);
    let bridge = window.global::<central_shell::CentralUiBridge>();
    let calls: Rc<RefCell<Vec<String>>> = Rc::default();
    let log = calls.clone();
    bridge.on_update_object_property(move |_id, key, _ty, value, _public| {
        log.borrow_mut().push(format!("{key}={value}"));
    });
    const CODE: &str = "CVS.BLK.110.202.DSK";

    // Closed: only the object's icon carries the code.
    assert_eq!(by_label(&window, CODE).len(), 1);
    let opener = one_of(&window, &format!("{CODE}@star"));
    opener.single_click(PointerEventButton::Left).await;
    assert_eq!(opener.accessible_value().as_deref(), Some("open:star"));

    // A 320px card under the icon, Icons tab first.
    let picker = one_of(&window, &format!("{CODE}@picker:icons"));
    assert!(
        (picker.size().width - 320.0).abs() < 0.5,
        "{:?}",
        picker.size()
    );
    assert!(
        picker.absolute_position().y >= opener.absolute_position().y + opener.size().height - 1.0
    );
    let icons_tab = one_of(&window, &format!("{CODE}@tab:icons"));
    let emoji_tab = one_of(&window, &format!("{CODE}@tab:emoji"));
    assert!(
        (icons_tab.size().height - 33.0).abs() < 0.5,
        "{:?}",
        icons_tab.size()
    );
    assert!((icons_tab.absolute_position().y - emoji_tab.absolute_position().y).abs() < 0.5);
    assert!(emoji_tab.absolute_position().x > icons_tab.absolute_position().x);

    // Search under the tabs, then the grid: 32px cells, 8 to a row, 36px apart.
    let search = one_of(&window, &format!("{CODE}@search"));
    assert!(search.absolute_position().y > icons_tab.absolute_position().y);
    let cells = by_label(&window, &format!("{CODE}@option:*"));
    assert_eq!(cells.len(), 24);
    for cell in &cells {
        assert!((cell.size().width - 32.0).abs() < 0.5, "{:?}", cell.size());
        assert!((cell.size().height - 32.0).abs() < 0.5, "{:?}", cell.size());
        assert!(cell.absolute_position().y > search.absolute_position().y);
    }
    let first = cells[0].absolute_position();
    for (i, cell) in cells.iter().enumerate() {
        let at = cell.absolute_position();
        let (col, row) = ((i % 8) as f32, (i / 8) as f32);
        assert!(
            (at.x - (first.x + col * 36.0)).abs() < 0.5,
            "cell {i} x {at:?}"
        );
        assert!(
            (at.y - (first.y + row * 36.0)).abs() < 0.5,
            "cell {i} y {at:?}"
        );
    }

    // Seven 16px colour dots under the grid, then Remove icon.
    let dots = by_label(&window, &format!("{CODE}@color:*"));
    assert_eq!(dots.len(), 7);
    for dot in &dots {
        assert!((dot.size().width - 16.0).abs() < 0.5, "{:?}", dot.size());
        assert!(dot.absolute_position().y > cells.last().unwrap().absolute_position().y);
    }
    let remove = one_of(&window, &format!("{CODE}@remove"));
    assert!(remove.absolute_position().y > dots[0].absolute_position().y);

    // Search matches names and words; the matches close up to the first cell.
    search.set_accessible_value("cal");
    let found = by_label(&window, &format!("{CODE}@option:*"));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].accessible_value().as_deref(), Some("option:event"));
    assert!((found[0].absolute_position().x - first.x).abs() < 0.5);
    assert!((found[0].absolute_position().y - first.y).abs() < 0.5);
    search.set_accessible_value("");
    assert_eq!(by_label(&window, &format!("{CODE}@option:*")).len(), 24);

    // A colour applies at once and keeps the picker open.
    one_of(&window, &format!("{CODE}@color:blue"))
        .single_click(PointerEventButton::Left)
        .await;
    assert_eq!(bridge.get_active_object_icon_color().as_str(), "blue");
    one_of(&window, &format!("{CODE}@picker:icons"));

    // Picking an icon sets it and closes.
    one_of(&window, &format!("{CODE}@option:home"))
        .single_click(PointerEventButton::Left)
        .await;
    assert_eq!(bridge.get_active_object_icon().as_str(), "home");
    assert!(by_label(&window, &format!("{CODE}@picker:*")).is_empty());

    // Emoji tab: the same grid of emoji, no colour row.
    let opener = one_of(&window, &format!("{CODE}@home"));
    opener.single_click(PointerEventButton::Left).await;
    one_of(&window, &format!("{CODE}@tab:emoji"))
        .single_click(PointerEventButton::Left)
        .await;
    one_of(&window, &format!("{CODE}@picker:emoji"));
    assert_eq!(
        by_label(&window, &format!("{CODE}@option:emoji:*")).len(),
        24
    );
    assert!(by_label(&window, &format!("{CODE}@color:*")).is_empty());
    one_of(&window, &format!("{CODE}@search")).set_accessible_value("rocket");
    let rocket = one_of(&window, &format!("{CODE}@option:emoji:*"));
    assert_eq!(
        rocket.accessible_value().as_deref(),
        Some("option:emoji:🚀")
    );
    rocket.single_click(PointerEventButton::Left).await;
    assert_eq!(bridge.get_active_object_icon().as_str(), "emoji:🚀");
    one_of(&window, &format!("{CODE}@emoji:🚀"));

    // Remove icon clears it; the empty icon still opens the picker.
    one_of(&window, &format!("{CODE}@emoji:🚀"))
        .single_click(PointerEventButton::Left)
        .await;
    one_of(&window, &format!("{CODE}@remove"))
        .single_click(PointerEventButton::Left)
        .await;
    assert_eq!(bridge.get_active_object_icon().as_str(), "none");
    one_of(&window, &format!("{CODE}@none"));

    assert_eq!(
        calls.borrow().as_slice(),
        ["icon_color=blue", "icon=home", "icon=emoji:🚀", "icon=none"]
    );
}
