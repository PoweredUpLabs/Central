//! Shared harness for sprint 43 Views UI shell tests (in-process vault, no actor lock).
#![allow(dead_code, unused_imports)]

use std::cell::RefCell;
use std::future::Future;
use std::rc::Rc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use central_shell::{publish_views_session, wire_views_ui, CentralWin11Shell, ViewsUiBridge};
use db_core::{
    ObjectType, PropertyValue, QueryCapability, VaultManager, ViewContext, ViewDef, ViewLayout,
    ViewSortRule,
};
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::{ComponentHandle, Model, SharedString};
use ui_bridge::views::{apply_views_intent, ViewsIntent, ViewsSession};
use ui_bridge::UiIntent;

pub const SPACE: &str = "space-personal-vault";
pub const OWNER_ID: &str = "tasks-type-owner";
pub const VIEW_ID: &str = "v-main";

pub struct ViewsBoot {
    pub dir: tempfile::TempDir,
    pub vault: Rc<RefCell<VaultManager>>,
    pub session: Rc<RefCell<ViewsSession>>,
    pub intent_tx: tokio::sync::mpsc::Sender<UiIntent>,
    pub intent_rx: Rc<RefCell<tokio::sync::mpsc::Receiver<UiIntent>>>,
    pub owner_id: String,
    pub view_id: String,
}

pub fn seed_tasks(vault: &mut VaultManager, count: usize) -> String {
    let owner = vault
        .create_object_with_id(OWNER_ID, SPACE, ObjectType::Task, "Tasks", None)
        .expect("owner");
    for i in 0..count {
        let title = format!("Task {i:02}");
        let status = match i % 4 {
            0 => "Todo",
            1 => "In Progress",
            2 => "Done",
            _ => "Backlog",
        };
        let priority = match i % 5 {
            0 => "High",
            1 => "Urgent",
            2 => "Medium",
            3 => "Low",
            _ => "High",
        };
        let doc = vault
            .create_object(SPACE, ObjectType::Task, &title, Some(status))
            .expect("task");
        vault
            .set_typed_property(
                &doc.id,
                "priority",
                PropertyValue::Select(priority.into()),
                true,
            )
            .expect("priority");
        vault
            .set_typed_property(
                &doc.id,
                "due",
                PropertyValue::DateTime(1_700_000_000_000 + (i as i64) * 86_400_000),
                true,
            )
            .expect("due");
        vault
            .set_typed_property(&doc.id, "score", PropertyValue::Number(i as f64), true)
            .expect("score");
    }
    let mut view = ViewDef::new(VIEW_ID, "All tasks", ViewLayout::Grid);
    view.columns = vec![
        db_core::ViewColumn {
            property_key: "score".into(),
            visible: true,
            width: 120,
            summary: db_core::Summary::Count,
        },
        db_core::ViewColumn {
            property_key: "status".into(),
            visible: true,
            width: 120,
            summary: db_core::Summary::None,
        },
        db_core::ViewColumn {
            property_key: "priority".into(),
            visible: true,
            width: 120,
            summary: db_core::Summary::None,
        },
        db_core::ViewColumn {
            property_key: "due".into(),
            visible: true,
            width: 120,
            summary: db_core::Summary::None,
        },
    ];
    vault.save_view(&owner.id, &view).expect("save view");
    owner.id
}

pub fn boot_views(prepare: impl FnOnce(&mut VaultManager)) -> ViewsBoot {
    let dir = tempfile::tempdir().expect("temp vault");
    let mut vault = VaultManager::init_or_load(dir.path()).expect("vault");
    prepare(&mut vault);
    let owner_id = OWNER_ID.to_string();
    let view_id = VIEW_ID.to_string();
    let mut session = ViewsSession {
        owner_id: owner_id.clone(),
        active_view_id: view_id.clone(),
        ..ViewsSession::default()
    };
    apply_views_intent(
        &mut vault,
        &mut session,
        &ViewsIntent::OpenView {
            owner_id: owner_id.clone(),
            view_id: view_id.clone(),
        },
    )
    .expect("open view");
    let (intent_tx, intent_rx) = tokio::sync::mpsc::channel(64);
    ViewsBoot {
        dir,
        vault: Rc::new(RefCell::new(vault)),
        session: Rc::new(RefCell::new(session)),
        intent_tx,
        intent_rx: Rc::new(RefCell::new(intent_rx)),
        owner_id,
        view_id,
    }
}

