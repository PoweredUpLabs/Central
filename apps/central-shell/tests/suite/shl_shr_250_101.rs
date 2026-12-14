//! Dewey: `SHL.SHR.250.101.DSK` — clicking a grantee opens its detail; Back closes it.

#[path = "support/privacy.rs"]
mod privacy;

pub fn shl_shr_250_101_grantee_detail_opens() {
    privacy::run(false, |w| async move {
        let key = privacy::grantee_key(&w, "Claude");
        privacy::click(&w, "SHL.SHR.110.102.DSK", &format!("grantee:{key}:")).await;
        let detail = privacy::values(&w, "SHL.SHR.250.101.DSK");
        assert!(
            detail.contains(&format!("detail:{key}:Claude")),
            "{detail:?}"
        );
        let grants = privacy::values(&w, "SHL.SHR.250.401.DSK");
        assert!(
            grants
                .iter()
                .any(|g| g.starts_with("grant:") && g.contains(":Space:")),
            "{grants:?}"
        );
        privacy::click(&w, "SHL.SHR.250.101.DSK", "back").await;
        assert!(!privacy::bridge(&w).get_detail_open());
        assert!(!privacy::values(&w, "SHL.SHR.110.102.DSK").is_empty());
    });
}
