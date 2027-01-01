//! Dewey: `CVS.BLK.400.201.DSK` — New object, as in Anytype (Figma page 6, frame
//! 55:9715): the left rail's "New from template…" opens a 560px "Choose a type" card with one tab per
//! type, then the template picker (`CVS.SCM.400.101.DSK`) with Blank first
//! (`CVS.SCM.400.102.DSK`) and the type's templates, the default marked and picked.
//! Create sends the chosen type and template; Cancel, Esc and a click outside close it.
//! The old one-line "Create new object of type:" strip is gone.

use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::rc::Rc;

fn one(window: &central_shell::CentralShell, key: &str) -> ElementHandle {
    let found = dewey_select(window, key);
    assert_eq!(found.len(), 1, "expected one {key}, found {}", found.len());
    found.into_iter().next().expect(key)
}

fn near(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() < 1.5
}

fn object_type(key: &str, name: &str, default_template: &str) -> central_shell::UiObjectType {
    central_shell::UiObjectType {
        key: key.into(),
        name: name.into(),
        plural_name: name.into(),
        icon: "".into(),
        object_count: 0,
        is_system: true,
        is_selected: false,
        default_template_id: default_template.into(),
    }
}

fn template(id: &str, name: &str, target: &str) -> central_shell::UiTemplateCard {
    central_shell::UiTemplateCard {
        id: id.into(),
        name: name.into(),
        target_type: target.into(),
        block_preview: "".into(),
    }
}

fn texts(window: &central_shell::CentralShell, text: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(window, text).collect()
}