pub async fn wait_ms(duration: Duration) {
    enum TimerState {
        Starting,
        Waiting(std::task::Waker),
        Done,
    }
    let state = Rc::new(RefCell::new(TimerState::Starting));
    std::future::poll_fn(move |context| {
        let mut current = state.borrow_mut();
        match *current {
            TimerState::Done => std::task::Poll::Ready(()),
            TimerState::Waiting(_) => std::task::Poll::Pending,
            TimerState::Starting => {
                *current = TimerState::Waiting(context.waker().clone());
                drop(current);
                let state = state.clone();
                slint::Timer::single_shot(duration, move || {
                    let mut current = state.borrow_mut();
                    if let TimerState::Waiting(waker) = &*current {
                        waker.wake_by_ref();
                    }
                    *current = TimerState::Done;
                });
                std::task::Poll::Pending
            }
        }
    })
    .await;
}

pub fn find_label(window: &CentralWin11Shell, label: &str) -> Result<ElementHandle, String> {
    let found: Vec<_> = ElementHandle::find_by_accessible_label(window, label).collect();
    if found.is_empty() {
        return Err(format!("missing {label}"));
    }
    for handle in &found {
        let size = handle.size();
        if size.width >= 8.0 && size.height >= 8.0 {
            return Ok(handle.clone());
        }
    }
    found
        .into_iter()
        .next()
        .ok_or_else(|| format!("missing {label}"))
}

pub fn find_by_value(
    window: &CentralWin11Shell,
    label: &str,
    value: &str,
) -> Result<ElementHandle, String> {
    let found: Vec<_> = ElementHandle::find_by_accessible_label(window, label).collect();
    for handle in found {
        let v = handle.accessible_value().unwrap_or_default().to_string();
        if v == value || v.starts_with(value) || v.contains(value) {
            return Ok(handle);
        }
    }
    Err(format!("no {label} with value containing {value:?}"))
}

pub async fn click_label(window: &CentralWin11Shell, label: &str) -> Result<(), String> {
    let handle = find_label(window, label)?;
    handle.single_click(PointerEventButton::Left).await;
    Ok(())
}

pub async fn click_value(
    window: &CentralWin11Shell,
    label: &str,
    value: &str,
) -> Result<(), String> {
    let handle = find_by_value(window, label, value)?;
    handle.single_click(PointerEventButton::Left).await;
    Ok(())
}

pub fn accessible_value(window: &CentralWin11Shell, label: &str) -> Result<String, String> {
    Ok(find_label(window, label)?
        .accessible_value()
        .unwrap_or_default()
        .to_string())
}

fn pump_intents(
    window: &CentralWin11Shell,
    vault: &Rc<RefCell<VaultManager>>,
    session: &Rc<RefCell<ViewsSession>>,
    intent_rx: &Rc<RefCell<tokio::sync::mpsc::Receiver<UiIntent>>>,
) {
    let mut rx = intent_rx.borrow_mut();
    while let Ok(intent) = rx.try_recv() {
        if let UiIntent::Views(v) = intent {
            let _ = apply_views_intent(&mut vault.borrow_mut(), &mut session.borrow_mut(), &v);
        }
    }
    publish_views_session(window, &session.borrow());
}

pub fn drive_views<F, Fut>(boot: ViewsBoot, body: F)
where
    F: FnOnce(
            CentralWin11Shell,
            Rc<RefCell<VaultManager>>,
            String,
            String,
            Rc<RefCell<ViewsSession>>,
            Rc<RefCell<tokio::sync::mpsc::Receiver<UiIntent>>>,
        ) -> Fut
        + 'static,
    Fut: Future<Output = Result<(), String>> + 'static,
{
    let failure = Rc::new(RefCell::new(String::new()));
    let failure_slot = failure.clone();
    let ViewsBoot {
        dir: _dir,
        vault,
        session,
        intent_tx,
        intent_rx,
        owner_id,
        view_id,
    } = boot;

    slint::spawn_local(async move {
        let outcome: Result<(), String> = async {
            let window = CentralWin11Shell::new().map_err(|err| err.to_string())?;
            publish_views_session(&window, &session.borrow());
            wire_views_ui(&window, intent_tx);
            window.show().map_err(|err| err.to_string())?;
            window
                .window()
                .set_size(slint::LogicalSize::new(1680.0, 1400.0));
            wait_ms(Duration::from_millis(80)).await;
            body(window, vault, owner_id, view_id, session, intent_rx).await
        }
        .await;
        if let Err(err) = outcome {
            *failure_slot.borrow_mut() = err;
        }
        slint::quit_event_loop().expect("quit");
    })
    .expect("spawn");
    slint::run_event_loop().expect("loop");
    let message = failure.borrow().clone();
    if !message.is_empty() {
        panic!("{message}");
    }
}

