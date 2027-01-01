#![allow(dead_code, unused_imports)]
include!("support/cvs_blk_harness.rs");

// Dewey: `CVS.BLK.140.006.DSK` — like Anytype, a task whose Done checkbox is
// ticked is struck through wherever its title shows, not only on its own page.

const DONE: &str = "Pay rent";
const OPEN: &str = "Call plumber";

fn task(id: &str, title: &str, done: bool) -> central_shell::UiObjectCard {
    let mut c = card();
    c.id = id.into();
    c.title = title.into();
    c.is_done = done;
    c
}

fn tasks() -> ModelRc<central_shell::UiObjectCard> {
    ModelRc::from(Rc::new(VecModel::from(vec![
        task("task-done", DONE, true),
        task("task-open", OPEN, false),
    ])))
}

fn value_of(element: &ElementHandle) -> String {
    element.accessible_value().unwrap_or_default().to_string()
}

/// A done title shows struck, an open one does not, and the strike sits on the
/// title text: inside it, as wide as the words, and never wider than the row.
fn expect_struck(window: &central_shell::CentralShell, place: &str) -> Result<(), String> {
    let titles = by_label(window, "CVS.BLK.140.006.DSK");
    let done_titles: Vec<_> = titles
        .iter()
        .filter(|e| value_of(e) == format!("done|{DONE}") && e.size().width > 0.0)
        .collect();
    if done_titles.is_empty() {
        return Err(format!("{place}: no done title for {DONE:?}"));
    }
    if titles.iter().any(|e| value_of(e) == format!("done|{OPEN}")) {
        return Err(format!("{place}: the open task shows as done"));
    }
    let strikes = by_label(window, "CVS.BLK.140.006.DSK-strike");
    if strikes.iter().any(|e| value_of(e) == OPEN) {
        return Err(format!("{place}: the open task is struck through"));
    }
    let shown: Vec<_> = strikes
        .iter()
        .filter(|e| value_of(e) == DONE && e.size().width > 0.0)
        .collect();
    if shown.is_empty() {
        return Err(format!("{place}: the done task is not struck through"));
    }
    for strike in shown {
        let (sp, ss) = (strike.absolute_position(), strike.size());
        let owner = done_titles.iter().find(|t| {
            let (tp, ts) = (t.absolute_position(), t.size());
            sp.x >= tp.x - 0.5
                && sp.x + ss.width <= tp.x + ts.width + 0.5
                && sp.y >= tp.y
                && sp.y + ss.height <= tp.y + ts.height + 0.5
        });
        if owner.is_none() {
            return Err(format!(
                "{place}: strike at {:?} {:?} is not on its title",
                sp, ss
            ));
        }
        if ss.height > 2.0 {
            return Err(format!("{place}: strike is {}px thick", ss.height));
        }
    }
    Ok(())
}

async fn click_id(window: &central_shell::CentralShell, id: &str) -> Result<(), String> {
    let found: Vec<_> = ElementHandle::find_by_element_id(window, id).collect();
    let Some(first) = found.first() else {
        return Err(format!("{id} not found"));
    };
    first.single_click(PointerEventButton::Left).await;
    Ok(())
}

fn open_shell() -> central_shell::CentralShell {
    let window = central_shell::CentralShell::new().expect("shell window");
    window.show().expect("show shell");
    window
        .window()
        .set_size(slint::LogicalSize::new(1680.0, 1100.0));
    window
}

fn run(check: impl std::future::Future<Output = Result<(), String>> + 'static) {
    let _guard = lock_slint();
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        if let Err(message) = check.await {
            *slot.borrow_mut() = message;
        }
        let _ = slint::quit_event_loop();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    finish(failure);
}

