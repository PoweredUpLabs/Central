//! Pointer helpers for the Schedule's drags.

use central_shell::CentralShell;
use i_slint_backend_testing::ElementHandle;
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition};

use crate::i_slint_backend_testing;

/// The one element with this Dewey label whose value starts with `value`.
pub fn find(window: &CentralShell, label: &str, value: &str) -> Result<ElementHandle, String> {
    ElementHandle::find_by_accessible_label(window, label)
        .find(|e| {
            value.is_empty()
                || e.accessible_value()
                    .is_some_and(|v| v.as_str().starts_with(value))
        })
        .ok_or_else(|| format!("no {label} {value}"))
}

/// Press at `from`, move through, release at `to`.
pub fn drag(window: &CentralShell, from: (f32, f32), to: (f32, f32)) {
    let at = |p: (f32, f32)| LogicalPosition::new(p.0, p.1);
    let send = |event| window.window().dispatch_event(event);
    send(WindowEvent::PointerMoved { position: at(from) });
    send(WindowEvent::PointerPressed {
        position: at(from),
        button: PointerEventButton::Left,
    });
    for step in [0.5, 1.0] {
        send(WindowEvent::PointerMoved {
            position: at((
                from.0 + (to.0 - from.0) * step,
                from.1 + (to.1 - from.1) * step,
            )),
        });
    }
    send(WindowEvent::PointerReleased {
        position: at(to),
        button: PointerEventButton::Left,
    });
}
