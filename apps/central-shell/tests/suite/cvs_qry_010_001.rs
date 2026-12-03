//! Dewey: `CVS.QRY.010.001.DSK` — the view bar in Anytype's layout, and switching
//! layouts from its tabs.

#[path = "common/cvs_qry_cases.rs"]
mod cases;

pub fn cvs_qry_010_001_anytype_view_bar_layout() {
    cases::run(|| async {
        cases::anytype_view_bar_layout().await?;
        cases::view_tab_switcher().await
    });
}
