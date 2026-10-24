//! Dewey: `SHL.SET.230.201.DSK` — local API keys scoped to chosen Spaces and read or read-write.

include!("support/sprint20_harness.rs");

#[test]
fn shl_set_230_201_local_api_keys_scoped_to_spaces_and_access() {
    run_sprint20(|window| async move {
        click_label(&window, "SHL.SET.230.201.DSK").await;
        let read_key = label_value(&window, "SHL.SET.230.201.DSK");
        assert!(read_key.contains("spaces:Alpha"), "{read_key}");
        assert!(read_key.contains("access:read"), "{read_key}");
        assert!(!read_key.contains("access:read-write"), "{read_key}");
        assert!(!read_key.contains("Beta"), "{read_key}");
        assert!(read_key.contains("write:denied"), "{read_key}");
        assert!(read_key.contains("other:denied"), "{read_key}");
        click_label(&window, "SHL.SET.230.201.DSK").await;
        let write_key = label_value(&window, "SHL.SET.230.201.DSK");
        assert!(write_key.contains("spaces:Alpha"), "{write_key}");
        assert!(write_key.contains("access:read-write"), "{write_key}");
        assert!(!write_key.contains("Beta"), "{write_key}");
        assert!(write_key.contains("write:allowed"), "{write_key}");
        assert!(write_key.contains("other:denied"), "{write_key}");
    });
}
