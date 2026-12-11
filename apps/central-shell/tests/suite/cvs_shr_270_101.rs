//! Dewey: `CVS.SHR.270.101.DSK` — Activity: the audit trail, newest first.

#[path = "support/privacy.rs"]
mod privacy;

pub fn cvs_shr_270_101_activity_lists_changes() {
    privacy::run(false, |w| async move {
        let b = privacy::bridge(&w);
        b.invoke_set_view("table".into());
        let rows = b.get_table();
        let target = (0..slint::Model::row_count(&rows))
            .filter_map(|i| slint::Model::row_data(&rows, i))
            .find(|r| r.object == "Trip plans" && r.grantee == "Claude")
            .unwrap();
        b.invoke_toggle_row(target.grant_id.clone(), target.object_id.clone());
        b.invoke_set_view("activity".into());
        let events = privacy::values(&w, "CVS.SHR.270.101.DSK");
        assert_eq!(
            events.first().map(String::as_str),
            Some("event:Claude:Left out one object:Trip plans"),
            "{events:?}"
        );
    });
}
