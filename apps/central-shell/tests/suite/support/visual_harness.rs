// Headless software-renderer harness for DEV.TST.060 visual tests (CNTRL-T-030 / #248).

use std::cell::RefCell;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use central_shell::{bind_snapshot_to_slint, load_shell_font_catalog, CentralShell};
use db_core::{ObjectType, VaultManager};
use i_slint_backend_testing::{ElementHandle, TestingBackend, TestingBackendOptions};
use slint::{ComponentHandle, LogicalSize, SharedString};

pub const FIXTURES_REL: &str = "testing/fixtures/visual";

/// Reference window profiles locked 2026-12-27 (Joshua).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VisualProfile {
    Desktop2560x1440,
    Ultrawide3440x1440,
    /// 390×844 logical narrow desktop (Figma phone frame uses 3× export separately).
    Phone390x844At3x,
}

impl VisualProfile {
    pub fn slug(self) -> &'static str {
        match self {
            Self::Desktop2560x1440 => "desktop_2560x1440",
            Self::Ultrawide3440x1440 => "ultrawide_3440x1440",
            Self::Phone390x844At3x => "phone_390x844_at3x",
        }
    }

    pub fn logical_size(self) -> LogicalSize {
        match self {
            Self::Desktop2560x1440 => LogicalSize::new(2560.0, 1440.0),
            Self::Ultrawide3440x1440 => LogicalSize::new(3440.0, 1440.0),
            Self::Phone390x844At3x => LogicalSize::new(390.0, 844.0),
        }
    }

    pub const ALL: [Self; 3] = [
        Self::Desktop2560x1440,
        Self::Ultrawide3440x1440,
        Self::Phone390x844At3x,
    ];
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VisualScreen {
    MainShell,
    ObjectEditorContextRail,
}

impl VisualScreen {
    pub fn slug(self) -> &'static str {
        match self {
            Self::MainShell => "main_shell",
            Self::ObjectEditorContextRail => "object_editor_context_rail",
        }
    }
}

#[derive(Debug, Clone)]
pub struct DeweyBox {
    pub code: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Debug, Clone)]
pub struct VisualCapture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub dewey_boxes: Vec<DeweyBox>,
}

pub fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

pub fn fixtures_root() -> PathBuf {
    workspace_root().join(FIXTURES_REL)
}

pub fn reference_png_path(screen: VisualScreen, profile: VisualProfile) -> PathBuf {
    fixtures_root()
        .join("app")
        .join(screen.slug())
        .join(format!("{}.png", profile.slug()))
}

pub fn figma_png_path(screen: VisualScreen, profile: VisualProfile) -> PathBuf {
    fixtures_root()
        .join("figma")
        .join(screen.slug())
        .join(format!("{}.png", profile.slug()))
}

pub fn figma_boxes_path(screen: VisualScreen, profile: VisualProfile) -> PathBuf {
    fixtures_root()
        .join("figma")
        .join(screen.slug())
        .join(format!("{}.boxes.json", profile.slug()))
}

/// Software renderer + threaded event loop; one init per process.
pub fn init_visual_integration_test_with_system_time() {
    slint::platform::set_platform(Box::new(TestingBackend::new(TestingBackendOptions {
        mock_time: false,
        threading: true,
        renderer_name: Some("software".into()),
    })))
    .expect("visual testing backend already initialized");
}

pub fn pin_deterministic_shell(window: &CentralShell) {
    let catalog = load_shell_font_catalog();
    let bridge = window.global::<central_shell::CentralUiBridge>();
    bridge.set_ui_font_family(catalog.ui_family.into());
    bridge.set_icon_font_family(SharedString::from(catalog.icon_set));
    bridge.set_icon_count(catalog.icon_count as i32);
    bridge.set_fonts_loaded(true);
    bridge.invoke_apply_accent(SharedString::from("violet"));
    bridge.set_object_properties_open(false);
    bridge.set_version_history_open(false);
    bridge.set_channels_rail_hidden(false);
    bridge.set_channels_rail_collapsed(false);
    bridge.set_space_sidebar_collapsed(false);
}

fn seed_vault(dir: &Path) -> VaultManager {
    let vault = VaultManager::init_or_load(dir).expect("vault");
    vault
        .create_object(
            "space-personal-vault",
            ObjectType::Task,
            "Visual fixture task",
            None,
        )
        .expect("seed task");
    let _ = vault.create_space("Studio", false).expect("studio space");
    vault
}

