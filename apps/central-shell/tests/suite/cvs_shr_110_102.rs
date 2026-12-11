//! Dewey: `CVS.SHR.110.102.DSK` — one card per kind, one row per grantee with its
//! tier, what it sees, its private-properties rule and a switch.

#[path = "support/privacy.rs"]
mod privacy;

pub fn cvs_shr_110_102_grantee_cards() {
    privacy::run(false, |w| async move {
        let rows = privacy::values(&w, "CVS.SHR.110.102.DSK");
        let claude = rows
            .iter()
            .find(|r| r.starts_with("grantee:key:") && r.contains(":Claude:"))
            .unwrap_or_else(|| panic!("{rows:?}"));
        assert!(
            claude.contains(":Public remote:Sees 1 Space · "),
            "{claude}"
        );
        assert!(claude.ends_with(":Private properties: never"), "{claude}");
        let family = rows
            .iter()
            .find(|r| r.contains(":Family:"))
            .unwrap_or_else(|| panic!("{rows:?}"));
        assert!(family.contains("Sees 1 Space · 1 object"), "{family}");
        let key = privacy::grantee_key(&w, "Claude");
        assert!(privacy::checked(
            &w,
            "CVS.SHR.110.102.DSK",
            &format!("switch:{key}")
        ));
    });
}
