// Finds UI elements by Dewey code. Several controls of one feature share a
// code, so a key can narrow the match: `CODE@value` keeps the element whose
// accessible-value is exactly `value`, `CODE@prefix*` keeps values that start
// with `prefix`, `CODE@!value` or `CODE@!prefix*` drops those matches (chain
// several as `CODE@!a@!b*`), and
// `CODE#role` keeps one accessible role (for example `#button`). A bare `CODE`
// returns every element with that code.
#[allow(dead_code)]
pub fn dewey_select(
    component: &impl slint::ComponentHandle,
    key: &str,
) -> Vec<i_slint_backend_testing::ElementHandle> {
    let (rest, role) = match key.split_once('#') {
        Some((rest, role)) => (rest, Some(role.to_ascii_lowercase())),
        None => (key, None),
    };
    let (code, value) = match rest.split_once('@') {
        Some((code, value)) => (code, Some(value)),
        None => (rest, None),
    };
    i_slint_backend_testing::ElementHandle::find_by_accessible_label(component, code)
        .filter(|element| match &role {
            Some(role) => element
                .accessible_role()
                .map(|r| format!("{r:?}").to_ascii_lowercase() == *role)
                .unwrap_or(false),
            None => true,
        })
        .filter(|element| match value {
            Some(want) => {
                let have = element.accessible_value().unwrap_or_default();
                let matches = |want: &str| match want.strip_suffix('*') {
                    Some(prefix) => have.starts_with(prefix),
                    None => have.as_str() == want,
                };
                match want.strip_prefix('!') {
                    // `@!a@!b*` drops every listed value.
                    Some(rest) => !rest.split("@!").any(matches),
                    None => matches(want),
                }
            }
            None => true,
        })
        .collect()
}
