//! Shared shell driver for CVS.QRY accessible-label checks.
//!
//! Included by one integration-test crate per Dewey id. The Slint testing
//! backend starts a single event loop per process.
#![allow(dead_code)]

use std::cell::RefCell;
use std::future::Future;
use std::rc::Rc;

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::{ComponentHandle, ModelRc, VecModel};

pub fn run<Fut>(check: impl FnOnce() -> Fut + 'static)
where
    Fut: Future<Output = Result<(), String>> + 'static,
{
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let failure = Rc::new(RefCell::new(String::new()));
    let failure_slot = failure.clone();
    slint::spawn_local(async move {
        if let Err(message) = check().await {
            *failure_slot.borrow_mut() = message;
        }
        let _ = slint::quit_event_loop();
    })
    .expect("spawn shell test");
    slint::run_event_loop().expect("event loop");
    assert!(failure.borrow().is_empty(), "{}", failure.borrow());
}

fn label(window: &central_shell::CentralShell, id: &str) -> Result<ElementHandle, String> {
    let found: Vec<_> = dewey_select(window, id).into_iter().collect();
    if found.len() != 1 {
        return Err(format!("{id} matches {}", found.len()));
    }
    found
        .into_iter()
        .next()
        .ok_or_else(|| format!("missing {id}"))
}

pub fn expect_value(
    window: &central_shell::CentralShell,
    id: &str,
    expected: &str,
) -> Result<(), String> {
    let value = label(window, id)?
        .accessible_value()
        .map(|text| text.to_string())
        .unwrap_or_default();
    if value == expected {
        Ok(())
    } else {
        Err(format!("{id} value {value:?} != {expected:?}"))
    }
}

pub async fn click_id(window: &central_shell::CentralShell, id: &str) -> Result<(), String> {
    let found: Vec<_> = ElementHandle::find_by_element_id(window, id).collect();
    if found.len() != 1 {
        return Err(format!("{id} matches {}", found.len()));
    }
    found[0].single_click(PointerEventButton::Left).await;
    Ok(())
}

fn open_shell() -> Result<central_shell::CentralShell, String> {
    let window = central_shell::CentralShell::new().map_err(|err| err.to_string())?;
    window.show().map_err(|err| err.to_string())?;
    window
        .window()
        .set_size(slint::LogicalSize::new(1680.0, 1100.0));
    Ok(window)
}

/// Click the one element a Dewey selector names (`CODE@value`, `CODE#role`).
pub async fn click_sel(window: &central_shell::CentralShell, key: &str) -> Result<(), String> {
    label(window, key)?
        .single_click(PointerEventButton::Left)
        .await;
    Ok(())
}

fn absent(window: &central_shell::CentralShell, key: &str) -> Result<(), String> {
    let found = dewey_select(window, key);
    if found.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{key} is on the page ({} found); it belongs in a menu",
            found.len()
        ))
    }
}

pub async fn view_tab_switcher() -> Result<(), String> {
    let window = open_shell()?;
    let tabs = "CVS.QRY.010.001.DSK#tablist";
    expect_value(&window, tabs, "table")?;
    click_id(&window, "CvsQueryViews::qry-tab-kanban").await?;
    expect_value(&window, tabs, "kanban")?;
    click_id(&window, "CvsQueryViews::qry-tab-timeline").await?;
    expect_value(&window, tabs, "timeline")?;
    click_id(&window, "CvsQueryViews::qry-tab-gallery").await?;
    expect_value(&window, tabs, "gallery")?;
    click_id(&window, "CvsQueryViews::qry-tab-table").await?;
    let tab = window
        .global::<central_shell::CentralUiBridge>()
        .get_active_view_tab()
        .to_string();
    if tab == "table" {
        Ok(())
    } else {
        Err(format!("active view tab stayed {tab:?}"))
    }
}

pub async fn new_view_button() -> Result<(), String> {
    let window = open_shell()?;
    expect_value(&window, "CVS.QRY.010.201.DSK", "new")?;
    click_id(&window, "CvsQueryViews::qry-new-view").await?;
    expect_value(&window, "CVS.QRY.010.201.DSK", "Task view")?;
    let count = window
        .global::<central_shell::CentralUiBridge>()
        .get_saved_view_count();
    if count == 1 {
        Ok(())
    } else {
        Err(format!("saved view count was {count}"))
    }
}

