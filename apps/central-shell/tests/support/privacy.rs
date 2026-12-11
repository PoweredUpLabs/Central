//! Helpers for Settings › Privacy & sharing tests (#218). The host seeds one API key
//! ("Claude", Public remote), a note "Trip plans" shared to a Space "Family", and a task.
#![allow(dead_code)]

use i_slint_backend_testing::ElementHandle;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

pub type Host = central_shell::SettingsPrivacyHost;

/// Run `body` against a fresh page (seeded unless `empty`).
pub fn run<F, Fut>(empty: bool, body: F)
where
    F: FnOnce(Host) -> Fut + 'static,
    Fut: std::future::Future<Output = ()> + 'static,
{
    crate::i_slint_backend_testing::init_integration_test_with_system_time();
    slint::spawn_local(async move {
        let window = Host::new().expect("privacy host");
        window
            .window()
            .set_size(slint::LogicalSize::new(1000.0, 1400.0));
        if empty {
            central_shell::wire_settings_privacy_host_empty(&window).expect("wire");
        } else {
            central_shell::wire_settings_privacy_host(&window).expect("wire");
        }
        window.show().unwrap();
        body(window).await;
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    slint::run_event_loop().unwrap();
}

pub fn bridge(window: &Host) -> central_shell::SettingsPrivacyBridge<'_> {
    window.global::<central_shell::SettingsPrivacyBridge>()
}

/// Accessible values of every element labelled `code`.
pub fn values(window: &Host, code: &str) -> Vec<String> {
    ElementHandle::find_by_accessible_label(window, code)
        .filter_map(|el| el.accessible_value().map(|v| v.to_string()))
        .collect()
}

pub fn find(window: &Host, code: &str, value_prefix: &str) -> Option<ElementHandle> {
    ElementHandle::find_by_accessible_label(window, code).find(|el| {
        el.accessible_value()
            .is_some_and(|v| v.starts_with(value_prefix))
    })
}

pub async fn click(window: &Host, code: &str, value_prefix: &str) {
    find(window, code, value_prefix)
        .unwrap_or_else(|| panic!("{code} {value_prefix}: {:?}", values(window, code)))
        .single_click(PointerEventButton::Left)
        .await;
}

pub fn checked(window: &Host, code: &str, value_prefix: &str) -> bool {
    find(window, code, value_prefix)
        .and_then(|el| el.accessible_checked())
        .unwrap_or(false)
}

/// The grantee key of the first row whose label is `label`.
pub fn grantee_key(window: &Host, label: &str) -> String {
    values(window, "CVS.SHR.110.102.DSK")
        .into_iter()
        .find_map(|v| {
            let rest = v.strip_prefix("grantee:")?;
            // grantee:<key>:<label>:... where key itself holds one ':'.
            let parts: Vec<&str> = rest.splitn(4, ':').collect();
            (parts.get(2) == Some(&label)).then(|| format!("{}:{}", parts[0], parts[1]))
        })
        .unwrap_or_else(|| {
            panic!(
                "no grantee {label}: {:?}",
                values(window, "CVS.SHR.110.102.DSK")
            )
        })
}