pub fn prepare_main_shell(window: &CentralShell, dir: &Path) {
    let vault = seed_vault(dir);
    let snapshot =
        ui_bridge::UiViewportSnapshot::from_vault(&vault, "space-personal-vault");
    bind_snapshot_to_slint(window, &snapshot);
    pin_deterministic_shell(window);
}

pub fn prepare_object_editor_context_rail(window: &CentralShell) {
    let bridge = window.global::<central_shell::CentralUiBridge>();
    bridge.set_active_view_mode(SharedString::from("object_editor"));
    bridge.set_active_object(central_shell::UiObjectCard {
        id: "visual-obj-1".into(),
        space_id: "space-personal-vault".into(),
        title: "Visual fixture title".into(),
        type_key: "task".into(),
        type_name: "Task".into(),
        status: "Backlog".into(),
        priority: "Medium".into(),
        updated_at_label: "2026-01-01".into(),
        summary_props: String::new().into(),
        is_private: true,
        start_minute_24h: 540,
        duration_minutes: 60,
        thumbnail_cid: "".into(),
        thumbnail_bytes: 0,
        is_done: false,
    });
    bridge.set_object_properties_open(true);
    bridge.set_right_sidebar_mode(SharedString::from("properties"));
    pin_deterministic_shell(window);
}

pub fn dewey_boxes_for_codes(window: &CentralShell, codes: &[&str]) -> Vec<DeweyBox> {
    let mut out = Vec::new();
    for code in codes {
        let found: Vec<_> = ElementHandle::find_by_accessible_label(window, code).collect();
        if found.len() != 1 {
            continue;
        }
        let handle = &found[0];
        let pos = handle.absolute_position();
        let size = handle.size();
        out.push(DeweyBox {
            code: (*code).to_string(),
            x: pos.x,
            y: pos.y,
            width: size.width,
            height: size.height,
        });
    }
    out
}

pub async fn wait_for_paint(ms: u64) {
    let done = Rc::new(std::cell::Cell::new(false));
    let flag = done.clone();
    let waker_slot: Rc<RefCell<Option<std::task::Waker>>> = Rc::new(RefCell::new(None));
    {
        let done = done.clone();
        let waker_slot = waker_slot.clone();
        slint::Timer::single_shot(Duration::from_millis(ms), move || {
            done.set(true);
            if let Some(waker) = waker_slot.borrow_mut().take() {
                waker.wake();
            }
        });
    }
    std::future::poll_fn(move |cx| {
        if done.get() {
            std::task::Poll::Ready(())
        } else {
            *waker_slot.borrow_mut() = Some(cx.waker().clone());
            std::task::Poll::Pending
        }
    })
    .await;
}

pub async fn capture_screen(window: &CentralShell, profile: VisualProfile) -> VisualCapture {
    let slint_window = window.window();
    slint_window.set_size(profile.logical_size());
    window.show().expect("show shell");
    slint_window.request_redraw();
    wait_for_paint(250).await;
    let pixels = slint_window
        .take_snapshot()
        .expect("software renderer snapshot");
    VisualCapture {
        width: pixels.width(),
        height: pixels.height(),
        rgba: pixels.as_bytes().to_vec(),
        dewey_boxes: Vec::new(),
    }
}

pub fn run_visual<F, Fut>(screen: VisualScreen, profile: VisualProfile, body: F)
where
    F: FnOnce(CentralShell, VisualScreen, VisualProfile) -> Fut + 'static,
    Fut: Future<Output = ()> + 'static,
{
    init_visual_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("visual temp dir");
    let dir_path = dir.path().to_path_buf();
    let finished = Rc::new(std::cell::Cell::new(false));
    let flag = finished.clone();
    slint::spawn_local(async move {
        let window = CentralShell::new().expect("shell window");
        match screen {
            VisualScreen::MainShell => prepare_main_shell(&window, &dir_path),
            VisualScreen::ObjectEditorContextRail => {
                prepare_main_shell(&window, &dir_path);
                prepare_object_editor_context_rail(&window);
            }
        }
        body(window, screen, profile).await;
        flag.set(true);
        slint::quit_event_loop().unwrap();
    })
    .expect("spawn visual test");
    slint::run_event_loop().expect("visual event loop");
    assert!(finished.get(), "visual test did not finish");
}