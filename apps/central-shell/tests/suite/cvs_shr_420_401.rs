//! Dewey: `CVS.SHR.420.401.DSK` — a big switch-off (a whole grantee, a shared Space
//! object that can't come back) asks first; Cancel changes nothing.

#[path = "support/privacy.rs"]
mod privacy;

pub fn cvs_shr_420_401_confirm_before_big_switch_off() {
    privacy::run(false, |w| async move {
        let key = privacy::grantee_key(&w, "Family");
        privacy::click(&w, "CVS.SHR.110.102.DSK", &format!("switch:{key}")).await;
        let b = privacy::bridge(&w);
        assert!(b.get_confirm_open());
        let title = privacy::values(&w, "CVS.SHR.420.401.DSK");
        assert!(
            title
                .iter()
                .any(|t| t == "confirm:Turn off everything for Family?"),
            "{title:?}"
        );
        privacy::click(&w, "CVS.SHR.420.401.DSK", "confirm:no").await;
        assert!(!b.get_confirm_open());
        assert!(privacy::checked(
            &w,
            "CVS.SHR.110.102.DSK",
            &format!("switch:{key}")
        ));
        privacy::click(&w, "CVS.SHR.110.102.DSK", &format!("switch:{key}")).await;
        privacy::click(&w, "CVS.SHR.420.401.DSK", "confirm:yes").await;
        assert!(!b.get_confirm_open());
        assert!(!privacy::checked(
            &w,
            "CVS.SHR.110.102.DSK",
            &format!("switch:{key}")
        ));
    });
}
