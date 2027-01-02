//! Dewey: `CVS.SCM.010.003.DSK` (Type page, Figma 1678:10544) and `SHL.RAL.230.002.DSK`
//! (Property page with Property options, Figma 1678:11337), on a real vault: every object
//! of a type as a grid, its property columns shown and hidden (#736), a property's page
//! with its options added, moved, deleted and duplicated beside it, by mouse and by
//! keyboard, at the default and the smallest window (#677, #679).

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use central_shell::{
    bind_snapshot_to_slint, spawn_backend_bridge_actor, wire_schema_ui,
    wire_ui_callbacks_to_bridge, CentralShell, CentralUiBridge, SchemaUiBridge, SettingsUiBridge,
    ViewsUiBridge,
};
use db_core::{ObjectLayout, ObjectType, PropertyFormat, VaultManager};
use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, Model, SharedString};
use ui_bridge::create_ui_bridge_channels;

const SPACE: &str = "space-personal-vault";
const TYPE_PAGE: &str = "CVS.SCM.010.003.DSK#groupbox";
const PROPERTY_PAGE: &str = "SHL.RAL.230.002.DSK#groupbox";
const PANEL: &str = "CVS.SCM.230.101.DSK#groupbox";

async fn wait_ms(ms: u64) {
    let done = Rc::new(std::cell::Cell::new(false));
    let set = done.clone();
    let mut armed = false;
    std::future::poll_fn(move |context| {
        if done.get() {
            return std::task::Poll::Ready(());
        }
        if !armed {
            armed = true;
            let waker = context.waker().clone();
            let set = set.clone();
            slint::Timer::single_shot(Duration::from_millis(ms), move || {
                set.set(true);
                waker.wake_by_ref();
            });
        }
        std::task::Poll::Pending
    })
    .await
}

fn press(window: &CentralShell, text: impl Into<SharedString>) {
    let text = text.into();
    let window = window.window();
    window.dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    window.dispatch_event(WindowEvent::KeyReleased { text });
}

fn one(window: &CentralShell, key: &str) -> ElementHandle {
    let found = dewey_select(window, key);
    assert_eq!(found.len(), 1, "expected one {key}, found {}", found.len());
    found.into_iter().next().expect(key)
}

fn shows(window: &CentralShell, key: &str) -> bool {
    !dewey_select(window, key).is_empty()
}

async fn click(window: &CentralShell, key: &str) {
    one(window, key)
        .single_click(PointerEventButton::Left)
        .await;
}

/// Waits for `ready`, up to four seconds.
async fn until(what: &str, ready: impl Fn() -> bool) {
    for _ in 0..80 {
        if ready() {
            return;
        }
        wait_ms(50).await;
    }
    panic!("never happened: {what}");
}

fn columns(window: &CentralShell) -> Vec<String> {
    window
        .global::<ViewsUiBridge>()
        .get_grid_columns()
        .iter()
        .map(|header| header.name.to_string())
        .collect()
}

fn rows(window: &CentralShell) -> Vec<String> {
    let mut titles: Vec<String> = window
        .global::<ViewsUiBridge>()
        .get_rows()
        .iter()
        .map(|row| row.title.to_string())
        .collect();
    titles.sort();
    titles
}

/// The names in the panel's option list, top to bottom.
fn options(window: &CentralShell) -> Vec<String> {
    dewey_select(window, "CVS.SCM.230.209.DSK#listitem")
        .iter()
        .map(|row| {
            let value = row.accessible_value().unwrap_or_default().to_string();
            value.trim_start_matches("option:").to_string()
        })
        .collect()
}

/// Opens Settings at one of its tabs, as its rail does.
async fn settings(window: &CentralShell, tab: &str) {
    window
        .global::<SettingsUiBridge>()
        .set_settings_tab(tab.into());
    window
        .global::<CentralUiBridge>()
        .set_settings_modal_open(true);
    wait_ms(150).await;
}

struct Seeded {
    kind: String,
    mood: String,
}

