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
use slint::ComponentHandle;

pub fn run<Fut>(check: impl FnOnce() -> Fut + 'static)
where
    Fut: Future<Output = Result<(), String>> + 'static,
{
    i_slint_backend_testing::init_integration_test_with_system_time();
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

fn label(window: &central_shell::CentralWin11Shell, id: &str) -> Result<ElementHandle, String> {
    let found: Vec<_> = dewey_select(window, id).into_iter().collect();
    if found.len() != 1 {
        return Err(format!("{id} matches {}", found.len()));
    }
    found.into_iter().next().ok_or_else(|| format!("missing {id}"))
}

pub fn expect_value(
    window: &central_shell::CentralWin11Shell,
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

pub async fn click_id(window: &central_shell::CentralWin11Shell, id: &str) -> Result<(), String> {
    let found: Vec<_> = ElementHandle::find_by_element_id(window, id).collect();
    if found.len() != 1 {
        return Err(format!("{id} matches {}", found.len()));
    }
    found[0].single_click(PointerEventButton::Left).await;
    Ok(())
}

fn open_shell() -> Result<central_shell::CentralWin11Shell, String> {
    let window = central_shell::CentralWin11Shell::new().map_err(|err| err.to_string())?;
    window.show().map_err(|err| err.to_string())?;
    window
        .window()
        .set_size(slint::LogicalSize::new(1680.0, 1100.0));
    Ok(window)
}

pub async fn view_tab_switcher() -> Result<(), String> {
    let window = open_shell()?;
    expect_value(&window, "CVS.QRY.010.001.DSK", "table")?;
    click_id(&window, "CvsQueryViews::qry-tab-kanban").await?;
    expect_value(&window, "CVS.QRY.010.001.DSK", "kanban")?;
    click_id(&window, "CvsQueryViews::qry-tab-timeline").await?;
    expect_value(&window, "CVS.QRY.010.001.DSK", "timeline")?;
    click_id(&window, "CvsQueryViews::qry-tab-gallery").await?;
    expect_value(&window, "CVS.QRY.010.001.DSK", "gallery")?;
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

pub async fn status_filter_bar() -> Result<(), String> {
    let window = open_shell()?;
    expect_value(&window, "CVS.QRY.110.201.DSK", "All")?;
    click_id(&window, "CvsQueryViews::qry-filter-done").await?;
    expect_value(&window, "CVS.QRY.110.201.DSK", "Done")
}

pub async fn sort_toggle() -> Result<(), String> {
    let window = open_shell()?;
    expect_value(&window, "CVS.QRY.110.202.DSK", "desc")?;
    click_id(&window, "CvsQueryViews::qry-sort-toggle").await?;
    expect_value(&window, "CVS.QRY.110.202.DSK", "asc")?;
    if window
        .global::<central_shell::CentralUiBridge>()
        .get_sort_descending()
    {
        Err("sort stayed descending".to_string())
    } else {
        Ok(())
    }
}

pub async fn group_by_control() -> Result<(), String> {
    let window = open_shell()?;
    expect_value(&window, "CVS.QRY.110.203.DSK", "status")?;
    click_id(&window, "CvsQueryViews::qry-group-by").await?;
    expect_value(&window, "CVS.QRY.110.203.DSK", "priority")?;
    click_id(&window, "CvsQueryViews::qry-group-by").await?;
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
    let found: Vec<_> =
        ElementHandle::find_by_element_id(&window, "CvsQueryViews::query-title-input").collect();
    if found.len() != 1 {
        return Err(format!(
            "query-title-input matches {}",
            found.len()
        ));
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
    if value != "Backlog|Todo|In Progress|Done" {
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
    expect_value(&window, "CVS.QRY.220.202.DSK", "|Todo")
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
    expect_value(&window, "CVS.QRY.420.001.DSK", "540")?;
    click_id(&window, "CvsQueryViews::qry-clock-hour-6").await?;
    expect_value(&window, "CVS.QRY.420.001.DSK", "360")?;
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
