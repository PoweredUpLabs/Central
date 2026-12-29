//! Vault entry, the "Just me" steps: template (#599), basic setup (#600), done (#601).

use std::cell::Cell;
use std::rc::Rc;

use ::i_slint_backend_testing::{init_no_event_loop, ElementHandle};
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, LogicalSize, SharedString};

slint::slint! {
    import { OnboardingChooseTemplate } from "ui/onboarding/choose-template.slint";
    import { OnboardingBasicSetup } from "ui/onboarding/basic-setup.slint";
    import { OnboardingSetupDone } from "ui/onboarding/setup-done.slint";

    export component TemplateHost inherits Window {
        in-out property <int> picked <=> screen.selected;
        in property <bool> can-skip;
        callback next <=> screen.next;
        callback skipped <=> screen.skipped;
        screen := OnboardingChooseTemplate { width: 100%; height: 100%; can-skip: root.can-skip; }
    }
    export component SetupHost inherits Window {
        in-out property <string> name <=> screen.name;
        in property <string> error;
        callback next <=> screen.next;
        screen := OnboardingBasicSetup { width: 100%; height: 100%; name-error: root.error; }
    }
    export component DoneHost inherits Window {
        callback next <=> screen.next;
        callback back <=> screen.back;
        screen := OnboardingSetupDone { width: 100%; height: 100%; }
    }
}

fn open(host: &impl ComponentHandle, width: f32, height: f32) {
    host.window().set_size(LogicalSize::new(width, height));
    host.show().unwrap();
}

fn counter() -> (Rc<Cell<u32>>, impl Fn() + 'static) {
    let count = Rc::new(Cell::new(0));
    let inner = count.clone();
    (count, move || inner.set(inner.get() + 1))
}

fn part(host: &impl ComponentHandle, label: &str) -> ElementHandle {
    let mut found = ElementHandle::find_by_accessible_label(host, label);
    let part = found.next().unwrap_or_else(|| panic!("no {label}"));
    assert!(found.next().is_none(), "more than one {label}");
    part
}

