//! Vault entry, "Create a new space" (#598).

use std::cell::Cell;
use std::rc::Rc;

use ::i_slint_backend_testing::{init_no_event_loop, ElementHandle};
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, LogicalSize, SharedString};

slint::slint! {
    import { OnboardingCreateSpace } from "ui/onboarding/create-space.slint";

    export component SpaceHost inherits Window {
        in-out property <int> picked <=> screen.selected;
        callback next <=> screen.next;
        callback back <=> screen.back;
        screen := OnboardingCreateSpace { width: 100%; height: 100%; }
    }
}

struct Screen {
    host: SpaceHost,
    next: Rc<Cell<u32>>,
    back: Rc<Cell<u32>>,
}

fn screen(width: f32, height: f32) -> Screen {
    init_no_event_loop();
    let host = SpaceHost::new().unwrap();
    host.window().set_size(LogicalSize::new(width, height));
    let (next, back) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let count = next.clone();
    host.on_next(move || count.set(count.get() + 1));
    let count = back.clone();
    host.on_back(move || count.set(count.get() + 1));
    host.show().unwrap();
    Screen { host, next, back }
}

fn part(host: &SpaceHost, label: &str) -> ElementHandle {
    let mut found = ElementHandle::find_by_accessible_label(host, label);
    let part = found.next().unwrap_or_else(|| panic!("no {label}"));
    assert!(found.next().is_none(), "more than one {label}");
    part
}

fn click(host: &SpaceHost, label: &str) {
    let part = part(host, label);
    let (at, size) = (part.absolute_position(), part.size());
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

fn press(host: &SpaceHost, key: impl Into<SharedString>) {
    let text = key.into();
    for event in [
        WindowEvent::KeyPressed { text: text.clone() },
        WindowEvent::KeyReleased { text },
    ] {
        host.window().dispatch_event(event);
    }
}

pub fn cntrl_f_286_continue_waits_for_a_choice() {
    let s = screen(1440.0, 900.0);
    assert_eq!(s.host.get_picked(), -1, "nothing is picked at first");
    let cont = part(&s.host, "Continue");
    assert_eq!(cont.accessible_enabled(), Some(false));
    click(&s.host, "Continue");
    cont.invoke_accessible_default_action();
    assert_eq!(s.next.get(), 0);

    click(&s.host, "Friends and family");
    assert_eq!(s.host.get_picked(), 2);
    assert_eq!(cont.accessible_enabled(), Some(true));
    click(&s.host, "Continue");
    assert_eq!(s.next.get(), 1);

    click(&s.host, "SHL.ENT.011.105.DSK");
    assert_eq!(s.back.get(), 1);
}

pub fn cntrl_f_286_keyboard_alone() {
    let s = screen(1440.0, 900.0);
    press(&s.host, Key::Return);
    assert_eq!(s.next.get(), 0, "Enter does nothing before a choice");
    press(&s.host, " ");
    assert_eq!(s.host.get_picked(), 0);
    press(&s.host, Key::DownArrow);
    assert_eq!(s.host.get_picked(), 1);
    press(&s.host, Key::Return);
    assert_eq!(s.next.get(), 1);
    press(&s.host, Key::Tab);
    press(&s.host, " ");
    assert_eq!(s.next.get(), 2, "Tab goes from the choices to Continue");
    press(&s.host, Key::Tab);
    press(&s.host, Key::Return);
    assert_eq!(s.back.get(), 1, "then to Back");
}

pub fn cntrl_f_286_fits_the_smallest_window() {
    let s = screen(360.0, 480.0);
    for label in ["Just me", "Community", "Continue", "SHL.ENT.011.105.DSK"] {
        let part = part(&s.host, label);
        let (at, size) = (part.absolute_position(), part.size());
        assert!(
            at.x >= 0.0 && at.x + size.width <= 360.0,
            "{label} is too wide"
        );
        assert!(
            at.y >= 0.0 && at.y + size.height <= 480.0,
            "{label} is cut off"
        );
    }
    // The same place as in the Figma frame at its own size.
    s.host.window().set_size(LogicalSize::new(1440.0, 900.0));
    let first = part(&s.host, "Just me").absolute_position();
    assert_eq!((first.x, first.y), (480.0, 316.0));
    let cont = part(&s.host, "Continue");
    assert_eq!(cont.absolute_position().y, 596.0);
}

/// Dewey: `SHL.SET.010.002.DSK`
pub fn cntrl_f_286_screen_carries_its_code() {
    let s = screen(1440.0, 900.0);
    part(&s.host, "SHL.SET.010.002.DSK");
}
