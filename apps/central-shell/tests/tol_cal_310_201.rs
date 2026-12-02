/// Dewey: `TOL.CAL.310.201.DSK`
///
/// Shell dock estimator card is deferred (plugin toolbar). Estimate maths stay covered here.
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
}
