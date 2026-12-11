//! Dewey: `SHL.HST.030.002.WIN` — Windows app folders: vault, config, state, cache and crash reports.

use central_shell::host_linux::{app_dirs_for, HostOs};
use std::collections::HashMap;
use std::path::PathBuf;

fn env_map<'a>(pairs: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
    let map: HashMap<&str, &str> = pairs.iter().copied().collect();
    move |key| map.get(key).map(|v| (*v).to_string())
}

/// Dewey: `SHL.HST.030.002.WIN`
pub fn shl_hst_030_002_windows_app_dirs() {
    let env = env_map(&[
        ("APPDATA", r"C:\Users\joshua\AppData\Roaming"),
        ("LOCALAPPDATA", r"C:\Users\joshua\AppData\Local"),
    ]);
    let dirs = app_dirs_for(HostOs::Windows, &env);

    assert_eq!(
        dirs.data,
        PathBuf::from(r"C:\Users\joshua\AppData\Roaming\Central")
    );
    assert_eq!(
        dirs.config,
        PathBuf::from(r"C:\Users\joshua\AppData\Local\Central\config")
    );
    assert_eq!(
        dirs.state,
        PathBuf::from(r"C:\Users\joshua\AppData\Local\Central\state")
    );
    assert_eq!(
        dirs.cache,
        PathBuf::from(r"C:\Users\joshua\AppData\Local\Central\cache")
    );
    assert!(dirs.runtime.is_none(), "Windows has no XDG runtime dir");

    for path in [&dirs.data, &dirs.config, &dirs.state, &dirs.cache] {
        let s = path.to_string_lossy();
        assert!(
            !s.starts_with('.'),
            "Windows app dir must never be relative to the working folder: {s}"
        );
    }

    // Even when APPDATA/LOCALAPPDATA are absent, USERPROFILE fallback avoids `.`.
    let fallback_env = env_map(&[("USERPROFILE", r"C:\Users\joshua")]);
    let fallback = app_dirs_for(HostOs::Windows, &fallback_env);
    assert_eq!(
        fallback.data,
        PathBuf::from(r"C:\Users\joshua\AppData\Roaming\Central")
    );
    assert_eq!(
        fallback.state,
        PathBuf::from(r"C:\Users\joshua\AppData\Local\Central\state")
    );
}
