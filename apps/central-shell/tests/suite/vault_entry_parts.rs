//! Shared parts of the vault entry screens: text field (#580), choice list and switch (#581).

use ::i_slint_backend_testing::{init_no_event_loop, ElementHandle};
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, LogicalSize, SharedString};

slint::slint! {
    import { EntryField } from "ui/components/entry-field.slint";
    import { EntryChoices, EntrySwitchRow } from "ui/components/entry-choices.slint";

    export component Host inherits Window {
        width: 500px;
        height: 500px;
        in-out property <string> text <=> field.text;
        in property <string> error;
        in-out property <int> picked <=> choices.selected;
        in-out property <bool> on <=> row.checked;
        out property <length> below-field: choices.y;
        out property <bool> outline: choices.outline-shown;
        callback accepted();
        public function focus-field() { field.focus(); }
        public function focus-choices() { choices.focus(); }
        public function focus-switch() { row.focus(); }

        VerticalLayout {
            alignment: start;
            field := EntryField { placeholder: "Vault name"; error: root.error; code: "field"; }
            choices := EntryChoices {
                options: ["Just me", "Team", "Community"];
                code: "choices";
                accepted => { root.accepted(); }
            }
            row := EntrySwitchRow { label: "Daily notes"; code: "switch"; }
        }
    }
}

fn host() -> Host {
    init_no_event_loop();
    let host = Host::new().unwrap();
    host.window().set_size(LogicalSize::new(500.0, 500.0));
    host.show().unwrap();
    host
}

fn press(host: &Host, text: impl Into<SharedString>) {
    let text = text.into();
    for event in [
        WindowEvent::KeyPressed { text: text.clone() },
        WindowEvent::KeyReleased { text },
    ] {
        host.window().dispatch_event(event);
    }
}

fn click(host: &Host, label: &str) {
    let row = ElementHandle::find_by_accessible_label(host, label)
        .next()
        .unwrap();
    let (at, size) = (row.absolute_position(), row.size());
    let position = LogicalPosition::new(at.x + size.width / 2.0, at.y + size.height / 2.0);
    let button = PointerEventButton::Left;
    for event in [
        WindowEvent::PointerMoved { position },
        WindowEvent::PointerPressed { position, button },
        WindowEvent::PointerReleased { position, button },
    ] {
        host.window().dispatch_event(event);
    }
}

fn shows(host: &Host, id: &str) -> bool {
    ElementHandle::find_by_element_id(host, id).next().is_some()
}

pub fn cntrl_f_268_placeholder_hides_on_the_first_character() {
    let host = host();
    assert!(shows(&host, "EntryField::hint"));
    host.invoke_focus_field();
    assert!(shows(&host, "EntryField::hint"), "focus alone keeps it");
    press(&host, " ");
    assert_eq!(host.get_text(), " ");
    assert!(!shows(&host, "EntryField::hint"));
    press(&host, Key::Backspace);
    assert!(shows(&host, "EntryField::hint"));
}

pub fn cntrl_f_268_error_line_moves_nothing() {
    let host = host();
    let before = host.get_below_field();
    assert_eq!(before, 60.0, "40px field and 20px kept free");
    assert!(!shows(&host, "EntryField::error-line"));
    host.set_error("Enter a name.".into());
    assert!(shows(&host, "EntryField::error-line"));
    assert_eq!(host.get_below_field(), before);
}

pub fn cntrl_f_269_one_choice_by_mouse() {
    let host = host();
    assert_eq!(host.get_picked(), -1);
    click(&host, "Team");
    assert_eq!(host.get_picked(), 1);
    click(&host, "Community");
    let checked: Vec<_> = ["Just me", "Team", "Community"]
        .into_iter()
        .filter(|label| {
            ElementHandle::find_by_accessible_label(&host, label)
                .next()
                .unwrap()
                .accessible_checked()
                == Some(true)
        })
        .collect();
    assert_eq!(checked, ["Community"]);
}

pub fn cntrl_f_269_choices_by_keyboard() {
    let host = host();
    let accepted = std::rc::Rc::new(std::cell::Cell::new(0));
    host.on_accepted({
        let accepted = accepted.clone();
        move || accepted.set(accepted.get() + 1)
    });
    host.invoke_focus_choices();
    assert!(!host.get_outline(), "no outline before a key is used");
    press(&host, " ");
    assert!(host.get_outline());
    assert_eq!(host.get_picked(), 0);
    press(&host, Key::UpArrow);
    assert_eq!(host.get_picked(), 0, "stops at the first row");
    for _ in 0..4 {
        press(&host, Key::DownArrow);
    }
    assert_eq!(host.get_picked(), 2, "stops at the last row");
    press(&host, Key::Return);
    assert_eq!(accepted.get(), 1);
    click(&host, "Team");
    assert!(!host.get_outline(), "a click hides it");
}

pub fn cntrl_f_269_switch_by_mouse_and_keyboard() {
    let host = host();
    click(&host, "Daily notes");
    assert!(host.get_on());
    host.invoke_focus_switch();
    press(&host, " ");
    assert!(!host.get_on());
    press(&host, Key::Return);
    assert!(host.get_on());
}
