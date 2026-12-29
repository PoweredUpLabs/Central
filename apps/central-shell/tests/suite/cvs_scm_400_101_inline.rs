//! Dewey: `CVS.SCM.400.101.DSK` — a new, empty note offers its type's templates under the
//! hint line (Figma `CVS.SCM.400.101.DSK · template-picker`, frame 1264:662), on a real
//! vault: the frame's sizes at the default and a small window, a start by mouse and by
//! keyboard, "New template", and gone once the note holds text (#734).

use std::rc::Rc;
use std::time::Duration;
use std::{cell::RefCell, collections::BTreeMap};

use central_shell::{
    bind_snapshot_to_slint, spawn_backend_bridge_actor, wire_ui_callbacks_to_bridge, CentralShell,
    CentralUiBridge, SidebarUiBridge,
};
use db_core::VaultManager;
use editor_block::{BlockKind, BlockNode, BlockTreeStateMachine};
use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, Model, SharedString};
use ui_bridge::create_ui_bridge_channels;

const SPACE: &str = "space-personal-vault";
const PICKER: &str = "CVS.SCM.400.101.DSK#groupbox";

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

fn block_texts(window: &CentralShell) -> Vec<String> {
    window
        .global::<CentralUiBridge>()
        .get_active_object_blocks()
        .iter()
        .map(|block| block.text.to_string())
        .collect()
}

/// A new note, as the "+" button makes one; returns once its templates show.
async fn new_note(window: &CentralShell) -> String {
    let before = window
        .global::<CentralUiBridge>()
        .get_active_object()
        .id
        .clone();
    window
        .global::<SidebarUiBridge>()
        .invoke_create_object("note".into(), "blank".into());
    until("the new note offers templates", || {
        window.global::<CentralUiBridge>().get_active_object().id != before
            && dewey_select(window, PICKER).len() == 1
    })
    .await;
    window
        .global::<CentralUiBridge>()
        .get_active_object()
        .id
        .to_string()
}

fn near(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() < 1.0
}

