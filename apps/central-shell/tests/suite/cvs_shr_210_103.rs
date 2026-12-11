//! Dewey: `CVS.SHR.210.103.DSK` — the Table's Group by Space.

#[path = "support/privacy.rs"]
mod privacy;

pub fn cvs_shr_210_103_group_grants_by_space() {
    privacy::run(false, |w| async move {
        privacy::bridge(&w).invoke_set_view("table".into());
        assert!(!privacy::values(&w, "CVS.SHR.210.103.DSK")
            .iter()
            .any(|v| v.starts_with("space:")));
        privacy::click(&w, "CVS.SHR.210.103.DSK", "group-by-space").await;
        assert!(privacy::bridge(&w).get_group_by_space());
        let heads: Vec<String> = privacy::values(&w, "CVS.SHR.210.103.DSK")
            .into_iter()
            .filter(|v| v.starts_with("space:"))
            .collect();
        assert_eq!(
            heads.len(),
            1,
            "one Space holds every shared object: {heads:?}"
        );
    });
}