pub fn cvs_blk_400_201_new_object_dialog() {
    // What the dialog is given and what Create does, checked on the bridge first.
    crate::cvs_blk_400_201_create_types::create_types_and_blank_start();
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let window = central_shell::CentralShell::new().expect("shell window");
        window.show().unwrap();
        window
            .window()
            .set_size(slint::LogicalSize::new(1440.0, 900.0));
        let bridge = window.global::<central_shell::CentralUiBridge>();
        bridge.set_create_types(ModelRc::from(Rc::new(VecModel::from(vec![
            object_type("page", "Page", "tpl-meeting"),
            object_type("task", "Task", ""),
            object_type("person", "Contact", ""),
            object_type("invoice", "Invoice", ""),
            object_type("note", "Note", ""),
        ]))));
        window
            .global::<central_shell::TemplatesUiBridge>()
            .set_type_templates(ModelRc::from(Rc::new(VecModel::from(vec![
                template("tpl-meeting", "Meeting notes", "page"),
                template("tpl-weekly", "Weekly review", "page"),
                template("tpl-bug", "Bug report", "task"),
            ]))));
        let sidebar = window.global::<central_shell::SidebarUiBridge>();
        sidebar.set_default_type_key("page".into());
        let created: Rc<RefCell<Vec<(String, String)>>> = Rc::default();
        let log = Rc::clone(&created);
        sidebar.on_create_object(move |type_key, template_id| {
            log.borrow_mut()
                .push((type_key.to_string(), template_id.to_string()));
        });

        // Closed: no dialog, and the old strip never shows.
        assert!(dewey_select(&window, "CVS.BLK.400.201.DSK").is_empty());

        // "New from template…" in the left rail's create menu opens the dialog.
        sidebar.set_create_menu_open(true);
        slint::platform::update_timers_and_animations();
        let new = one(&window, "CVS.BLK.400.201.DSK-open");
        new.single_click(PointerEventButton::Left).await;
        assert!(bridge.get_quick_new_object_open());
        assert!(texts(&window, "Create new object of type:").is_empty());

        // A 560px card titled "Choose a type", below the top bar and centred.
        let card = one(&window, "CVS.BLK.400.201.DSK#groupbox");
        assert!(near(card.size().width, 560.0), "card {}", card.size().width);
        let card_x = card.absolute_position().x;
        let card_y = card.absolute_position().y;
        assert!(near(card_x + 280.0, 720.0), "centred: {card_x}");
        assert!(card_y >= 44.0, "card sits below the top bar: {card_y}");
        assert_eq!(texts(&window, "Choose a type").len(), 1);

        // One tab per type in order, on one row; the default type is chosen with its
        // default template picked and marked "Default".
        let tabs = dewey_select(&window, "CVS.BLK.400.201.DSK#tab");
        let keys: Vec<_> = tabs
            .iter()
            .map(|t| t.accessible_value().unwrap_or_default().to_string())
            .collect();
        assert_eq!(
            keys,
            [
                "type:page",
                "type:task",
                "type:person",
                "type:invoice",
                "type:note"
            ]
        );
        for pair in tabs.windows(2) {
            assert!(pair[1].absolute_position().x > pair[0].absolute_position().x);
            assert!(near(
                pair[1].absolute_position().y,
                pair[0].absolute_position().y
            ));
        }
        assert!(near(tabs[0].size().height, 33.0));
        assert_eq!(
            card.accessible_value().as_deref(),
            Some("open|page|tpl-meeting")
        );

        // Template picker: Blank first, then this type's templates only.
        let blank = one(&window, "CVS.SCM.400.102.DSK@blank");
        let meeting = one(&window, "CVS.SCM.400.101.DSK@tpl-meeting");
        let weekly = one(&window, "CVS.SCM.400.101.DSK@tpl-weekly");
        assert!(dewey_select(&window, "CVS.SCM.400.101.DSK@tpl-bug").is_empty());
        assert!(near(blank.size().height, 28.0));
        assert!(meeting.absolute_position().y > blank.absolute_position().y);
        assert!(weekly.absolute_position().y > meeting.absolute_position().y);
        assert!(blank.absolute_position().y > tabs[0].absolute_position().y);
        assert_eq!(
            meeting.accessible_description().as_deref(),
            Some("selected")
        );
        assert_eq!(texts(&window, "Default").len(), 1);
        assert_eq!(texts(&window, "Always available").len(), 1);

        // Task has no default template, so Blank is picked and only its template shows.
        one(&window, "CVS.BLK.400.201.DSK@type:task")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(card.accessible_value().as_deref(), Some("open|task|blank"));
        assert!(dewey_select(&window, "CVS.SCM.400.101.DSK@tpl-meeting").is_empty());
        let bug = one(&window, "CVS.SCM.400.101.DSK@tpl-bug");
        bug.single_click(PointerEventButton::Left).await;
        assert_eq!(
            card.accessible_value().as_deref(),
            Some("open|task|tpl-bug")
        );

        // Cancel and Create sit at the bottom right, Create last.
        let cancel = one(&window, "CVS.BLK.400.201.DSK@cancel");
        let create = one(&window, "CVS.BLK.400.201.DSK@create");
        assert!(create.absolute_position().x > cancel.absolute_position().x);
        assert!(cancel.absolute_position().y > bug.absolute_position().y);
        assert!(
            create.absolute_position().x + create.size().width <= card_x + 560.0,
            "Create inside the card"
        );

        // Create sends the chosen type and template and closes the dialog.
        create.single_click(PointerEventButton::Left).await;
        assert_eq!(
            created.borrow().as_slice(),
            [("task".to_string(), "tpl-bug".to_string())]
        );
        assert!(!bridge.get_quick_new_object_open());
        assert!(dewey_select(&window, "CVS.BLK.400.201.DSK").is_empty());

        // Reopened, it starts again on the default type; Blank creates an empty object.
        bridge.set_quick_new_object_open(true);
        slint::platform::update_timers_and_animations();
        let card = one(&window, "CVS.BLK.400.201.DSK#groupbox");
        assert_eq!(
            card.accessible_value().as_deref(),
            Some("open|page|tpl-meeting")
        );
        one(&window, "CVS.SCM.400.102.DSK@blank")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(card.accessible_value().as_deref(), Some("open|page|blank"));
        one(&window, "CVS.BLK.400.201.DSK@create")
            .single_click(PointerEventButton::Left)
            .await;
        assert_eq!(
            created.borrow().last().cloned(),
            Some(("page".to_string(), "blank".to_string()))
        );

        // Cancel closes without creating.
        bridge.set_quick_new_object_open(true);
        slint::platform::update_timers_and_animations();
        one(&window, "CVS.BLK.400.201.DSK@cancel")
            .single_click(PointerEventButton::Left)
            .await;
        assert!(!bridge.get_quick_new_object_open());
        assert_eq!(created.borrow().len(), 2);

        // Esc closes it too.
        bridge.set_quick_new_object_open(true);
        slint::platform::update_timers_and_animations();
        assert!(bridge.get_quick_new_object_open());
        let esc = SharedString::from(Key::Escape);
        window
            .window()
            .dispatch_event(WindowEvent::KeyPressed { text: esc.clone() });
        window
            .window()
            .dispatch_event(WindowEvent::KeyReleased { text: esc });
        assert!(!bridge.get_quick_new_object_open());
        assert_eq!(created.borrow().len(), 2);

        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}

include!("support/dewey_select.rs");
