//! Dewey: `CVS.SHR.210.401.DSK` — the per-row switch: one object off at once, no
//! confirm, with an Undo toast that puts it back.

#[path = "support/privacy.rs"]
mod privacy;

pub fn cvs_shr_210_401_one_click_revoke_share() {
    privacy::run(false, |w| async move {
        let b = privacy::bridge(&w);
        b.invoke_set_view("table".into());
        let row = |w: &privacy::Host| {
            privacy::values(w, "CVS.SHR.210.101.DSK")
                .into_iter()
                .find(|r| r.starts_with("row:Trip plans:Claude:"))
                .unwrap()
        };
        assert!(row(&w).ends_with(":on"));
        // Find Trip plans' Claude switch by matching the object id on the row.
        let rows = b.get_table();
        let target = (0..slint::Model::row_count(&rows))
            .filter_map(|i| slint::Model::row_data(&rows, i))
            .find(|r| r.object == "Trip plans" && r.grantee == "Claude")
            .unwrap();
        privacy::click(
            &w,
            "CVS.SHR.210.401.DSK",
            &format!("row:{}:{}", target.grant_id, target.object_id),
        )
        .await;
        assert!(!b.get_confirm_open(), "a single object acts at once");
        assert!(row(&w).ends_with(":off"), "{}", row(&w));
        assert!(b.get_toast_open() && b.get_toast_undo());
        privacy::click(&w, "CVS.SHR.210.401.DSK", "undo").await;
        assert!(row(&w).ends_with(":on"), "{}", row(&w));
    });
}
