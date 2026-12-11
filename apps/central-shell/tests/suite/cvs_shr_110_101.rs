//! Dewey: `CVS.SHR.110.101.DSK` — Privacy & sharing chip row: a count per kind of
//! grantee, each chip filters the page.

#[path = "support/privacy.rs"]
mod privacy;

pub fn cvs_shr_110_101_chip_counts_filter_by_kind() {
    privacy::run(false, |w| async move {
        let chips = privacy::values(&w, "CVS.SHR.110.101.DSK");
        assert!(chips.iter().any(|c| c == "chip:ai:1"), "{chips:?}");
        assert!(chips.iter().any(|c| c == "chip:space:1"), "{chips:?}");
        assert!(chips.iter().any(|c| c == "chip:all:2"), "{chips:?}");
        privacy::click(&w, "CVS.SHR.110.101.DSK", "chip:ai:").await;
        assert!(privacy::checked(&w, "CVS.SHR.110.101.DSK", "chip:ai:"));
        let rows = privacy::values(&w, "CVS.SHR.110.102.DSK");
        assert!(rows.iter().any(|r| r.contains(":Claude:")), "{rows:?}");
        assert!(!rows.iter().any(|r| r.contains(":Family:")), "{rows:?}");
        privacy::click(&w, "CVS.SHR.110.101.DSK", "chip:all:").await;
        let rows = privacy::values(&w, "CVS.SHR.110.102.DSK");
        assert!(rows.iter().any(|r| r.contains(":Family:")), "{rows:?}");
    });
}