fn click(host: &impl ComponentHandle, label: &str) {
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

fn press(host: &impl ComponentHandle, key: impl Into<SharedString>) {
    let text = key.into();
    for event in [
        WindowEvent::KeyPressed { text: text.clone() },
        WindowEvent::KeyReleased { text },
    ] {
        host.window().dispatch_event(event);
    }
}

fn y(host: &impl ComponentHandle, label: &str) -> f32 {
    part(host, label).absolute_position().y
}

pub fn cntrl_f_287_template_can_be_picked_or_skipped() {
    init_no_event_loop();
    let host = TemplateHost::new().unwrap();
    let (next, on_next) = counter();
    let (skipped, on_skipped) = counter();
    host.on_next(on_next);
    host.on_skipped(on_skipped);
    open(&host, 1440.0, 900.0);
    assert!(ElementHandle::find_by_accessible_label(&host, "Not now")
        .next()
        .is_none());
    click(&host, "Continue");
    assert_eq!(next.get(), 0, "Continue waits for a template");
    assert!(
        ElementHandle::find_by_accessible_label(&host, "Journal")
            .next()
            .is_none(),
        "Journal is not offered for now"
    );
    click(&host, "Wiki");
    assert_eq!(host.get_picked(), 2);
    click(&host, "Continue");
    assert_eq!(next.get(), 1);

    host.set_can_skip(true);
    assert_eq!(y(&host, "Not now"), 584.0, "16px below Continue");
    click(&host, "Not now");
    assert_eq!((next.get(), skipped.get()), (1, 1));
}

pub fn cntrl_f_287_basic_setup_by_keyboard() {
    init_no_event_loop();
    let host = SetupHost::new().unwrap();
    let (next, on_next) = counter();
    host.on_next(on_next);
    open(&host, 1440.0, 900.0);
    assert!(
        ElementHandle::find_by_accessible_label(&host, "Daily notes")
            .next()
            .is_none(),
        "daily notes are not offered for now"
    );
    press(&host, "A");
    press(&host, "l");
    assert_eq!(host.get_name(), "Al", "typing goes straight into the name");
    press(&host, Key::Tab);
    press(&host, Key::Return);
    assert_eq!(next.get(), 1);

    let before = y(&host, "Continue");
    host.set_error("Enter a shorter name.".into());
    assert_eq!(y(&host, "Continue"), before, "an error moves nothing");
}

pub fn cntrl_f_287_setup_done_continues_with_enter() {
    init_no_event_loop();
    let host = DoneHost::new().unwrap();
    let (next, on_next) = counter();
    let (back, on_back) = counter();
    host.on_next(on_next);
    host.on_back(on_back);
    open(&host, 1440.0, 900.0);
    press(&host, Key::Return);
    assert_eq!(next.get(), 1);
    click(&host, "SHL.ENT.011.105.DSK");
    assert_eq!(back.get(), 1);
}

pub fn cntrl_f_287_just_me_screens_match_figma_places() {
    init_no_event_loop();
    let template = TemplateHost::new().unwrap();
    open(&template, 1440.0, 900.0);
    assert_eq!(
        (y(&template, "Blank"), y(&template, "Continue")),
        (316.0, 532.0)
    );
    let setup = SetupHost::new().unwrap();
    open(&setup, 1440.0, 900.0);
    assert_eq!(y(&setup, "Continue"), 434.0);
    let done = DoneHost::new().unwrap();
    open(&done, 1440.0, 900.0);
    assert_eq!(y(&done, "Continue"), 432.0);

    // Nothing is cut off in the smallest window.
    for host in [&template.window(), &setup.window(), &done.window()] {
        host.set_size(LogicalSize::new(360.0, 480.0));
    }
    let bottoms = [
        y(&template, "Continue"),
        y(&setup, "Continue"),
        y(&done, "Continue"),
    ];
    assert!(bottoms.iter().all(|top| top + 36.0 <= 480.0), "{bottoms:?}");
}

pub fn cntrl_f_292_vault_key_warning_and_no_keychain_copy() {
    slint::slint! {
        import { YourKeyScreen } from "ui/onboarding/your-key.slint";
        import { SaveYourKeyScreen } from "ui/onboarding/save-your-key.slint";

        export component KeyHost inherits Window {
            screen := YourKeyScreen { width: 100%; height: 100%; }
        }
        export component SaveHost inherits Window {
            in property <bool> keychain: true;
            screen := SaveYourKeyScreen { width: 100%; height: 100%; keychain: root.keychain; }
        }
    }
    init_no_event_loop();
    let shown = |host: &KeyHost, label: &str| {
        ElementHandle::find_by_accessible_label(host, label)
            .next()
            .map(|e| e.absolute_position().y)
    };
    let key = KeyHost::new().unwrap();
    open(&key, 1440.0, 1024.0);
    let lines = [
        "This is your vault key. Central never sends it to us, so we can’t recover it for you.",
        "Anyone who has it can open your vault.",
        "Copy it and keep it somewhere safe.",
    ]
    .map(|line| shown(&key, line));
    assert_eq!(
        lines,
        [Some(370.0), Some(390.0), Some(410.0)],
        "Figma 207:21337"
    );

    let save = SaveHost::new().unwrap();
    open(&save, 1440.0, 1024.0);
    let has = |label: &str| {
        ElementHandle::find_by_accessible_label(&save, label)
            .next()
            .is_some()
    };
    let claim = "Save my vault key on this device";
    assert!(has(claim));
    save.set_keychain(false);
    assert!(!has(claim), "no promise without a keychain");
    assert!(has("Protect my vault key with a password or PIN"));
    assert!(has(
        "No secure key store on this computer, so Central will protect your key with a password or PIN instead. That is less secure and not how Central normally works. Update this computer’s system or hardware to use a secure key store."
    ));
}
