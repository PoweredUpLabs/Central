//! Dewey: `CVS.SHR.210.101.DSK` — Table view: one row per object and grantee, with
//! search, On/Off/All, sort and paging (formerly the outbound shared-objects table).

#[path = "support/privacy.rs"]
mod privacy;

pub fn cvs_shr_210_101_outbound_shared_objects_table() {
    privacy::run(false, |w| async move {
        privacy::bridge(&w).invoke_set_view("table".into());
        let rows = privacy::values(&w, "CVS.SHR.210.101.DSK");
        assert!(
            rows.iter()
                .any(|r| r == "row:Trip plans:Claude:AI · Public remote:on"),
            "{rows:?}"
        );
        assert!(
            rows.iter().any(|r| r == "row:Trip plans:Family:Spaces:on"),
            "{rows:?}"
        );
        assert!(
            rows.iter()
                .any(|r| r == "row:Book flights:Claude:AI · Public remote:on"),
            "{rows:?}"
        );
        let total: usize = rows
            .iter()
            .find_map(|r| r.strip_prefix("total:"))
            .and_then(|n| n.parse().ok())
            .unwrap();
        assert!(total >= 3, "{rows:?}");
        privacy::bridge(&w).invoke_set_search("flights".into());
        let rows = privacy::values(&w, "CVS.SHR.210.101.DSK");
        assert!(
            !rows.iter().any(|r| r.starts_with("row:Trip plans")),
            "{rows:?}"
        );
        assert!(
            rows.iter().any(|r| r.starts_with("row:Book flights")),
            "{rows:?}"
        );
        privacy::bridge(&w).invoke_set_search("".into());
        privacy::click(&w, "CVS.SHR.210.101.DSK", "sort:object").await;
        assert_eq!(privacy::bridge(&w).get_sort(), "object");
        privacy::click(&w, "CVS.SHR.210.101.DSK", "sort:object").await;
        assert_eq!(privacy::bridge(&w).get_sort(), "-object");
    });
}
