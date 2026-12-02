//! Dewey: `SHL.SPC.250.201.DSK` — widgets open a link, a tree, a short list, a compact list, or a type default view.

#[path = "support/sprint19.rs"]
mod sprint19;

use db_core::{ObjectType, SidebarWidgetKind};
use slint::ComponentHandle;
use sprint19::{accessible_value, boot_vault, click_label, drive_shell, wait_until, SPACE};

pub fn shl_spc_250_201_sidebar_widgets_open_link_tree_or_list() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let boot = boot_vault(|vault| {
        let daily = vault
            .create_object(SPACE, ObjectType::Note, "Daily", None)
            .expect("daily");
        for title in ["Alpha", "Bravo", "Charlie", "Delta"] {
            vault
                .create_object(SPACE, ObjectType::Note, title, None)
                .expect(title);
        }
        vault
            .create_object_with_id("page-guides", SPACE, ObjectType::Page, "Guides", None)
            .expect("guides");
        vault
            .create_object_with_id("page-setup", SPACE, ObjectType::Page, "Setup", None)
            .expect("setup");
        vault
            .set_wiki_placement("page-guides", "", 0, true)
            .expect("folder");
        vault
            .set_wiki_placement("page-setup", "page-guides", 0, false)
            .expect("child");
        let widgets = [
            (
                "widget-single",
                "Daily link",
                SidebarWidgetKind::SingleLink,
                daily.id.as_str(),
            ),
            (
                "widget-tree",
                "Page tree",
                SidebarWidgetKind::Tree,
                "page-guides",
            ),
            (
                "widget-short",
                "Short notes",
                SidebarWidgetKind::ShortList,
                "note",
            ),
            (
                "widget-compact",
                "Compact notes",
                SidebarWidgetKind::CompactList,
                "note",
            ),
            (
                "widget-type",
                "Tasks",
                SidebarWidgetKind::TypeDefault,
                "task",
            ),
        ];
        for (index, (id, title, kind, target)) in widgets.into_iter().enumerate() {
            vault
                .upsert_sidebar_widget(SPACE, id, title, kind, target, index as i64)
                .expect(id);
        }
    });
    drive_shell(boot, |window| async move {
        let ready = "ready:single_link,tree,short_list,compact_list,type_default";
        let initial = accessible_value(&window, "SHL.SPC.250.201.DSK")?;
        if initial != ready {
            return Err(format!("widget kinds were {initial}"));
        }
        let expected = [
            "single_link:Daily",
            "tree:Guides/Setup",
            "short_list:Alpha|Bravo|Charlie",
            "compact_list:Alpha,Bravo,Charlie,Daily,Delta",
            "type_default:task:action",
        ];
        let bridge = window.global::<central_shell::CentralUiBridge>();
        for opened in expected {
            click_label(&window, "SHL.SPC.250.201.DSK").await?;
            let matched = wait_until(|| bridge.get_s19_opened().as_str() == opened).await;
            if !matched {
                return Err(format!(
                    "expected {opened}, opener was {}",
                    bridge.get_s19_opened()
                ));
            }
            if accessible_value(&window, "SHL.SPC.250.201.DSK")? != opened {
                return Err(format!("accessible value missed {opened}"));
            }
        }
        Ok(())
    });
}
