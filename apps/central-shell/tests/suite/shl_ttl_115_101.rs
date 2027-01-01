//! Dewey: `SHL.TTL.115.101.DSK` — the object tab strip above the object page. The
//! strip reports value `strip`, each tab `tab:<object-id>` (checked when active) and
//! each × `close:<object-id>`. The arrows report `previous` and `next`.

mod common;

use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub fn shl_ttl_115_101_object_tab_strip() {
    common::run_shell(|window| async move {
        let bridge = window.global::<central_shell::CentralUiBridge>();
        // The tab bar is off by default (the Home frame has none); turn it on as
        // the window menu's "Show tab bar" does.
        window
            .global::<central_shell::TitleMenuBridge>()
            .set_show_tabs(true);
        // The arrows and × are wired with the top bar.
        central_shell::install_topbar(&window, None);
        let template = bridge.get_active_object();
        let make = |id: &str, title: &str| {
            let mut c = template.clone();
            c.id = id.into();
            c.title = title.into();
            c
        };
        let cards = vec![
            make("obj-first", "First tab"),
            make("obj-second", "Second tab"),
        ];
        bridge.set_object_tabs(slint::ModelRc::from(std::rc::Rc::new(
            slint::VecModel::from(cards.clone()),
        )));
        struct Id {
            id: String,
        }
        let first = Id {
            id: "obj-first".into(),
        };
        let second = Id {
            id: "obj-second".into(),
        };
        let card = |id: &str| cards.iter().find(|c| c.id == id).cloned().unwrap();
        bridge.set_active_object(card(&first.id));
        bridge.set_active_view_mode("object_editor".into());
        {
            let weak = window.as_weak();
            let cards = cards.clone();
            bridge.on_open_object(move |id| {
                let window = weak.upgrade().unwrap();
                let bridge = window.global::<central_shell::CentralUiBridge>();
                if let Some(c) = cards.iter().find(|c| c.id == id) {
                    bridge.set_active_object(c.clone());
                }
            });
        }

        let strip = common::labeled(&window, "SHL.TTL.115.101.DSK@strip");
        assert_eq!(strip.len(), 1, "one tab strip");
        let tab_a = format!("SHL.TTL.115.101.DSK@tab:{}", first.id);
        let tab_b = format!("SHL.TTL.115.101.DSK@tab:{}", second.id);
        for key in [&tab_a, &tab_b] {
            let found = common::labeled(&window, key);
            assert_eq!(found.len(), 1, "{key}");
            assert!(common::inside(&strip[0], &found[0]), "{key} inside strip");
        }
        for id in [&first.id, &second.id] {
            assert_eq!(
                common::label_count(&window, &format!("SHL.TTL.115.101.DSK@close:{id}#button")),
                1,
                "close button for {id}"
            );
        }
        let checked = |key: &str| common::labeled(&window, key)[0].accessible_checked();
        assert_eq!(checked(&tab_a), Some(true), "active tab checked");
        assert_ne!(checked(&tab_b), Some(true), "other tab not checked");

        common::labeled(&window, &tab_b)[0]
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_active_object().id.as_str(), second.id);
        assert_eq!(checked(&tab_b), Some(true), "clicked tab is now checked");
        assert_ne!(checked(&tab_a), Some(true), "first tab unchecked");

        common::labeled(&window, "SHL.TTL.115.101.DSK@next")[0]
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(
            bridge.get_active_object().id.as_str(),
            first.id,
            "next wraps"
        );
        common::labeled(&window, "SHL.TTL.115.101.DSK@previous")[0]
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(bridge.get_active_object().id.as_str(), second.id);

        common::labeled(&window, &format!("SHL.TTL.115.101.DSK@close:{}", second.id))[0]
            .single_click(PointerEventButton::Left)
            .await;
        assert!(
            common::labeled(&window, &tab_b).is_empty(),
            "closed tab gone"
        );
        assert_eq!(
            bridge.get_active_object().id.as_str(),
            first.id,
            "the neighbouring tab opens"
        );
    });
}