async fn type_page(window: &CentralShell, kind: &str) {
    let views = window.global::<ViewsUiBridge>();
    settings(window, "types").await;
    click(window, &format!("CVS.SCM.010.003.DSK@open:{kind}#button")).await;
    until("the type's page opens", || {
        shows(window, TYPE_PAGE) && rows(window).len() == 3
    })
    .await;
    assert!(!window.global::<CentralUiBridge>().get_settings_modal_open());
    assert_eq!(rows(window), ["Bank", "Post office", "Tailor"]);
    assert_eq!(views.get_page_title(), "Errands");
    assert!(
        views.get_page_subtitle().starts_with("3 objects"),
        "{}",
        views.get_page_subtitle()
    );

    // The frame's sizes: a 66px header, 40px tools with the view's name among them.
    assert_eq!(one(window, TYPE_PAGE).size().height, 66.0);
    let tune = one(window, "CVS.QRY.410.203.DSK@menu:properties#button");
    assert_eq!((tune.size().width, tune.size().height), (40.0, 40.0));

    // #736: hide a column by mouse, then bring it back by keyboard.
    assert!(
        columns(window).contains(&"Mood".into()),
        "{:?}",
        columns(window)
    );
    tune.single_click(PointerEventButton::Left).await;
    until("the Properties menu", || {
        shows(window, "CVS.QRY.410.203.DSK@mood:on")
    })
    .await;
    click(window, "CVS.QRY.410.203.DSK@mood:on").await;
    until("Mood is hidden", || {
        !columns(window).contains(&"Mood".into())
    })
    .await;
    press(window, Key::Escape);
    until("the menu closes", || views.get_open_menu().is_empty()).await;

    // Reset shows the type's own columns again.
    click(window, "CVS.SCM.010.003.DSK@reset#button").await;
    until("Mood is back", || columns(window).contains(&"Mood".into())).await;

    // New makes one of this type.
    click(window, "CVS.QRY.010.202.DSK@create#button").await;
    until("a fourth errand", || rows(window).len() == 4).await;

    // Edit type opens its panel beside the page, which stays.
    click(window, "SHL.RAL.250.001.DSK@open#button").await;
    until("Editing type opens", || {
        window.global::<SchemaUiBridge>().get_type_editor_open()
    })
    .await;
    assert!(shows(window, TYPE_PAGE));
    window
        .global::<SchemaUiBridge>()
        .set_type_editor_open(false);

    // The smallest window keeps every tool on the page.
    window
        .window()
        .set_size(slint::LogicalSize::new(800.0, 600.0));
    wait_ms(150).await;
    for key in [
        "CVS.SCM.010.003.DSK@reset#button",
        "SHL.RAL.250.001.DSK@open#button",
        "CVS.QRY.410.203.DSK@menu:properties#button",
        "CVS.QRY.010.202.DSK@new#button",
    ] {
        let tool = one(window, key);
        let right = tool.absolute_position().x + tool.size().width;
        assert!(right <= 800.0, "{key} ends at {right}");
    }
    window
        .window()
        .set_size(slint::LogicalSize::new(1440.0, 900.0));
    wait_ms(150).await;
}

async fn type_page_by_keyboard(window: &CentralShell) {
    let views = window.global::<ViewsUiBridge>();
    // From Reset: Templates, Edit type, the view's name, search, layout, filter, sort,
    // view settings, then the properties. Each menu gives the keyboard back to its button.
    click(window, "CVS.SCM.010.003.DSK@reset#button").await;
    for (tabs, menu) in [
        (3, "views_list"),
        (2, "layout"),
        (1, "filter"),
        (1, "sort"),
        (1, "view_settings"),
        (1, "properties"),
    ] {
        for _ in 0..tabs {
            press(window, Key::Tab);
        }
        press(window, Key::Return);
        until(menu, || views.get_open_menu() == menu).await;
        wait_ms(50).await;
        press(window, Key::Escape);
        until("Escape closes it", || views.get_open_menu().is_empty()).await;
        wait_ms(50).await;
    }
    press(window, Key::Return);
    until("the properties again", || {
        views.get_open_menu() == "properties"
    })
    .await;
    wait_ms(50).await;
    let properties: Vec<_> = views.get_grid_properties().iter().collect();
    let place = properties
        .iter()
        .position(|property| property.key == "mood")
        .expect("mood is listed");
    for _ in 0..=place {
        press(window, Key::Tab);
    }
    press(window, " ");
    until("Space hides Mood", || {
        !columns(window).contains(&"Mood".into())
    })
    .await;
    press(window, Key::Escape);
    until("Escape closes the menu", || {
        views.get_open_menu().is_empty()
    })
    .await;
    press(window, Key::Return);
    until("the keyboard is back on its button", || {
        views.get_open_menu() == "properties"
    })
    .await;
    press(window, Key::Escape);
    wait_ms(50).await;
}

