//! `empty(period)` builds a statement row with every figure missing.

use paft_domain::ReportingPeriod;
use paft_fundamentals::{BalanceSheetRow, CashflowRow, IncomeStatementRow};

#[test]
fn empty_income_statement_row_keeps_period_and_has_no_figures() {
    let period = ReportingPeriod::annual(2024).unwrap();

    let row = IncomeStatementRow::empty(period.clone());

    assert_eq!(row.period, period);
    assert!(row.total_revenue.is_none());
}

#[test]
fn empty_balance_sheet_row_keeps_period_and_has_no_figures() {
    let period = ReportingPeriod::annual(2024).unwrap();

    let row = BalanceSheetRow::empty(period.clone());

    assert_eq!(row.period, period);
    assert!(row.total_assets.is_none());
}

#[test]
fn empty_cashflow_row_keeps_period_and_has_no_figures() {
    let period = ReportingPeriod::annual(2024).unwrap();

    let row = CashflowRow::empty(period.clone());

    assert_eq!(row.period, period);
    assert!(row.operating_cashflow.is_none());
    assert!(row.operating_cashflow_from_continuing_operations.is_none());
}
