//! Dewey: `CVS.SCM.230.201/206/207/204`, `CVS.SCM.220.205/204`, `CVS.SCM.400.102`,
//! `CVS.SCM.230.203`, `CVS.SCM.210.203` — the hidden 8x8 schema test probes in the
//! window's top-left corner must not exist in a normal run, because a click
//! there changes the vault.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use central_shell::{harness_probes_enabled, wire_schema_ui, CentralShell, HARNESS_PROBES_ENV};
use db_core::VaultManager;
use i_slint_backend_testing::ElementHandle;
use slint::ComponentHandle;

const PROBE_LABELS: [&str; 9] = [
    "CVS.SCM.230.201.DSK",
    "CVS.SCM.230.206.DSK",
    "CVS.SCM.230.207.DSK",
    "CVS.SCM.230.204.DSK",
    "CVS.SCM.220.205.DSK",
    "CVS.SCM.400.102.DSK",
    "CVS.SCM.220.204.DSK",
    "CVS.SCM.230.203.DSK",
    "CVS.SCM.210.203.DSK",
];

pub fn cvs_scm_230_probes_hidden_in_normal_runs() {
    // The switch reads only the named variable, and only an explicit yes turns it on.
    assert!(!harness_probes_enabled(&|_| None));
    assert!(!harness_probes_enabled(&|_| Some("0".into())));
    assert!(!harness_probes_enabled(&|_| Some(String::new())));
    assert!(harness_probes_enabled(&|key| {
        (key == HARNESS_PROBES_ENV).then(|| "1".to_string())
    }));

    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    // Make sure a developer's shell does not turn the probes on for this check.
    std::env::remove_var(HARNESS_PROBES_ENV);
    let dir = tempfile::tempdir().expect("temp vault");
    let vault = Arc::new(Mutex::new(
        VaultManager::init_or_load(dir.path()).expect("vault"),
    ));
    let failure = Rc::new(RefCell::new(String::new()));
    let slot = failure.clone();
    slint::spawn_local(async move {
        let outcome: Result<(), String> = (|| {
            let window = CentralShell::new().map_err(|err| err.to_string())?;
            wire_schema_ui(&window, vault);
            if window
                .global::<central_shell::SchemaUiBridge>()
                .get_harness_probes()
            {
                return Err("harness probes are on after wire_schema_ui".into());
            }
            window.show().map_err(|err| err.to_string())?;
            for label in PROBE_LABELS {
                let found = ElementHandle::find_by_accessible_label(&window, label).count();
                if found != 0 {
                    return Err(format!(
                        "{label}: {found} hidden probe button(s) still present"
                    ));
                }
            }
            Ok(())
        })();
        if let Err(err) = outcome {
            *slot.borrow_mut() = err;
        }
        let _ = slint::quit_event_loop();
    })
    .expect("spawn probe check");
    slint::run_event_loop().expect("event loop");
    let message = failure.borrow().clone();
    assert!(message.is_empty(), "{message}");
}