/// The space's query views: table, board, timeline and gallery, plus the list
/// and month calendar tabs.
async fn query_views() -> Result<(), String> {
    {
        let window = open_shell();
        let bridge = window.global::<central_shell::CentralUiBridge>();
        // The table edits its first row's title inline, so lead with another task.
        bridge.set_query_objects(ModelRc::from(Rc::new(VecModel::from(vec![
            task("task-first", "Weekly review", false),
            task("task-done", DONE, true),
            task("task-open", OPEN, false),
        ]))));
        bridge.set_kanban_columns(ModelRc::from(Rc::new(VecModel::from(vec![
            central_shell::UiKanbanColumn {
                column_id: "Todo".into(),
                title: "Todo".into(),
                accent_color: slint::Color::from_rgb_u8(80, 120, 200),
                cards: ModelRc::from(Rc::new(VecModel::from(vec![task(
                    "task-open",
                    OPEN,
                    false,
                )]))),
            },
            central_shell::UiKanbanColumn {
                column_id: "Done".into(),
                title: "Done".into(),
                accent_color: slint::Color::from_rgb_u8(80, 200, 120),
                cards: ModelRc::from(Rc::new(VecModel::from(vec![task("task-done", DONE, true)]))),
            },
        ]))));

        for (tab, place) in [
            ("CvsQueryViews::qry-tab-table", "table"),
            ("CvsQueryViews::qry-tab-kanban", "board"),
            ("CvsQueryViews::qry-tab-timeline", "timeline"),
            ("CvsQueryViews::qry-tab-gallery", "gallery"),
        ] {
            click_id(&window, tab).await?;
            expect_struck(&window, place)?;
        }
        for (tab, place) in [("list", "list"), ("calendar", "month calendar")] {
            bridge.set_active_view_tab(tab.into());
            expect_struck(&window, place)?;
        }
        Ok(())
    }
}

/// A set or collection's own views: grid, list, gallery, board and the open
/// calendar day.
async fn set_views() -> Result<(), String> {
    {
        let window = open_shell();
        let views = window.global::<central_shell::ViewsUiBridge>();
        let row = |id: &str, title: &str, done: bool| central_shell::UiViewRow {
            id: id.into(),
            title: title.into(),
            selected: false,
            done,
        };
        let rows = || {
            ModelRc::from(Rc::new(VecModel::from(vec![
                row("task-done", DONE, true),
                row("task-open", OPEN, false),
            ])))
        };
        let view_card = |id: &str, title: &str, done: bool| central_shell::UiViewCard {
            id: id.into(),
            title: title.into(),
            description: "".into(),
            cover: "".into(),
            has_cover: false,
            type_icon: "task".into(),
            show_icon: true,
            status: "".into(),
            priority: "".into(),
            due: "".into(),
            due_label: "".into(),
            tags: Default::default(),
            cover_color: "".into(),
            inline_a: "".into(),
            inline_b: "".into(),
            inline_c: "".into(),
            done,
            overdue: Default::default(),
            priority_color: Default::default(),
            assignee: Default::default(),
            project: Default::default(),
        };
        views.set_owner_id("set-tasks".into());
        views.set_rows(rows());
        views.set_cards(ModelRc::from(Rc::new(VecModel::from(vec![
            view_card("task-done", DONE, true),
            view_card("task-open", OPEN, false),
        ]))));
        views.set_kanban_columns(ModelRc::from(Rc::new(VecModel::from(vec![
            central_shell::UiViewsKanbanColumn {
                key: "Todo".into(),
                color: "blue".into(),
                hidden: false,
                ids_csv: "task-open".into(),
                titles_csv: OPEN.into(),
                cards: ModelRc::from(Rc::new(VecModel::from(vec![row("task-open", OPEN, false)]))),
                details: Default::default(),
            },
            central_shell::UiViewsKanbanColumn {
                key: "Done".into(),
                color: "green".into(),
                hidden: false,
                ids_csv: "task-done".into(),
                titles_csv: DONE.into(),
                cards: ModelRc::from(Rc::new(VecModel::from(vec![row("task-done", DONE, true)]))),
                details: Default::default(),
            },
        ]))));
        views.set_calendar_open_day("2026-12-03".into());
        views.set_calendar_day_rows(rows());

        for layout in ["grid", "list", "gallery", "kanban", "calendar"] {
            views.set_layout(layout.into());
            expect_struck(&window, layout)?;
        }
        Ok(())
    }
}