pub async fn settle(
    window: &CentralWin11Shell,
    vault: &Rc<RefCell<VaultManager>>,
    session: &Rc<RefCell<ViewsSession>>,
    intent_rx: &Rc<RefCell<tokio::sync::mpsc::Receiver<UiIntent>>>,
) {
    wait_ms(Duration::from_millis(50)).await;
    pump_intents(window, vault, session, intent_rx);
    wait_ms(Duration::from_millis(50)).await;
    pump_intents(window, vault, session, intent_rx);
}

pub fn views_of(vault: &VaultManager, owner_id: &str) -> Vec<ViewDef> {
    vault.views_of(owner_id).expect("views_of")
}

pub fn query_titles(vault: &VaultManager, owner_id: &str, view_id: &str) -> Vec<String> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let ctx = ViewContext::now(now);
    let result = vault
        .query_view(
            owner_id,
            view_id,
            &ctx,
            0,
            100,
            Some(&QueryCapability::owner()),
        )
        .expect("query_view");
    result
        .rows
        .into_iter()
        .map(|r| r.title().to_string())
        .collect()
}

pub fn set_draft_sort(window: &CentralWin11Shell, property: &str, descending: bool) {
    let bridge = window.global::<ViewsUiBridge>();
    bridge.set_draft_sort_property(SharedString::from(property));
    bridge.set_draft_sort_descending(descending);
}

pub fn set_draft_filter(
    window: &CentralWin11Shell,
    property: &str,
    condition: &str,
    value: &str,
    join: &str,
) {
    let bridge = window.global::<ViewsUiBridge>();
    bridge.set_draft_filter_property(SharedString::from(property));
    bridge.set_draft_filter_condition(SharedString::from(condition));
    bridge.set_draft_filter_value(SharedString::from(value));
    bridge.set_join_mode(SharedString::from(join));
}

pub fn set_draft_batch(window: &CentralWin11Shell, property: &str, value: &str, mode: &str) {
    let bridge = window.global::<ViewsUiBridge>();
    bridge.set_draft_batch_property(SharedString::from(property));
    bridge.set_draft_batch_value(SharedString::from(value));
    bridge.set_draft_batch_mode(SharedString::from(mode));
}

pub fn set_rename_draft(window: &CentralWin11Shell, name: &str) {
    window
        .global::<ViewsUiBridge>()
        .set_rename_draft(SharedString::from(name));
}

pub fn set_summary_draft(window: &CentralWin11Shell, property: &str, kind: &str) {
    let bridge = window.global::<ViewsUiBridge>();
    bridge.set_draft_summary_property(SharedString::from(property));
    bridge.set_draft_summary_kind(SharedString::from(kind));
}

pub fn views_bridge(window: &CentralWin11Shell) -> ViewsUiBridge<'_> {
    window.global::<ViewsUiBridge>()
}

pub fn selected_row_ids(window: &CentralWin11Shell, limit: usize) -> Vec<String> {
    let rows = views_bridge(window).get_rows();
    let mut ids = Vec::new();
    for i in 0..rows.row_count().min(limit) {
        if let Some(row) = rows.row_data(i) {
            ids.push(row.id.to_string());
        }
    }
    ids
}

pub fn all_row_ids(window: &CentralWin11Shell) -> Vec<String> {
    selected_row_ids(window, usize::MAX)
}

pub fn invoke_select_rows(window: &CentralWin11Shell, ids_csv: &str) {
    views_bridge(window).invoke_select_rows(SharedString::from(ids_csv));
}

pub fn invoke_set_layout(window: &CentralWin11Shell, layout: &str) {
    views_bridge(window).invoke_set_layout(SharedString::from(layout));
}

pub fn invoke_confirm_manual(window: &CentralWin11Shell, ordered_csv: &str) {
    views_bridge(window).invoke_confirm_clear_sort_for_manual(SharedString::from(ordered_csv));
}

pub fn set_active_view_id(window: &CentralWin11Shell, view_id: &str) {
    views_bridge(window).set_active_view_id(SharedString::from(view_id));
}

pub fn set_selected_ids_csv(window: &CentralWin11Shell, ids_csv: &str) {
    views_bridge(window).set_selected_ids_csv(SharedString::from(ids_csv));
}

pub fn row_count(window: &CentralWin11Shell) -> usize {
    views_bridge(window).get_rows().row_count()
}

pub fn _keep_sort_rule() -> ViewSortRule {
    ViewSortRule {
        property_key: "status".into(),
        descending: false,
        empty_last: true,
    }
}