async fn property_page(window: &CentralShell, seeded: &Seeded, vault: &Arc<Mutex<VaultManager>>) {
    let schema = window.global::<SchemaUiBridge>();
    let stored = |id: &str| -> Vec<String> {
        vault
            .lock()
            .unwrap()
            .option_objects(id)
            .unwrap()
            .iter()
            .map(db_core::model::option_name)
            .collect()
    };
    settings(window, "properties").await;
    click(
        window,
        &format!("SHL.SET.080.007.DSK@{}|user#button", seeded.mood),
    )
    .await;
    until("the property's page opens", || {
        shows(window, PROPERTY_PAGE) && shows(window, PANEL)
    })
    .await;
    until("everything that has a mood", || {
        rows(window).contains(&"On this note only".into())
    })
    .await;
    assert!(rows(window).contains(&"Bank".into()));
    assert!(!rows(window).contains(&"Has no mood".into()));

    // The options sit in the right rail's place, beside the live page.
    assert!(schema.get_property_docked());
    let panel = one(window, PANEL);
    let rail = window.global::<CentralUiBridge>().get_right_rail_width();
    assert_eq!(panel.size().width, rail);
    assert_eq!(panel.absolute_position().x, 1440.0 - rail);
    let page = one(window, PROPERTY_PAGE);
    assert!(page.absolute_position().x + page.size().width <= 1440.0 - rail);
    assert_eq!(options(window), ["Calm", "Busy", "Tired"]);

    // Move by keyboard: the handle under the keyboard goes up, and keeps the keyboard.
    let tired = dewey_select(window, "CVS.SCM.230.209.DSK@move:*#button")
        .into_iter()
        .nth(2)
        .expect("third handle");
    tired.single_click(PointerEventButton::Left).await;
    press(window, Key::UpArrow);
    until("Tired is second", || {
        options(window) == ["Calm", "Tired", "Busy"]
    })
    .await;
    wait_ms(50).await;
    press(window, Key::UpArrow);
    until("Tired is first", || {
        options(window) == ["Tired", "Calm", "Busy"]
    })
    .await;
    assert_eq!(stored(&seeded.mood), ["Tired", "Calm", "Busy"]);

    // Drag the first below the last.
    let handles = dewey_select(window, "CVS.SCM.230.209.DSK@move:*#button");
    let (from, to) = (
        handles[0].absolute_position(),
        handles[2].absolute_position(),
    );
    let at = |y: f32| slint::LogicalPosition::new(from.x + 10.0, y + 14.0);
    let w = window.window();
    w.dispatch_event(WindowEvent::PointerMoved {
        position: at(from.y),
    });
    w.dispatch_event(WindowEvent::PointerPressed {
        position: at(from.y),
        button: PointerEventButton::Left,
    });
    for step in 1..=4 {
        w.dispatch_event(WindowEvent::PointerMoved {
            position: at(from.y + (to.y - from.y) * step as f32 / 4.0),
        });
        wait_ms(20).await;
    }
    w.dispatch_event(WindowEvent::PointerReleased {
        position: at(to.y),
        button: PointerEventButton::Left,
    });
    until("Tired is last", || {
        options(window) == ["Calm", "Busy", "Tired"]
    })
    .await;

    // Add one with the keyboard alone once the popover is open.
    dewey_select(window, "CVS.SCM.230.211.DSK@open#button")
        .last()
        .expect("Add option")
        .single_click(PointerEventButton::Left)
        .await;
    wait_ms(100).await;
    for letter in ["Z", "e", "n"] {
        press(window, letter);
    }
    press(window, Key::Return);
    until("Zen is added", || {
        options(window) == ["Calm", "Busy", "Tired", "Zen"]
    })
    .await;
    assert!(!schema.get_add_option_popover_open());

    // Escape leaves the popover but not the panel.
    dewey_select(window, "CVS.SCM.230.211.DSK@open#button")[0]
        .single_click(PointerEventButton::Left)
        .await;
    wait_ms(100).await;
    press(window, Key::Escape);
    until("the popover closes", || {
        !schema.get_add_option_popover_open()
    })
    .await;
    assert!(schema.get_property_editor_open());

    // Delete one.
    dewey_select(window, "CVS.SCM.230.209.DSK@delete:*#button")[1]
        .single_click(PointerEventButton::Left)
        .await;
    until("Busy is gone", || {
        options(window) == ["Calm", "Tired", "Zen"]
    })
    .await;

    // Duplicate opens the copy's own page, with the same options and nothing on it yet.
    click(window, "SHL.RAL.260.204.DSK@duplicate#button").await;
    until("the copy's page", || {
        window.global::<ViewsUiBridge>().get_page_title() == "Mood copy"
    })
    .await;
    assert_ne!(schema.get_property_edit_id(), seeded.mood.as_str());
    assert!(schema.get_property_docked());
    assert_eq!(options(window), ["Calm", "Tired", "Zen"]);
    assert!(rows(window).is_empty());

    // Renamed here, the page's title follows.
    schema.invoke_property_edit_rename("Spirits".into());
    until("the new name on the page", || {
        window.global::<ViewsUiBridge>().get_page_title() == "Spirits"
    })
    .await;

    // Escape closes the options; the page stays and offers them again.
    press(window, Key::Escape);
    until("the options close", || !schema.get_property_editor_open()).await;
    assert!(shows(window, PROPERTY_PAGE));
    click(window, "SHL.RAL.260.001.DSK@open#button").await;
    until("they open again", || schema.get_property_docked()).await;

    // In the smallest window they sit beside the page, and Save stays in reach.
    window
        .window()
        .set_size(slint::LogicalSize::new(800.0, 600.0));
    wait_ms(150).await;
    let panel = one(window, PANEL);
    assert!(panel.absolute_position().x + panel.size().width <= 800.0);
    window
        .window()
        .set_size(slint::LogicalSize::new(1440.0, 900.0));
    wait_ms(150).await;

    // Back leaves for the page before, and takes the options with it.
    window
        .global::<CentralUiBridge>()
        .invoke_open_schema_page(SharedString::from(seeded.kind.as_str()));
    until("the type's page again", || shows(window, TYPE_PAGE)).await;
    assert!(!schema.get_property_editor_open());

    // Open as object shows the property in the editor.
    schema.invoke_property_page(SharedString::from(seeded.mood.as_str()));
    until("the property's page again", || schema.get_property_docked()).await;
    click(window, "SHL.RAL.260.203.DSK@open#button").await;
    until("the property as an object", || {
        window.global::<CentralUiBridge>().get_active_object().id == seeded.mood.as_str()
    })
    .await;
    assert!(!schema.get_property_editor_open());
}

