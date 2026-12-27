//! Vault entry, the team, friends and family, and community steps (#617 to #623).

use std::cell::Cell;
use std::rc::Rc;

use ::i_slint_backend_testing::{init_no_event_loop, ElementHandle};
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{
    ComponentHandle, LogicalPosition, LogicalSize, Model, ModelRc, SharedString, VecModel,
};

slint::slint! {
    import { OnboardingTeamSize } from "ui/onboarding/team-size.slint";
    import { OnboardingTeamRoles } from "ui/onboarding/team-roles.slint";
    import { OnboardingCommunityType } from "ui/onboarding/community-type.slint";
    import { OnboardingTeamPermissions } from "ui/onboarding/team-permissions.slint";
    import { OnboardingCommunityInvites } from "ui/onboarding/community-invites.slint";
    import { OnboardingGroupName } from "ui/onboarding/group-name.slint";
    import { OnboardingInviteMembers } from "ui/onboarding/invite-members.slint";

    export component ListHost inherits Window {
        in property <int> step;
        in-out property <int> picked: -1;
        callback next();
        callback skipped();
        if root.step == 0 : OnboardingTeamSize {
            width: 100%; height: 100%; selected <=> root.picked;
            next => { root.next(); } skipped => { root.skipped(); }
        }
        if root.step == 1 : OnboardingTeamRoles {
            width: 100%; height: 100%; selected <=> root.picked; next => { root.next(); }
        }
        if root.step == 2 : OnboardingCommunityType {
            width: 100%; height: 100%; selected <=> root.picked; next => { root.next(); }
        }
    }
    export component SwitchHost inherits Window {
        in property <bool> community;
        callback next();
        if !root.community : OnboardingTeamPermissions { width: 100%; height: 100%; next => { root.next(); } }
        if root.community : OnboardingCommunityInvites { width: 100%; height: 100%; next => { root.next(); } }
    }
    export component GroupHost inherits Window {
        in-out property <string> name <=> screen.name;
        callback next <=> screen.next;
        screen := OnboardingGroupName { width: 100%; height: 100%; }
    }
    export component InviteHost inherits Window {
        in-out property <string> email <=> screen.email;
        in-out property <string> error <=> screen.email-error;
        in property <[string]> invites;
        callback add <=> screen.add;
        callback remove <=> screen.remove;
        callback next <=> screen.next;
        screen := OnboardingInviteMembers { width: 100%; height: 100%; invites: root.invites; }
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

// The remove button of one invited address.
fn chip(host: &impl ComponentHandle, email: &str) -> Option<ElementHandle> {
    ElementHandle::find_by_accessible_label(host, "SHL.ENT.011.104.DSK")
        .find(|e| e.accessible_value().as_deref() == Some(&format!("remove:{email}")))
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

fn gone(host: &impl ComponentHandle, label: &str) -> bool {
    ElementHandle::find_by_accessible_label(host, label)
        .next()
        .is_none()
}

fn on(host: &impl ComponentHandle, label: &str) -> bool {
    part(host, label).accessible_checked().unwrap()
}

pub fn cntrl_f_305_lists_pick_and_continue() {
    init_no_event_loop();
    let host = ListHost::new().unwrap();
    let (next, on_next) = counter();
    let (skipped, on_skipped) = counter();
    host.on_next(on_next);
    host.on_skipped(on_skipped);
    open(&host, 1440.0, 900.0);
    // Step, a row, its number, and where Figma puts the first row and Continue.
    let steps = [
        (0, "6–20", 1, ("2–5", 316.0), 596.0),
        (1, "Member", 2, ("Admin", 316.0), 660.0),
        (2, "Invite only", 2, ("Public", 342.0), 558.0),
    ];
    for (count, (step, row, number, (first, top), bottom)) in (1..).zip(steps) {
        host.set_picked(-1);
        host.set_step(step);
        assert_eq!((y(&host, first), y(&host, "Continue")), (top, bottom));
        click(&host, "Continue");
        assert_eq!(next.get(), count - 1, "{row}: Continue waits for a pick");
        click(&host, row);
        assert_eq!(host.get_picked(), number);
        click(&host, "Continue");
        assert_eq!(next.get(), count);
        assert_eq!(
            gone(&host, "Not now"),
            step != 0,
            "only team size can be skipped"
        );
    }
    host.set_step(0);
    assert_eq!(y(&host, "Not now"), 648.0);
    click(&host, "Not now");
    assert_eq!((next.get(), skipped.get()), (3, 1));
}

pub fn cntrl_f_305_switches_start_as_in_figma() {
    init_no_event_loop();
    let host = SwitchHost::new().unwrap();
    let (next, on_next) = counter();
    host.on_next(on_next);
    open(&host, 1440.0, 900.0);
    let pages = [
        ["Invite members", "Create spaces", "Share outside the team"],
        ["Invite link", "Approve new members", "Members can invite"],
    ];
    for (community, rows) in [false, true].into_iter().zip(pages) {
        host.set_community(community);
        assert_eq!(rows.map(|row| on(&host, row)), [true, true, false]);
        assert_eq!(rows.map(|row| y(&host, row)), [342.0, 394.0, 446.0]);
        assert_eq!(y(&host, "Continue"), 522.0);
        // The first switch has the focus already.
        press(&host, " ");
        click(&host, rows[2]);
        assert_eq!(rows.map(|row| on(&host, row)), [false, true, true]);
        click(&host, "Continue");
    }
    assert_eq!(next.get(), 2);
}

pub fn cntrl_f_305_group_needs_a_name() {
    init_no_event_loop();
    let host = GroupHost::new().unwrap();
    let (next, on_next) = counter();
    host.on_next(on_next);
    open(&host, 1440.0, 900.0);
    assert_eq!(y(&host, "Continue"), 460.0);
    press(&host, Key::Return);
    click(&host, "Continue");
    assert_eq!(next.get(), 0, "a group needs a name");
    press(&host, "A");
    assert_eq!(host.get_name(), "A");
    press(&host, Key::Return);
    click(&host, "Continue");
    assert_eq!(next.get(), 2);
}

pub fn cntrl_f_305_invites_are_added_and_removed() {
    init_no_event_loop();
    let host = InviteHost::new().unwrap();
    let (next, on_next) = counter();
    host.on_next(on_next);
    let invites = Rc::new(VecModel::<SharedString>::default());
    host.set_invites(ModelRc::from(invites.clone()));
    // Stands in for the app: takes anything with an @.
    let (weak, list) = (host.as_weak(), invites.clone());
    host.on_add(move |email| {
        let host = weak.unwrap();
        if email.contains('@') {
            list.push(email);
            host.set_email("".into());
        } else {
            host.set_error("Not a valid email address".into());
        }
    });
    let list = invites.clone();
    host.on_remove(move |index| {
        list.remove(index as usize);
    });
    open(&host, 1440.0, 900.0);

    host.set_email("mom@example.com".into());
    press(&host, Key::Return);
    assert_eq!((invites.row_count(), next.get()), (1, 0), "Enter adds");
    assert_eq!(y(&host, "Continue"), 482.0);

    host.set_email("sam".into());
    click(&host, "Continue");
    assert_eq!(next.get(), 0, "a bad address stops Continue");
    assert_eq!(host.get_email(), "sam", "and stays to be fixed");
    press(&host, "x");
    assert_eq!(host.get_error(), "", "typing clears the error");

    host.set_email("sam@example.com".into());
    click(&host, "Continue");
    assert_eq!(
        (invites.row_count(), next.get()),
        (2, 1),
        "nothing typed is lost"
    );

    chip(&host, "mom@example.com")
        .expect("remove button")
        .invoke_accessible_default_action();
    assert_eq!(invites.row_data(0).unwrap(), "sam@example.com");
    // The focus is back in the field; Tab goes to the chip that is left.
    press(&host, Key::Tab);
    press(&host, Key::Return);
    assert_eq!(invites.row_count(), 0);
    press(&host, Key::Return);
    assert_eq!(next.get(), 2, "nobody has to be invited");

    // Many chips wrap instead of running out of the window.
    host.window().set_size(LogicalSize::new(360.0, 480.0));
    for name in ["anna", "ben", "carla", "dev"] {
        invites.push(format!("{name}@example.com").into());
    }
    let last = chip(&host, "dev@example.com").expect("last chip");
    assert!(last.absolute_position().x + last.size().width <= 344.0);
    let first = chip(&host, "anna@example.com").expect("first chip");
    assert!(last.absolute_position().y > first.absolute_position().y);
}

pub fn cntrl_f_305_tab_scrolls_to_the_buttons() {
    init_no_event_loop();
    let host = ListHost::new().unwrap();
    open(&host, 360.0, 480.0);
    host.set_picked(1);
    let bottom = |label: &str| y(&host, label) + part(&host, label).size().height;
    assert!(bottom("Not now") > 480.0);
    press(&host, Key::Tab);
    press(&host, Key::Tab);
    assert!(bottom("Not now") <= 480.0, "Tab brings it into view");
}