/// The status filter lives in the Filter menu (Anytype view bar), not on the page.
pub async fn status_filter_bar() -> Result<(), String> {
    let window = open_shell()?;
    absent(&window, "CVS.QRY.110.201.DSK")?;
    click_sel(&window, "CVS.QRY.110.204.DSK@menu:filter").await?;
    expect_value(&window, "CVS.QRY.110.201.DSK#text", "All")?;
    click_sel(&window, "CVS.QRY.110.201.DSK@status:Done").await?;
    expect_value(&window, "CVS.QRY.110.201.DSK#text", "Done")?;
    let status = window
        .global::<central_shell::CentralUiBridge>()
        .get_status_filter()
        .to_string();
    if status != "Done" {
        return Err(format!("status filter stayed {status:?}"));
    }
    window
        .global::<central_shell::ViewsUiBridge>()
        .set_needs_source(true);
    expect_value(&window, "ENG.VLT.320.262.COR@task", "task")?;
    click_sel(&window, "ENG.VLT.320.262.COR@note,task").await?;
    Ok(())
}

/// Newest / oldest first lives in the Sort menu.
pub async fn sort_toggle() -> Result<(), String> {
    let window = open_shell()?;
    absent(&window, "CVS.QRY.110.202.DSK")?;
    click_sel(&window, "CVS.QRY.120.201.DSK@menu:sort").await?;
    expect_value(&window, "CVS.QRY.110.202.DSK#text", "desc")?;
    click_sel(&window, "CVS.QRY.110.202.DSK@sort:asc").await?;
    expect_value(&window, "CVS.QRY.110.202.DSK#text", "asc")?;
    if window
        .global::<central_shell::CentralUiBridge>()
        .get_sort_descending()
    {
        Err("sort stayed descending".to_string())
    } else {
        Ok(())
    }
}

/// Group by lives in the view settings menu ("⋯").
pub async fn group_by_control() -> Result<(), String> {
    let window = open_shell()?;
    absent(&window, "CVS.QRY.110.203.DSK")?;
    click_sel(&window, "CVS.QRY.120.202.DSK@menu:view").await?;
    expect_value(&window, "CVS.QRY.110.203.DSK#text", "status")?;
    click_sel(&window, "CVS.QRY.110.203.DSK@group:priority").await?;
    expect_value(&window, "CVS.QRY.110.203.DSK#text", "priority")?;
    click_sel(&window, "CVS.QRY.110.203.DSK@group:none").await?;
    let group = window
        .global::<central_shell::CentralUiBridge>()
        .get_group_by()
        .to_string();
    if group == "none" {
        Ok(())
    } else {
        Err(format!("group-by stayed {group:?}"))
    }
}

fn rect(window: &central_shell::CentralShell, key: &str) -> Result<(f32, f32, f32, f32), String> {
    let handle = label(window, key)?;
    let pos = handle.absolute_position();
    let size = handle.size();
    Ok((pos.x, pos.y, size.width, size.height))
}

fn open_menu(window: &central_shell::CentralShell) -> String {
    window
        .global::<central_shell::ViewsUiBridge>()
        .get_open_menu()
        .to_string()
}

