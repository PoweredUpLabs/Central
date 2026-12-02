//! Compound-interest and 1099 self-employment estimate for `TOL.CAL.310.201.DSK`.
//!
//! Amounts are integer cents. Compounding truncates annually. Self-employment tax is
//! 15.3% of 92.35% of net 1099 profit (the Schedule SE wage base).

pub const ESTIMATE_PRINCIPAL_CENTS: i64 = 1_000_000;
pub const ESTIMATE_RATE_BPS: i32 = 500;
pub const ESTIMATE_YEARS: u32 = 10;
pub const ESTIMATE_NET_1099_CENTS: i64 = 8_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaxEstimate {
    pub future_value_cents: i64,
    pub se_tax_cents: i64,
}

pub fn estimate_compound_and_1099(
    principal_cents: i64,
    annual_rate_bps: i32,
    years: u32,
    net_1099_cents: i64,
) -> TaxEstimate {
    let mut value = principal_cents;
    let bps = i64::from(annual_rate_bps);
    for _ in 0..years {
        value += value * bps / 10_000;
    }
    let taxable_cents = net_1099_cents * 9_235 / 10_000;
    let se_tax_cents = taxable_cents * 153 / 1_000;
    TaxEstimate {
        future_value_cents: value,
        se_tax_cents,
    }
}

pub fn format_dollars(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let cents = cents.abs();
    format!("{sign}${}.{:02}", cents / 100, cents % 100)
}
