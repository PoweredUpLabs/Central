//! Sprint 23 shell bindings. Object reads go through `VaultManager::query_objects`.

use std::cell::RefCell;
use std::rc::Rc;

use db_core::{Sprint23Entry, VaultError, VaultManager};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::{CentralWin11Shell, Sprint23Bridge, Sprint23Row};

fn must<T>(result: Result<T, VaultError>, what: &str) -> T {
    result.unwrap_or_else(|err| panic!("{what}: {err}"))
}

fn row_model(entries: Vec<Sprint23Entry>) -> ModelRc<Sprint23Row> {
    let rows = entries
        .into_iter()
        .map(|entry| Sprint23Row {
            key: entry.key.into(),
            title: entry.title.into(),
            kind: entry.kind.into(),
            meta: entry.meta.into(),
        })
        .collect::<Vec<_>>();
    ModelRc::from(Rc::new(VecModel::from(rows)))
}

pub fn publish_sprint23(window: &CentralWin11Shell, vault: &VaultManager, space_id: &str) {
    let bridge = window.global::<Sprint23Bridge>();
    bridge.set_drag_armed(-1);
    bridge.set_search_summary(must(vault.search_results_line(space_id), "search").into());
    bridge.set_scope_summary(must(vault.search_scope_line(space_id), "scope").into());
    bridge.set_link_summary(must(vault.deep_link_line(space_id), "links").into());
    bridge.set_sync_summary(must(vault.sync_detail_line(space_id), "sync detail").into());
    bridge.set_object_sync_summary(must(vault.object_sync_line(space_id), "object sync").into());
    bridge.set_sync_now_summary(must(vault.sync_now_line(space_id), "sync now").into());
    bridge.set_work_summary(must(vault.work_line(space_id), "work").into());
    bridge.set_notice_summary(must(vault.notice_line(), "notices").into());
    let profile = must(vault.space_profile(space_id), "profile");
    bridge.set_profile_name(profile.name.clone().into());
    bridge.set_profile_icon(profile.icon.clone().into());
    bridge.set_profile_description(profile.description.clone().into());
    bridge.set_profile_summary(must(vault.profile_line(space_id), "profile line").into());
    bridge.set_home_summary(must(vault.home_line(space_id), "home").into());
    bridge.set_widget_summary(must(vault.widget_line(space_id), "widget").into());
    bridge.set_sidebar_summary(must(vault.sidebar_line(space_id), "sidebar").into());
    bridge.set_sidebar_rows(row_model(must(
        vault.sidebar_entries(space_id),
        "sidebar rows",
    )));
    bridge.set_folder_summary(must(vault.folder_line(space_id), "folders").into());
    bridge.set_wiki_summary(must(vault.wiki_line(space_id), "wiki").into());
    bridge.set_wiki_rows(row_model(must(vault.wiki_entries(space_id), "wiki rows")));
    bridge.set_journal_summary(must(vault.journal_line(space_id), "journal").into());
    bridge.set_bin_summary(must(vault.bin_line(space_id), "bin").into());
    bridge.set_bin_rows(row_model(must(vault.bin_entries(space_id), "bin rows")));
    bridge.set_delete_summary(must(vault.delete_line(space_id), "delete").into());
    bridge.set_surface_summary(must(vault.surface_line(space_id), "surfaces").into());
}

fn refresh(window_path: &slint::Weak<CentralWin11Shell>, vault: &VaultManager, space_id: &str) {
    let Some(window) = window_path.upgrade() else {
        return;
    };
    publish_sprint23(&window, vault, space_id);
}