async fn drive(window: CentralShell) {
    window.show().unwrap();
    window
        .window()
        .set_size(slint::LogicalSize::new(1440.0, 900.0));

    // Sizes from the frame: 560 by 221, cards of 140 by 116 with 8 between them.
    new_note(&window).await;
    let picker = one(&window, PICKER);
    let (left, top) = (picker.absolute_position().x, picker.absolute_position().y);
    assert!(near(picker.size().width, 560.0), "{:?}", picker.size());
    assert!(near(picker.size().height, 221.0), "{:?}", picker.size());
    let cards = dewey_select(&window, "CVS.SCM.400.103.DSK#button");
    let blank = one(&window, "CVS.SCM.400.102.DSK#button");
    let names: Vec<_> = cards
        .iter()
        .map(|card| {
            card.accessible_description()
                .unwrap_or_default()
                .to_string()
        })
        .collect();
    assert_eq!(names, ["Meeting notes", "Weekly review"], "note's own only");
    for (index, card) in cards.iter().chain([&blank]).enumerate() {
        let (size, at) = (card.size(), card.absolute_position());
        assert!(near(size.width, 140.0) && near(size.height, 116.0));
        assert!(near(at.x - left, 16.0 + 148.0 * index as f32), "{at:?}");
        assert!(near(at.y - top, 52.0), "{at:?}");
    }

    // The smallest window keeps the panel on the page, its cards wrapped.
    window
        .window()
        .set_size(slint::LogicalSize::new(800.0, 600.0));
    wait_ms(100).await;
    let picker = one(&window, PICKER);
    let right = picker.absolute_position().x + picker.size().width;
    assert!(picker.size().width < 560.0 && right <= 800.0, "{right}");
    let card = &dewey_select(&window, "CVS.SCM.400.103.DSK#button")[0];
    assert!(near(card.size().width, 140.0));
    assert!(card.absolute_position().x + card.size().width <= right);
    window
        .window()
        .set_size(slint::LogicalSize::new(1440.0, 900.0));
    wait_ms(100).await;

    // A click starts the note from the template, with the caret in its text.
    dewey_select(&window, "CVS.SCM.400.103.DSK#button")[0]
        .single_click(PointerEventButton::Left)
        .await;
    until("the template's text", || block_texts(&window) == ["Agenda"]).await;
    assert!(dewey_select(&window, PICKER).is_empty());
    press(&window, Key::End);
    press(&window, "!");
    until("typing goes on in the note", || {
        block_texts(&window) == ["Agenda!"]
    })
    .await;

    // By keyboard: search, Enter for the first match.
    new_note(&window).await;
    let search = one(&window, "SHL.ENT.011.014.DSK#textinput");
    search.single_click(PointerEventButton::Left).await;
    for letter in ["w", "E", "e", "k"] {
        press(&window, letter);
    }
    assert_eq!(dewey_select(&window, "CVS.SCM.400.103.DSK#button").len(), 1);
    assert!(dewey_select(&window, "CVS.SCM.400.102.DSK#button").is_empty());
    press(&window, Key::Return);
    until("the first match's text", || {
        block_texts(&window) == ["Done", "Next"]
    })
    .await;

    // Or Tab to a card and press Space: past the two templates to Blank.
    new_note(&window).await;
    let search = one(&window, "SHL.ENT.011.014.DSK#textinput");
    assert_eq!(search.accessible_value().unwrap_or_default(), "");
    search.single_click(PointerEventButton::Left).await;
    for _ in 0..3 {
        press(&window, Key::Tab);
    }
    press(&window, " ");
    until("Blank takes the picker away", || {
        dewey_select(&window, PICKER).is_empty()
    })
    .await;
    assert_eq!(block_texts(&window), [""]);
    press(&window, "a");
    until("the caret is in the empty note", || {
        block_texts(&window) == ["a"]
    })
    .await;

    // Typing in the note takes the picker away too.
    new_note(&window).await;
    let body = one(&window, "CVS.BLK.210.301.DSK#text");
    body.single_click(PointerEventButton::Left).await;
    press(&window, "M");
    until("text takes the picker away", || {
        dewey_select(&window, PICKER).is_empty()
    })
    .await;
    assert_eq!(block_texts(&window), ["M"]);

    // "New template" opens a new one in the editor, which offers nothing itself.
    let note = new_note(&window).await;
    one(&window, "CVS.SCM.400.101.DSK-new#button")
        .single_click(PointerEventButton::Left)
        .await;
    let bridge = window.global::<CentralUiBridge>();
    until("the template opens", || {
        bridge.get_active_object().id != note.as_str()
    })
    .await;
    assert_eq!(bridge.get_active_object().title, "New Note");
    assert!(dewey_select(&window, PICKER).is_empty());
}

pub fn cvs_scm_400_101_new_note_offers_its_templates() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    for (key, name, lines) in [
        ("note", "Meeting notes", &["Agenda"][..]),
        ("note", "Weekly review", &["Done", "Next"][..]),
        ("task", "Bug report", &["Steps"][..]),
    ] {
        let template = vault
            .create_type_template(SPACE, key, name, BTreeMap::new(), false)
            .expect("template");
        let mut blocks =
            BlockTreeStateMachine::from_automerge_bytes(&template.automerge_bytes).expect("blocks");
        for line in lines {
            blocks
                .append_block(BlockNode::new(BlockKind::Paragraph {
                    text: (*line).into(),
                }))
                .expect("line");
        }
        vault
            .save_object_automerge_bytes(&template.id, blocks.to_automerge_bytes())
            .expect("save");
    }

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("tokio");
    let _guard = runtime.enter();
    let (ui_handle, backend_handle) = create_ui_bridge_channels(32);
    let snapshot = spawn_backend_bridge_actor(
        std::sync::Arc::new(std::sync::Mutex::new(vault)),
        backend_handle,
    );
    let finished = Rc::new(RefCell::new(false));
    let done = finished.clone();
    slint::spawn_local(async move {
        let window = CentralShell::new().expect("shell window");
        bind_snapshot_to_slint(&window, &snapshot);
        wire_ui_callbacks_to_bridge(&window, ui_handle);
        drive(window).await;
        *done.borrow_mut() = true;
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
    assert!(*finished.borrow());
}

include!("support/dewey_select.rs");
