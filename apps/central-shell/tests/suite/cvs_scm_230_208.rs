//! Dewey: `CVS.SCM.230.208.DSK` — a number drawn as a bar against a maximum.

#[path = "support/sprint22.rs"]
mod support;

use central_shell::Sprint22Surface;
use db_core::sprint22::number_bar;
use db_core::VaultManager;
use support::{drive, show, SPACE};

pub fn cvs_scm_230_208_number_bar() {
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    let dir = tempfile::tempdir().expect("vault");
    let vault = VaultManager::init_or_load(dir.path()).expect("vault");
    vault
        .set_number_bar_max(SPACE, "progress", 40.0)
        .expect("max");
    let inside = vault.number_bar_for(SPACE, "progress", 30.0).expect("bar");
    assert!((inside.ratio - 0.75).abs() < 1e-9);
    assert_eq!(inside.label(), "30/40:0.75");
    let clamped = number_bar(50.0, 40.0);
    assert!((clamped.ratio - 1.0).abs() < 1e-9);
    assert_eq!(clamped.label(), "50/40:1");
    let summary = format!("{}|{}", inside.label(), clamped.label());
    let expected = summary.clone();
    drive(move |window| async move {
        show(
            &window,
            Sprint22Surface {
                number_bar: summary,
                bar_ratio: 0.75,
                ..Sprint22Surface::default()
            },
            "CVS.SCM.230.208.DSK",
            &expected,
        )
    });
}