/// Anytype view bar: tabs, "+", Filter, Sort, View settings and New sit in one
/// 28px row; the old filter, sort, group and view-action rows are not on the page;
/// each menu floats under the bar's right end and closes on a click outside.
pub async fn anytype_view_bar_layout() -> Result<(), String> {
    let window = open_shell()?;

    for key in [
        "CVS.QRY.110.201.DSK",
        "CVS.QRY.110.202.DSK",
        "CVS.QRY.110.203.DSK",
        "CVS.QRY.110.205.DSK",
        "CVS.QRY.120.203.DSK",
        "CVS.QRY.130.101.DSK",
        "CVS.QRY.280.101.DSK",
        "CVS.QRY.280.201.DSK",
        "CVS.QRY.120.202.DSK@rename",
        "CVS.QRY.120.202.DSK@duplicate",
        "CVS.QRY.120.202.DSK@reorder",
        "CVS.QRY.120.202.DSK@delete*",
        "CVS.QRY.110.204.DSK@add*",
    ] {
        absent(&window, key)?;
    }

    let row = [
        "CVS.QRY.010.001.DSK@tab:table",
        "CVS.QRY.010.201.DSK",
        "CVS.QRY.110.204.DSK@menu:filter",
        "CVS.QRY.120.201.DSK@menu:sort",
        "CVS.QRY.120.202.DSK@menu:view",
        "CVS.QRY.010.202.DSK@new",
    ];
    let rects: Vec<_> = row
        .iter()
        .map(|key| rect(&window, key))
        .collect::<Result<_, _>>()?;
    let mid = |r: &(f32, f32, f32, f32)| r.1 + r.3 / 2.0;
    for (key, r) in row.iter().zip(&rects) {
        if (mid(r) - mid(&rects[0])).abs() > 2.0 {
            return Err(format!(
                "{key} is off the bar row: centre {} vs {}",
                mid(r),
                mid(&rects[0])
            ));
        }
        if (r.3 - 28.0).abs() > 1.0 {
            return Err(format!("{key} is {}px tall, bar controls are 28px", r.3));
        }
    }
    for pair in rects.windows(2).zip(row.windows(2)) {
        let ((a, b), (ka, kb)) = ((&pair.0[0], &pair.0[1]), (pair.1[0], pair.1[1]));
        if b.0 < a.0 + a.2 - 0.5 {
            return Err(format!("{kb} should sit right of {ka}"));
        }
    }
    let (filter, new) = (&rects[2], &rects[5]);
    if filter.0 - (rects[1].0 + rects[1].2) < 100.0 {
        return Err("filter, sort and view buttons should sit at the bar's right end".into());
    }
    let bar_bottom = rects[0].1 + rects[0].3;

    // Filter menu floats under the bar, right-aligned with New.
    click_sel(&window, "CVS.QRY.110.204.DSK@menu:filter").await?;
    if open_menu(&window) != "filter" {
        return Err(format!("filter button opened {:?}", open_menu(&window)));
    }
    let heading = rect(&window, "CVS.QRY.110.201.DSK#text")?;
    if heading.1 < bar_bottom {
        return Err(format!(
            "filter menu at y {} overlaps the bar (bottom {bar_bottom})",
            heading.1
        ));
    }
    let new_right = new.0 + new.2;
    let item = rect(&window, "CVS.QRY.110.201.DSK@status:Done")?;
    if (item.0 + item.2) > new_right + 1.0 || new_right - (item.0 + item.2) > 24.0 {
        return Err(format!(
            "filter menu right edge {} should line up with New ({new_right})",
            item.0 + item.2
        ));
    }

    // The sort button switches straight to the sort menu.
    click_sel(&window, "CVS.QRY.120.201.DSK@menu:sort").await?;
    if open_menu(&window) != "sort" {
        return Err(format!("sort button left {:?} open", open_menu(&window)));
    }
    absent(&window, "CVS.QRY.110.201.DSK")?;
    label(&window, "CVS.QRY.110.202.DSK#text")?;

    // A click outside the menu (on the table header) closes it.
    click_sel(&window, "CVS.QRY.210.201.DSK").await?;
    if !open_menu(&window).is_empty() {
        return Err(format!("outside click left {:?} open", open_menu(&window)));
    }
    absent(&window, "CVS.QRY.110.202.DSK")
}

pub async fn table_grid() -> Result<(), String> {
    let window = open_shell()?;
    let grid = label(&window, "CVS.QRY.210.201.DSK")?;
    let value = grid
        .accessible_value()
        .map(|text| text.to_string())
        .unwrap_or_default();
    if value != "columns:title,status,priority,updated" {
        return Err(format!("table columns were {value:?}"));
    }
    if grid.size().width > 100.0 {
        Ok(())
    } else {
        Err(format!("table header width {}", grid.size().width))
    }
}