pub fn wire_sprint23(
    window: &CentralWin11Shell,
    vault: Rc<RefCell<VaultManager>>,
    space_id: String,
) {
    let bridge = window.global::<Sprint23Bridge>();
    bridge.set_space_id(space_id.clone().into());

    let weak = window.as_weak();
    let vault_cb = vault.clone();
    let space = space_id.clone();
    bridge.on_open_snippet(move || {
        let vault = vault_cb.borrow();
        must(vault.open_first_snippet(&space), "open snippet");
        refresh(&weak, &vault, &space);
    });

    let weak = window.as_weak();
    let vault_cb = vault.clone();
    let space = space_id.clone();
    bridge.on_narrow_author(move || {
        let vault = vault_cb.borrow();
        must(vault.cycle_search_author(&space), "author");
        refresh(&weak, &vault, &space);
    });

    let weak = window.as_weak();
    let vault_cb = vault.clone();
    let space = space_id.clone();
    bridge.on_open_next_link(move || {
        let vault = vault_cb.borrow();
        must(vault.open_next_deep_link(&space), "deep link");
        refresh(&weak, &vault, &space);
    });

    let weak = window.as_weak();
    let vault_cb = vault.clone();
    let space = space_id.clone();
    bridge.on_cycle_sync(move || {
        let vault = vault_cb.borrow();
        must(vault.cycle_space_sync(&space), "cycle sync");
        refresh(&weak, &vault, &space);
    });

    let weak = window.as_weak();
    let vault_cb = vault.clone();
    let space = space_id.clone();
    bridge.on_refresh_object_sync(move || {
        let vault = vault_cb.borrow();
        refresh(&weak, &vault, &space);
    });

    let weak = window.as_weak();
    let vault_cb = vault.clone();
    let space = space_id.clone();
    bridge.on_sync_now(move || {
        let vault = vault_cb.borrow();
        must(vault.sync_space_now(&space), "sync now");
        refresh(&weak, &vault, &space);
    });

    let weak = window.as_weak();
    let vault_cb = vault.clone();
    let space = space_id.clone();
    bridge.on_cancel_work(move || {
        let vault = vault_cb.borrow();
        must(vault.cancel_next_work(&space), "cancel work");
        refresh(&weak, &vault, &space);
    });

    let weak = window.as_weak();
    let vault_cb = vault.clone();
    let space = space_id.clone();
    bridge.on_read_notices(move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let device = window
            .global::<Sprint23Bridge>()
            .get_reader_device()
            .to_string();
        let result = vault_cb.borrow().read_notices(&device);
        publish_sprint23(&window, &vault_cb.borrow(), &space);
        if result.is_err() {
            window
                .global::<Sprint23Bridge>()
                .set_notice_summary("notices:denied".into());
        }
    });

    let weak = window.as_weak();
    let vault_cb = vault.clone();
    let space = space_id.clone();
    bridge.on_save_profile(move |name, icon, description| {
        let vault = vault_cb.borrow();
        must(
            vault.update_space_profile(&space, &name, &icon, &description),
            "save profile",
        );
        refresh(&weak, &vault, &space);
    });

    let weak = window.as_weak();
    let vault_cb = vault.clone();
    let space = space_id.clone();
    bridge.on_cycle_home(move || {
        let vault = vault_cb.borrow();
        must(vault.cycle_space_home(&space), "home");
        refresh(&weak, &vault, &space);
    });

    let weak = window.as_weak();
    let vault_cb = vault.clone();
    let space = space_id.clone();
    bridge.on_cycle_widget(move || {
        let vault = vault_cb.borrow();
        must(vault.cycle_widget(&space), "widget");
        refresh(&weak, &vault, &space);
    });

    let weak = window.as_weak();
    let vault_cb = vault.clone();
    let space = space_id.clone();
    bridge.on_commit_sidebar(move |source, target| {
        let vault = vault_cb.borrow();
        let entries = must(vault.sidebar_entries(&space), "sidebar");
        if let (Some(source), Some(target)) =
            (entries.get(source as usize), entries.get(target as usize))
        {
            must(
                vault.move_widget_before(&space, &source.key, &target.key),
                "move widget",
            );
        }
        refresh(&weak, &vault, &space);
    });

    let weak = window.as_weak();
    let vault_cb = vault.clone();
    let space = space_id.clone();
    bridge.on_create_folder(move || {
        let vault = vault_cb.borrow();
        must(vault.create_next_folder(&space), "folder");
        refresh(&weak, &vault, &space);
    });

    let weak = window.as_weak();
    let vault_cb = vault.clone();
    let space = space_id.clone();
    bridge.on_commit_wiki(move |source, target| {
        let vault = vault_cb.borrow();
        let entries = must(vault.wiki_entries(&space), "wiki");
        if let (Some(source), Some(target)) =
            (entries.get(source as usize), entries.get(target as usize))
        {
            must(
                vault.move_wiki_before(&space, &source.key, &target.key),
                "move wiki",
            );
        }
        refresh(&weak, &vault, &space);
    });

    let weak = window.as_weak();
    let vault_cb = vault.clone();
    let space = space_id.clone();
    bridge.on_open_journal(move || {
        let vault = vault_cb.borrow();
        must(vault.open_today_journal(&space), "journal");
        refresh(&weak, &vault, &space);
    });

    let weak = window.as_weak();
    let vault_cb = vault.clone();
    let space = space_id.clone();
    bridge.on_toggle_bin(move |index| {
        let vault = vault_cb.borrow();
        let entries = must(vault.bin_entries(&space), "bin");
        if let Some(entry) = entries.get(index as usize) {
            must(vault.toggle_bin_selection(&space, &entry.key), "select bin");
        }
        refresh(&weak, &vault, &space);
    });

    let weak = window.as_weak();
    let vault_cb = vault.clone();
    let space = space_id.clone();
    bridge.on_purge_bin(move || {
        let vault = vault_cb.borrow();
        must(vault.set_bin_mode(&space, "purge"), "purge mode");
        refresh(&weak, &vault, &space);
    });

    let weak = window.as_weak();
    let vault_cb = vault.clone();
    let space = space_id.clone();
    bridge.on_commit_bin(move || {
        let vault = vault_cb.borrow();
        must(vault.commit_bin(&space), "commit bin");
        refresh(&weak, &vault, &space);
    });

    let weak = window.as_weak();
    let vault_cb = vault.clone();
    let space = space_id.clone();
    bridge.on_confirm_delete(move |typed: SharedString| {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let current = window
            .global::<Sprint23Bridge>()
            .get_delete_summary()
            .to_string();
        if current.contains("deleted:yes") {
            return;
        }
        let typed = typed.to_string();
        let name = vault_cb
            .borrow()
            .space_profile(&space)
            .map(|profile| profile.name)
            .unwrap_or_default();
        let deleted = if typed.trim() == name && !name.is_empty() {
            vault_cb
                .borrow()
                .try_delete_space(&space, &typed)
                .unwrap_or(false)
        } else {
            false
        };
        let flag = if deleted { "yes" } else { "no" };
        window
            .global::<Sprint23Bridge>()
            .set_delete_summary(format!("space:{name}|typed:{typed}|deleted:{flag}").into());
    });

    let weak = window.as_weak();
    let vault_cb = vault;
    let space = space_id;
    bridge.on_advance_surface(move || {
        let vault = vault_cb.borrow();
        must(vault.advance_type_surfaces(&space), "surfaces");
        refresh(&weak, &vault, &space);
    });
}
