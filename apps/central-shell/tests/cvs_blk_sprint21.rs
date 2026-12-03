//! Sprint 21 UI tests. One test per Dewey ID. Each looks up `accessible-label`.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc;
use std::sync::OnceLock;

use db_core::{ObjectType, QueryCapability, VaultManager};
use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::{ComponentHandle, SharedString};

type SlintJob = Box<dyn FnOnce() + Send>;

/// The testing backend installs its event-loop proxy on the thread that calls
/// `init_integration_test_with_system_time`, and that proxy is process-global.
/// Cargo runs each `#[test]` on a fresh thread, so a one-shot init makes every
/// later test fail with `NoEventLoopProvider`. All UI work stays on one thread.
fn slint_jobs() -> &'static mpsc::Sender<SlintJob> {
    static JOBS: OnceLock<mpsc::Sender<SlintJob>> = OnceLock::new();
    JOBS.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<SlintJob>();
        let (ready_tx, ready_rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("sprint21-slint".into())
            .spawn(move || {
                i_slint_backend_testing::init_integration_test_with_system_time();
                let _ = ready_tx.send(());
                while let Ok(job) = rx.recv() {
                    job();
                }
            })
            .expect("spawn sprint21 slint thread");
        ready_rx.recv().expect("sprint21 slint backend");
        tx
    })
}

fn on_slint_thread(job: impl FnOnce() -> String + Send + 'static) -> String {
    let (done_tx, done_rx) = mpsc::channel();
    slint_jobs()
        .send(Box::new(move || {
            let message = job();
            let _ = done_tx.send(message);
        }))
        .expect("enqueue slint job");
    done_rx.recv().expect("slint job finished")
}

fn open_marks(collections: &[String]) -> central_shell::CentralWin11Shell {
    let window = central_shell::CentralWin11Shell::new().expect("shell window");
    central_shell::install_sprint21(&window, collections);
    window
        .global::<central_shell::Sprint21Session>()
        .set_surface_open(true);
    window
        .window()
        .set_size(slint::LogicalSize::new(1280.0, 900.0));
    window.show().expect("show shell");
    window
}

fn by_label(window: &central_shell::CentralWin11Shell, label: &str) -> Vec<ElementHandle> {
    dewey_select(window, label)
}

fn run_loop(
    slot: Rc<RefCell<String>>,
    body: impl std::future::Future<Output = ()> + 'static,
) -> String {
    slint::spawn_local(async move {
        body.await;
        let _ = slint::quit_event_loop();
    })
    .expect("spawn");
    slint::run_event_loop().expect("event loop");
    slot.borrow().clone()
}

async fn click(window: &central_shell::CentralWin11Shell, label: &str) -> Result<String, String> {
    let found = by_label(window, label);
    if found.len() != 1 {
        return Err(format!("expected 1 {label}, found {}", found.len()));
    }
    found[0].single_click(PointerEventButton::Left).await;
    let again = by_label(window, label);
    let value = again
        .first()
        .and_then(|element| element.accessible_value())
        .unwrap_or_default()
        .to_string();
    Ok(value)
}

fn need(value: &str, needle: &str) -> Result<(), String> {
    if value.contains(needle) {
        Ok(())
    } else {
        Err(format!("expected {needle} in {value}"))
    }
}

async fn type_char(
    window: &central_shell::CentralWin11Shell,
    label: &str,
    ch: &str,
) -> Result<String, String> {
    let found = by_label(window, label);
    if found.len() != 1 {
        return Err(format!("expected 1 {label}, found {}", found.len()));
    }
    found[0].single_click(PointerEventButton::Left).await;
    let text = SharedString::from(ch);
    window
        .window()
        .dispatch_event(slint::platform::WindowEvent::KeyPressed { text: text.clone() });
    window
        .window()
        .dispatch_event(slint::platform::WindowEvent::KeyReleased { text });
    let again = by_label(window, label);
    Ok(again
        .first()
        .and_then(|element| element.accessible_value())
        .unwrap_or_default()
        .to_string())
}