pub async fn inline_title_edit() -> Result<(), String> {
    let window = open_shell()?;
    window
        .global::<central_shell::CentralUiBridge>()
        .set_query_objects(ModelRc::from(Rc::new(VecModel::from(vec![
            central_shell::UiObjectCard {
                id: "task-inline".into(),
                space_id: "space-personal-vault".into(),
                title: "Weekly review".into(),
                type_key: "task".into(),
                type_name: "Task".into(),
                status: "Backlog".into(),
                priority: "Medium".into(),
                updated_at_label: "just now".into(),
                summary_props: String::new().into(),
                is_private: true,
                start_minute_24h: 540,
                duration_minutes: 60,
                thumbnail_cid: "".into(),
                thumbnail_bytes: 0,
                is_done: false,
            },
        ]))));
    let found: Vec<_> =
        ElementHandle::find_by_element_id(&window, "CvsQueryViews::query-title-input").collect();
    if found.len() != 1 {
        return Err(format!("query-title-input matches {}", found.len()));
    }
    let label_text = found[0]
        .accessible_label()
        .map(|text| text.to_string())
        .unwrap_or_default();
    if label_text != "CVS.QRY.210.202.DSK" {
        return Err(format!("title input label {label_text:?}"));
    }
    if found[0].size().width > 40.0 {
        Ok(())
    } else {
        Err(format!("title input width {}", found[0].size().width))
    }
}

pub async fn kanban_columns() -> Result<(), String> {
    let window = open_shell()?;
    click_id(&window, "CvsQueryViews::qry-tab-kanban").await?;
    let board = label(&window, "CVS.QRY.220.201.DSK")?;
    let value = board
        .accessible_value()
        .map(|text| text.to_string())
        .unwrap_or_default();
    if value != "Backlog|Design|To do|In progress|Done" {
        return Err(format!("kanban lanes were {value:?}"));
    }
    if board.size().width > 100.0 {
        Ok(())
    } else {
        Err(format!("kanban board width {}", board.size().width))
    }
}

pub async fn kanban_move_status() -> Result<(), String> {
    let window = open_shell()?;
    click_id(&window, "CvsQueryViews::qry-tab-kanban").await?;
    click_id(&window, "CvsQueryViews::qry-move-card").await?;
    expect_value(&window, "CVS.QRY.220.202.DSK", "|To do")
}

pub async fn timeline_grid() -> Result<(), String> {
    let window = open_shell()?;
    click_id(&window, "CvsQueryViews::qry-tab-timeline").await?;
    let grid = label(&window, "CVS.QRY.230.201.DSK")?;
    let value = grid
        .accessible_value()
        .map(|text| text.to_string())
        .unwrap_or_default();
    if value != "hours:24" {
        return Err(format!("timeline value {value:?}"));
    }
    if grid.size().height > 40.0 {
        Ok(())
    } else {
        Err(format!("timeline height {}", grid.size().height))
    }
}

pub async fn gallery_grid() -> Result<(), String> {
    let window = open_shell()?;
    click_id(&window, "CvsQueryViews::qry-tab-gallery").await?;
    expect_value(&window, "CVS.QRY.240.101.DSK", "cards:0")
}

pub async fn gallery_thumbnail_slot() -> Result<(), String> {
    let window = open_shell()?;
    click_id(&window, "CvsQueryViews::qry-tab-gallery").await?;
    expect_value(&window, "CVS.QRY.240.102.DSK", "|0")
}

pub async fn radial_clock() -> Result<(), String> {
    let window = open_shell()?;
    click_id(&window, "CvsQueryViews::qry-tab-timeline").await?;
    expect_value(&window, "CVS.QRY.420.001.DSK#slider", "540")?;
    click_id(&window, "CvsQueryViews::qry-clock-hour-6").await?;
    expect_value(&window, "CVS.QRY.420.001.DSK#slider", "360")?;
    let minute = window
        .global::<central_shell::CentralUiBridge>()
        .get_clock_minute_24h();
    if minute == 360 {
        Ok(())
    } else {
        Err(format!("clock minute was {minute}"))
    }
}

include!("../support/dewey_select.rs");
