//! Wires the sprint 21 editor chrome to [`editor_block::ChromeWorkspace`].

use std::cell::RefCell;
use std::rc::Rc;

use editor_block::{ChromeReadout, ChromeWorkspace};
use slint::{ComponentHandle, SharedString};

use crate::{CentralWin11Shell, Sprint21Session};

pub use editor_block::collection_titles;

fn publish(session: &Sprint21Session, view: &ChromeReadout) {
    session.set_suppress(true);
    session.set_block_text(SharedString::from(view.block_text.as_str()));
    session.set_description_text(SharedString::from(view.description_text.as_str()));
    session.set_title_text(SharedString::from(view.title_text.as_str()));
    session.set_title_weight(view.title_weight);
    session.set_title_struck(view.title_struck);
    session.set_layout(SharedString::from(view.layout.as_str()));
    session.set_cover_kind(SharedString::from(view.cover_kind.as_str()));
    session.set_undo_value(SharedString::from(view.undo.as_str()));
    session.set_indent_value(SharedString::from(view.indent.as_str()));
    session.set_marks_value(SharedString::from(view.marks.as_str()));
    session.set_drag_value(SharedString::from(view.drag.as_str()));
    session.set_duplicate_value(SharedString::from(view.duplicate.as_str()));
    session.set_paste_value(SharedString::from(view.paste.as_str()));
    session.set_language_value(SharedString::from(view.language.as_str()));
    session.set_heading_value(SharedString::from(view.heading.as_str()));
    session.set_find_value(SharedString::from(view.find.as_str()));
    session.set_spell_value(SharedString::from(view.spell.as_str()));
    session.set_figure_value(SharedString::from(view.figure.as_str()));
    session.set_preview_value(SharedString::from(view.preview.as_str()));
    session.set_description_value(SharedString::from(view.description.as_str()));
    session.set_cover_value(SharedString::from(view.cover.as_str()));
    session.set_strike_value(SharedString::from(view.strike.as_str()));
    session.set_note_value(SharedString::from(view.note.as_str()));
    session.set_profile_value(SharedString::from(view.profile.as_str()));
    session.set_task_value(SharedString::from(view.task.as_str()));
    session.set_diff_value(SharedString::from(view.diff.as_str()));
    session.set_link_value(SharedString::from(view.link.as_str()));
    session.set_markdown_value(SharedString::from(view.markdown.as_str()));
    session.set_discard_value(SharedString::from(view.discard.as_str()));
    session.set_stamps_value(SharedString::from(view.stamps.as_str()));
    session.set_filing_value(SharedString::from(view.filing.as_str()));
    session.set_profile_name(SharedString::from(view.profile_name.as_str()));
    session.set_profile_image(SharedString::from(view.profile_image.as_str()));
    session.set_profile_featured(SharedString::from(view.profile_featured.as_str()));
    session.set_equation_text(SharedString::from(view.equation.as_str()));
    session.set_diagram_text(SharedString::from(view.diagram.as_str()));
    session.set_chart_text(SharedString::from(view.chart.as_str()));
    session.set_suppress(false);
}

/// Installs the marks session. `collections` comes from [`collection_titles`].
pub fn install_sprint21(window: &CentralWin11Shell, collections: &[String]) {
    let workspace = Rc::new(RefCell::new(
        ChromeWorkspace::demo(collections).expect("sprint 21 word list"),
    ));
    let session = window.global::<Sprint21Session>();
    let initial = workspace.borrow().readout();
    publish(&session, &initial);
    let window_handle = window.as_weak();
    session.on_apply(move |command| {
        workspace.borrow_mut().apply(command.as_str());
        let Some(window) = window_handle.upgrade() else {
            return;
        };
        let session = window.global::<Sprint21Session>();
        let view = workspace.borrow().readout();
        publish(&session, &view);
    });
}