fn drive<Fut>(case: impl FnOnce(central_shell::CentralWin11Shell) -> Fut + Send + 'static)
where
    Fut: std::future::Future<Output = Result<(), String>> + 'static,
{
    let message = on_slint_thread(|| {
        let failure = Rc::new(RefCell::new(String::new()));
        let slot = failure.clone();
        run_loop(slot, async move {
            let window = open_marks(&[]);
            if let Err(err) = case(window).await {
                *failure.borrow_mut() = err;
            }
        })
    });
    assert!(message.is_empty(), "{message}");
}

/// Dewey: `CVS.BLK.210.311.DSK`
#[test]
fn cvs_blk_210_311_undo_and_redo() {
    drive(|window| async move {
        let typed = type_char(&window, "CVS.BLK.210.301.DSK@text:*", "!").await?;
        need(&typed, "!")?;
        let undone = click(&window, "CVS.BLK.210.311.DSK").await?;
        need(&undone, "undo:restored")?;
        need(&undone, "text:Alpha meets Helo Central")?;
        if undone.contains('!') {
            return Err(format!("undo kept the edit: {undone}"));
        }
        let redone = click(&window, "CVS.BLK.210.311.DSK").await?;
        need(&redone, "redo:restored")?;
        need(&redone, "!")?;
        Ok(())
    });
}

/// Dewey: `CVS.BLK.210.312.DSK`
#[test]
fn cvs_blk_210_312_indent_and_outdent_list_item() {
    drive(|window| async move {
        let indented = click(&window, "CVS.BLK.210.312.DSK").await?;
        need(&indented, "kind:bullet")?;
        need(&indented, "indent:1")?;
        let outdented = click(&window, "CVS.BLK.210.312.DSK").await?;
        need(&outdented, "kind:bullet")?;
        need(&outdented, "indent:0")?;
        Ok(())
    });
}

/// Dewey: `CVS.BLK.210.313.DSK`
#[test]
fn cvs_blk_210_313_inline_marks_alignment_and_color() {
    drive(|window| async move {
        let value = click(&window, "CVS.BLK.210.313.DSK").await?;
        for needle in [
            "marks:bold+italic+strike+underline+code+link",
            "align:center",
            "fg:#F4F4F6",
            "bg:#3B82F6",
            "href:central://object/obj-edited",
        ] {
            need(&value, needle)?;
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.210.314.DSK`
#[test]
fn cvs_blk_210_314_drag_block_beside_and_into_column() {
    drive(|window| async move {
        let value = click(&window, "CVS.BLK.210.314.DSK").await?;
        need(&value, "dragged:b-body")?;
        need(&value, "beside:b-list")?;
        need(&value, "column:1")?;
        Ok(())
    });
}

/// Dewey: `CVS.BLK.210.315.DSK`
#[test]
fn cvs_blk_210_315_duplicate_selected_block() {
    drive(|window| async move {
        let value = click(&window, "CVS.BLK.210.315.DSK").await?;
        need(&value, "count:5")?;
        need(&value, "copy:b-body-copy")?;
        Ok(())
    });
}

/// Dewey: `CVS.BLK.210.316.DSK`
#[test]
fn cvs_blk_210_316_paste_keeps_headings_lists_and_links() {
    drive(|window| async move {
        let value = click(&window, "CVS.BLK.210.316.DSK").await?;
        need(&value, "pasted:heading+bullet+link")?;
        Ok(())
    });
}

/// Dewey: `CVS.BLK.210.317.DSK`
#[test]
fn cvs_blk_210_317_choose_code_block_language() {
    drive(|window| async move {
        let value = click(&window, "CVS.BLK.210.317.DSK").await?;
        need(&value, "language:rust")?;
        Ok(())
    });
}

/// Dewey: `CVS.BLK.210.318.DSK`
#[test]
fn cvs_blk_210_318_third_level_heading_collapses_blocks() {
    drive(|window| async move {
        let value = click(&window, "CVS.BLK.210.318.DSK").await?;
        need(&value, "level:3")?;
        need(&value, "collapsed:true")?;
        need(&value, "under:b-body")?;
        Ok(())
    });
}

/// Dewey: `CVS.BLK.170.101.DSK`
#[test]
fn cvs_blk_170_101_find_and_replace() {
    drive(|window| async move {
        let value = click(&window, "CVS.BLK.170.101.DSK").await?;
        need(&value, "replaced:1")?;
        need(&value, "text:Beta meets Helo Central")?;
        Ok(())
    });
}

/// Dewey: `CVS.BLK.170.301.DSK`
#[test]
fn cvs_blk_170_301_on_device_spellcheck_personal_list() {
    drive(|window| async move {
        let first = click(&window, "CVS.BLK.170.301.DSK").await?;
        need(&first, "license:MIT")?;
        need(&first, "miss:Helo")?;
        let second = click(&window, "CVS.BLK.170.301.DSK").await?;
        need(&second, "license:MIT")?;
        need(&second, "personal:helo")?;
        need(&second, "miss:")?;
        if second.contains("miss:Helo") {
            return Err(format!("personal word still flagged: {second}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.230.204.DSK`
#[test]
fn cvs_blk_230_204_equation_diagram_and_chart() {
    drive(|window| async move {
        let value = click(&window, "CVS.BLK.230.204.DSK").await?;
        need(&value, "rendered:equation+diagram+chart")?;
        need(&value, "eq:E=mc²")?;
        need(&value, "diagram:A→B")?;
        need(&value, "chart:sum:6")?;
        Ok(())
    });
}

/// Dewey: `CVS.BLK.240.203.DSK`
#[test]
fn cvs_blk_240_203_preview_states_and_retry() {
    drive(|window| async move {
        let working = click(&window, "CVS.BLK.240.203.DSK").await?;
        need(&working, "preview:working")?;
        need(&working, "retried:0")?;
        let ready = click(&window, "CVS.BLK.240.203.DSK").await?;
        need(&ready, "preview:ready")?;
        let failed = click(&window, "CVS.BLK.240.203.DSK").await?;
        need(&failed, "preview:failed")?;
        let retried = click(&window, "CVS.BLK.240.203.DSK").await?;
        need(&retried, "preview:working")?;
        need(&retried, "retried:1")?;
        Ok(())
    });
}

/// Dewey: `CVS.BLK.110.205.DSK`
#[test]
fn cvs_blk_110_205_one_description_slot() {
    drive(|window| async move {
        let found = by_label(&window, "CVS.BLK.110.205.DSK");
        if found.len() != 1 {
            return Err(format!(
                "expected 1 description slot, found {}",
                found.len()
            ));
        }
        let initial = found[0].accessible_value().unwrap_or_default().to_string();
        need(&initial, "slots:1")?;
        need(&initial, "text:Marks notes")?;
        let edited = type_char(&window, "CVS.BLK.110.205.DSK", "!").await?;
        need(&edited, "slots:1")?;
        need(&edited, "!")?;
        Ok(())
    });
}

/// Dewey: `CVS.BLK.110.207.DSK`
#[test]
fn cvs_blk_110_207_cover_color_gradient_or_image() {
    drive(|window| async move {
        let solid = click(&window, "CVS.BLK.110.207.DSK").await?;
        need(&solid, "cover:solid:#1C1C21")?;
        let gradient = click(&window, "CVS.BLK.110.207.DSK").await?;
        need(&gradient, "cover:gradient:#1C1C21>#3B82F6")?;
        let image = click(&window, "CVS.BLK.110.207.DSK").await?;
        need(&image, "cover:image:cover.webp")?;
        Ok(())
    });
}

/// Dewey: `CVS.BLK.140.002.DSK`
#[test]
fn cvs_blk_140_002_completed_task_strikes_title() {
    drive(|window| async move {
        let value = click(&window, "CVS.BLK.140.002.DSK").await?;
        need(&value, "done:true")?;
        need(&value, "decoration:strike")?;
        need(&value, "title:Ship marks")?;
        let title = by_label(&window, "CVS.BLK.110.201.DSK@title:*");
        if title.len() != 1 {
            return Err(format!("title label count {}", title.len()));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.140.003.DSK`
#[test]
fn cvs_blk_140_003_note_leads_with_body() {
    drive(|window| async move {
        let value = click(&window, "CVS.BLK.140.003.DSK").await?;
        need(&value, "layout:note")?;
        need(&value, "lead:body")?;
        need(&value, "title-weight:light")?;
        let body = by_label(&window, "CVS.BLK.210.301.DSK@body:*");
        let title = by_label(&window, "CVS.BLK.110.201.DSK@title:*");
        if body.len() != 1 || title.len() != 1 {
            return Err(format!("body {} title {}", body.len(), title.len()));
        }
        let body_y = body[0].absolute_position().y;
        let title_y = title[0].absolute_position().y;
        if body_y >= title_y {
            return Err(format!(
                "note body y {body_y} is not above title y {title_y}"
            ));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.140.004.DSK`
#[test]
fn cvs_blk_140_004_profile_contact_card() {
    drive(|window| async move {
        let value = click(&window, "CVS.BLK.140.004.DSK#button").await?;
        need(&value, "layout:profile")?;
        need(&value, "name:Ada")?;
        need(&value, "image:ada.webp")?;
        need(&value, "featured:role=Builder")?;
        let card = by_label(&window, "CVS.BLK.140.004.DSK@card:*");
        if card.len() != 1 {
            return Err(format!("profile card count {}", card.len()));
        }
        let card_value = card[0].accessible_value().unwrap_or_default().to_string();
        need(&card_value, "Ada")?;
        need(&card_value, "ada.webp")?;
        need(&card_value, "role=Builder")?;
        Ok(())
    });
}

/// Dewey: `CVS.BLK.140.005.DSK`
#[test]
fn cvs_blk_140_005_task_bucket_planned_day_and_deadline() {
    drive(|window| async move {
        let inbox = click(&window, "CVS.BLK.140.005.DSK").await?;
        need(&inbox, "bucket:inbox")?;
        need(&inbox, "planned:2026-10-24")?;
        need(&inbox, "deadline:2026-10-31")?;
        need(&inbox, "type:task")?;
        let anytime = click(&window, "CVS.BLK.140.005.DSK").await?;
        need(&anytime, "bucket:anytime")?;
        need(&anytime, "planned:2026-10-24")?;
        need(&anytime, "deadline:2026-10-31")?;
        let someday = click(&window, "CVS.BLK.140.005.DSK").await?;
        need(&someday, "bucket:someday")?;
        need(&someday, "planned:2026-10-24")?;
        need(&someday, "deadline:2026-10-31")?;
        need(&someday, "type:task")?;
        Ok(())
    });
}

/// Dewey: `CVS.BLK.160.102.DSK`
#[test]
fn cvs_blk_160_102_revision_diff_includes_synced_fields() {
    drive(|window| async move {
        let value = click(&window, "CVS.BLK.160.102.DSK").await?;
        need(&value, "- title:Ship marks")?;
        need(&value, "+ title:Ship marks today")?;
        need(&value, "synced:status:Backlog->Doing")?;
        need(&value, "synced:priority:Medium->Medium")?;
        Ok(())
    });
}

/// Dewey: `CVS.BLK.410.207.DSK`
#[test]
fn cvs_blk_410_207_copy_link_to_block() {
    drive(|window| async move {
        let value = click(&window, "CVS.BLK.410.207.DSK").await?;
        need(&value, "central://object/obj-edited/block/b-body")?;
        Ok(())
    });
}

/// Dewey: `CVS.BLK.410.208.DSK`
#[test]
fn cvs_blk_410_208_export_object_as_markdown() {
    drive(|window| async move {
        let value = click(&window, "CVS.BLK.410.208.DSK").await?;
        need(&value, "# Ship marks")?;
        need(&value, "Marks notes")?;
        need(&value, "- item")?;
        need(&value, "Alpha meets Helo Central")?;
        Ok(())
    });
}

/// Dewey: `CVS.BLK.400.202.DSK`
#[test]
fn cvs_blk_400_202_discard_untouched_keeps_edited() {
    drive(|window| async move {
        let value = click(&window, "CVS.BLK.400.202.DSK").await?;
        need(&value, "dropped:obj-fresh")?;
        need(&value, "kept:obj-edited")?;
        need(&value, "refused:obj-edited")?;
        need(&value, "edited-title:Ship marks")?;
        if value.contains("dropped:obj-edited") || value.contains("dropped:obj-fresh+obj-edited") {
            return Err(format!("discard removed the edited object: {value}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.130.102.DSK`
#[test]
fn cvs_blk_130_102_stamps_and_template_are_read_only() {
    drive(|window| async move {
        let value = click(&window, "CVS.BLK.130.102.DSK").await?;
        need(&value, "created:2026-10-01")?;
        need(&value, "modified:2026-10-02")?;
        need(&value, "created_by:owner")?;
        need(&value, "modified_by:owner")?;
        need(&value, "last_opened:2026-10-03")?;
        need(&value, "template:weekly-review")?;
        need(&value, "read-only")?;
        need(&value, "edit:refused")?;
        if value.contains("intruder") {
            return Err(format!("stamp changed: {value}"));
        }
        Ok(())
    });
}

/// Dewey: `CVS.BLK.130.201.DSK`
#[test]
fn cvs_blk_130_201_file_and_unfile_without_changing_type() {
    let message = on_slint_thread(|| {
        let failure = Rc::new(RefCell::new(String::new()));
        let slot = failure.clone();
        run_loop(slot, async move {
            let dir = tempfile::tempdir().expect("temp");
            let vault = VaultManager::init_or_load(dir.path()).expect("vault");
            vault
                .create_object(
                    "space-personal-vault",
                    ObjectType::Collection,
                    "Archive",
                    None,
                )
                .expect("archive");
            vault
                .create_object("space-personal-vault", ObjectType::Collection, "Work", None)
                .expect("work");
            let names = central_shell::collection_titles(
                &vault,
                "space-personal-vault",
                Some(&QueryCapability::Owner),
            );
            if names != ["Archive".to_string(), "Work".to_string()] {
                *failure.borrow_mut() = format!("query_objects titles {names:?}");
                return;
            }
            let window = open_marks(&names);
            let step = async {
                let first = click(&window, "CVS.BLK.130.201.DSK").await?;
                need(&first, "type:task")?;
                need(&first, "filed:Archive")?;
                if first.contains("Work") || first.contains("Reading") {
                    return Err(format!("first filing {first}"));
                }
                let second = click(&window, "CVS.BLK.130.201.DSK").await?;
                need(&second, "type:task")?;
                need(&second, "filed:Archive+Work")?;
                let third = click(&window, "CVS.BLK.130.201.DSK").await?;
                need(&third, "type:task")?;
                need(&third, "filed:Archive")?;
                if third.contains("Work") {
                    return Err(format!("unfile left Work in {third}"));
                }
                Ok(())
            };
            if let Err(err) = step.await {
                *failure.borrow_mut() = err;
            }
        })
    });
    assert!(message.is_empty(), "{message}");
}

include!("support/dewey_select.rs");
