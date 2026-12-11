//! Dewey: `CVS.SHR.210.102.DSK` — "Shared with you": objects another Space shared in
//! (formerly the inbound shared-objects table).

#[path = "support/privacy.rs"]
mod privacy;

pub fn cvs_shr_210_102_inbound_shared_objects_table() {
    privacy::run(false, |w| async move {
        privacy::bridge(&w).invoke_set_view("inbound".into());
        let rows = privacy::values(&w, "CVS.SHR.210.102.DSK");
        assert!(
            rows.iter()
                .any(|r| r.starts_with("inbound:Trip plans:") && r.ends_with(":Family")),
            "{rows:?}"
        );
    });
}
