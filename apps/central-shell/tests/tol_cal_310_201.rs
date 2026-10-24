mod common;

use common::label;
use slint::platform::PointerEventButton;
use slint::ComponentHandle;

/// Dewey: `TOL.CAL.310.201.DSK`
#[test]
fn tol_cal_310_201_compound_interest_1099_estimator() {
    let estimate = central_shell::estimate_compound_and_1099(
        central_shell::ESTIMATE_PRINCIPAL_CENTS,
        central_shell::ESTIMATE_RATE_BPS,
        central_shell::ESTIMATE_YEARS,
        central_shell::ESTIMATE_NET_1099_CENTS,
    );
    assert_eq!(estimate.future_value_cents, 1_628_891);
    assert_eq!(estimate.se_tax_cents, 1_130_364);
    assert_eq!(
        central_shell::format_dollars(estimate.future_value_cents),
        "$16288.91"
    );
    assert_eq!(
        central_shell::format_dollars(estimate.se_tax_cents),
        "$11303.64"
    );
    let expected = format!(
        "fv:{};se:{}",
        estimate.future_value_cents, estimate.se_tax_cents
    );

    common::with_shell(move |window| async move {
        let control = label(&window, "TOL.CAL.310.201.DSK");
        assert_eq!(control.len(), 1);
        assert_eq!(control[0].accessible_value().as_deref(), Some("idle"));
        control[0].single_click(PointerEventButton::Left).await;
        let control = label(&window, "TOL.CAL.310.201.DSK");
        assert_eq!(
            control[0].accessible_value().as_deref(),
            Some(expected.as_str())
        );
        assert_eq!(
            window
                .global::<central_shell::TolCalState>()
                .get_future_label()
                .as_str(),
            "$16288.91"
        );
        assert_eq!(
            window
                .global::<central_shell::TolCalState>()
                .get_tax_label()
                .as_str(),
            "$11303.64"
        );
    });
}