/// The sidebar's Recent and Favorites, the dashboard's Pinned card and the
/// Ctrl+K search window.
async fn sidebar_dashboard_and_search() -> Result<(), String> {
    {
        let window = open_shell();
        let bridge = window.global::<central_shell::CentralUiBridge>();

        bridge.set_recent_objects(tasks());
        expect_struck(&window, "sidebar Recent")?;

        bridge.set_recent_objects(ModelRc::default());
        let link = |id: &str, title: &str, done: bool| central_shell::UiNavLink {
            id: id.into(),
            title: title.into(),
            detail: "Task".into(),
            done,
        };
        bridge.set_space_favorites(ModelRc::from(Rc::new(VecModel::from(vec![
            link("task-done", DONE, true),
            link("task-open", OPEN, false),
        ]))));
        expect_struck(&window, "sidebar Favorites")?;
        bridge.set_space_favorites(ModelRc::default());

        let dash = window.global::<central_shell::ShlBnt>();
        bridge.set_recent_objects(tasks());
        dash.set_open(true);
        expect_struck(&window, "dashboard Pinned")?;
        dash.set_open(false);
        bridge.set_recent_objects(ModelRc::default());

        let hit = |id: &str, title: &str, done: bool| central_shell::UiSearchHit {
            group: Default::default(),
            object_id: id.into(),
            title: title.into(),
            snippet: "".into(),
            block_id: "".into(),
            space_id: "space-personal-vault".into(),
            type_name: "Task".into(),
            done,
            selected: false,
        };
        bridge.set_search_hits(ModelRc::from(Rc::new(VecModel::from(vec![
            hit("task-done", DONE, true),
            hit("task-open", OPEN, false),
        ]))));
        bridge.set_search_palette_query("p".into());
        bridge.set_search_palette_open(true);
        expect_struck(&window, "search")?;
        Ok(())
    }
}

/// Dewey: `CVS.BLK.140.006.DSK` — a done task is struck through in the space's
/// query views, a set's own views, the sidebar, the dashboard and search.
pub fn cvs_blk_140_006_done_tasks_struck_everywhere() {
    run(async {
        query_views().await?;
        set_views().await?;
        sidebar_dashboard_and_search().await
    });
}

/// Dewey: `CVS.QRY.220.205.DSK` — like Anytype, a set's board shows one card per
/// object in each column, not a comma list of titles.
pub fn cvs_qry_220_205_set_board_card_per_object() {
    run(async {
        let window = open_shell();
        let views = window.global::<central_shell::ViewsUiBridge>();
        let row = |id: &str, title: &str| central_shell::UiViewRow {
            id: id.into(),
            title: title.into(),
            selected: false,
            done: false,
        };
        let column =
            |key: &str, cards: Vec<central_shell::UiViewRow>| central_shell::UiViewsKanbanColumn {
                key: key.into(),
                color: "blue".into(),
                hidden: false,
                ids_csv: "".into(),
                titles_csv: "".into(),
                cards: ModelRc::from(Rc::new(VecModel::from(cards))),
                details: Default::default(),
            };
        views.set_owner_id("set-tasks".into());
        views.set_layout("kanban".into());
        views.set_kanban_columns(ModelRc::from(Rc::new(VecModel::from(vec![
            column(
                "Todo",
                vec![row("a", "Call plumber"), row("b", "Book dentist")],
            ),
            column("Done", vec![row("c", "Pay rent")]),
        ]))));
        let cards = by_label(&window, "CVS.QRY.220.205.DSK");
        let ids: Vec<_> = cards.iter().map(value_of).collect();
        if ids != ["a", "b", "c"] {
            return Err(format!("board cards were {ids:?}"));
        }
        // Cards in one column stack top to bottom and do not overlap.
        let (a, b) = (&cards[0], &cards[1]);
        if b.absolute_position().y < a.absolute_position().y + a.size().height {
            return Err("cards in a column overlap".into());
        }
        if cards[2].absolute_position().x <= a.absolute_position().x {
            return Err("Done column is not right of Todo".into());
        }
        Ok(())
    });
}
