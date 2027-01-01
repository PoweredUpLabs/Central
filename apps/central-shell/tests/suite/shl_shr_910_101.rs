//! Dewey: `SHL.SHR.910.101.DSK` — nothing shared: "Only you can see your objects."

#[path = "support/privacy.rs"]
mod privacy;

pub fn shl_shr_910_101_empty_state() {
    privacy::run(true, |w| async move {
        assert_eq!(
            privacy::values(&w, "SHL.SHR.910.101.DSK"),
            vec!["empty".to_string()]
        );
        assert!(privacy::values(&w, "SHL.SHR.110.102.DSK").is_empty());
    });
}
