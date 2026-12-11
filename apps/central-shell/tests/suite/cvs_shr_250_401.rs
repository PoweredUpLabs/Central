//! Dewey: `CVS.SHR.250.401.DSK` — the detail's switches: private properties follow the
//! tier, one switch per Space, type or object, and "Turn off everything".

#[path = "support/privacy.rs"]
mod privacy;

pub fn cvs_shr_250_401_detail_switches() {
    privacy::run(false, |w| async move {
        let key = privacy::grantee_key(&w, "Claude");
        privacy::click(&w, "CVS.SHR.110.102.DSK", &format!("grantee:{key}:")).await;
        // Public remote never gets private properties: the switch is off and locked.
        let private = privacy::find(&w, "CVS.SHR.250.401.DSK", &format!("private:{key}")).unwrap();
        assert_eq!(private.accessible_checked(), Some(false));
        assert_eq!(private.accessible_enabled(), Some(false));
        assert!(privacy::checked(&w, "CVS.SHR.250.401.DSK", "grant:"));
        // Turn off everything asks first, then switches every grant off.
        privacy::click(&w, "CVS.SHR.250.401.DSK", &format!("everything:{key}")).await;
        assert!(privacy::bridge(&w).get_confirm_open());
        privacy::click(&w, "CVS.SHR.420.401.DSK", "confirm:yes").await;
        assert!(!privacy::checked(&w, "CVS.SHR.250.401.DSK", "grant:"));
        privacy::click(&w, "CVS.SHR.250.101.DSK", "back").await;
        let rows = privacy::values(&w, "CVS.SHR.110.102.DSK");
        assert!(
            rows.iter()
                .any(|r| r.contains(":Claude:Public remote:Off:")),
            "{rows:?}"
        );
    });
}