fn seed(vault: &VaultManager) -> Seeded {
    let kind = vault
        .create_type_object(SPACE, "errand", "Errand", "Errands", ObjectLayout::Task)
        .expect("type");
    let mood = vault
        .create_property_object(SPACE, "mood", "Mood", PropertyFormat::Select)
        .expect("property");
    for (name, color) in [("Calm", "blue"), ("Busy", "red"), ("Tired", "gray")] {
        vault
            .create_option_object(&mood.id, name, color)
            .expect("option");
    }
    vault
        .attach_property_to_type_object(SPACE, "errand", &mood.id)
        .expect("on the type");
    let errand = vault.resolve_type_from_key(SPACE, "errand");
    for title in ["Bank", "Post office", "Tailor"] {
        vault
            .create_object(SPACE, errand.clone(), title, None)
            .expect("errand");
    }
    let loose = vault
        .create_object(SPACE, ObjectType::Note, "On this note only", None)
        .expect("note");
    vault
        .set_object_property(&loose.id, "mood", "select", "Calm", true)
        .expect("mood");
    vault
        .create_object(SPACE, ObjectType::Note, "Has no mood", None)
        .expect("note");
    Seeded {
        kind: kind.id,
        mood: mood.id,
    }
}

pub fn cvs_scm_010_003_type_and_property_pages() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    let seeded = seed(&vault);
    let vault = Arc::new(Mutex::new(vault));

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("tokio");
    let _guard = runtime.enter();
    let (ui_handle, backend_handle) = create_ui_bridge_channels(32);
    let snapshot = spawn_backend_bridge_actor(vault.clone(), backend_handle);
    let finished = Rc::new(RefCell::new(false));
    let done = finished.clone();
    slint::spawn_local(async move {
        let window = CentralShell::new().expect("shell window");
        bind_snapshot_to_slint(&window, &snapshot);
        wire_schema_ui(&window, vault.clone());
        wire_ui_callbacks_to_bridge(&window, ui_handle);
        window.show().unwrap();
        window
            .window()
            .set_size(slint::LogicalSize::new(1440.0, 900.0));
        wait_ms(100).await;
        type_page(&window, &seeded.kind).await;
        type_page_by_keyboard(&window).await;
        property_page(&window, &seeded, &vault).await;
        *done.borrow_mut() = true;
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    assert!(*finished.borrow());
}

include!("support/dewey_select.rs");
