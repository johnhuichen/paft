//! Serde tests for the financial statement rows.
//!
//! These pin the exact JSON wire format of the statement rows - field names,
//! the encoding of each value type, and missing-field behaviour - so that a
//! change to any of them is a deliberate, visible break rather than a silent
//! one for stored payloads and provider mappers.

use paft_decimal::Decimal;
use paft_domain::ReportingPeriod;
use paft_fundamentals::{BalanceSheetRow, CashflowRow, IncomeStatementRow, MaturitySchedule};
use paft_money::{Currency, IsoCurrency, Money, Price, QuantityAmount};
use serde_json::{Value, from_str, json, to_string};
use std::str::FromStr;

fn usd(amount: &str) -> Money {
    Money::new(
        Decimal::from_str(amount).unwrap(),
        Currency::Iso(IsoCurrency::USD),
    )
    .unwrap()
}

fn usd_price(amount: &str) -> Price {
    Price::new(
        Decimal::from_str(amount).unwrap(),
        Currency::Iso(IsoCurrency::USD),
    )
}

fn shares(amount: &str) -> QuantityAmount {
    QuantityAmount::from_decimal(Decimal::from_str(amount).unwrap()).unwrap()
}

fn income_row() -> IncomeStatementRow {
    IncomeStatementRow {
        period: ReportingPeriod::annual(2024).unwrap(),
        total_revenue: Some(usd("10000").into()),
        cost_of_revenue: Some(usd("-4000").into()),
        gross_profit: Some(usd("6000").into()),
        research_and_development: Some(usd("-1000").into()),
        selling_general_and_administrative: Some(usd("-1500").into()),
        operating_expenses: Some(usd("-2500").into()),
        operating_income: Some(usd("3500").into()),
        interest_income: Some(usd("120").into()),
        net_interest_income: Some(usd("-80").into()),
        interest_expense: Some(usd("-200").into()),
        // Expenses are negative, as Yahoo sends them.
        // ebit = pretax_income - interest_expense - interest_income
        //      = 3420 - (-200) - 120; ebitda = ebit - d&a = 3500 - (-600).
        ebit: Some(usd("3500").into()),
        ebitda: Some(usd("4100").into()),
        pretax_income: Some(usd("3420").into()),
        income_tax_expense: Some(usd("-700").into()),
        depreciation_and_amortization: Some(usd("-600").into()),
        net_income_from_continuing_operations: Some(usd("2720").into()),
        net_income_including_noncontrolling_interests: Some(usd("2720").into()),
        net_income: Some(usd("2720").into()),
        net_income_common_stockholders: Some(usd("2700").into()),
        diluted_net_income_common_stockholders: Some(usd("2690").into()),
        normalized_net_income: Some(usd("2650").into()),
        total_unusual_items: Some(usd("-90").into()),
        tax_effect_of_unusual_items: Some(usd("-20").into()),
        irregular_income_expenses: Some(usd("10").into()),
        net_investment_income: Some(usd("10").into()),
        dividend_and_investment_income: Some(usd("10").into()),
        income_from_associates_and_joint_ventures: Some(usd("10").into()),
        foreign_exchange_gain_loss: Some(usd("10").into()),
        stock_based_compensation: Some(usd("150").into()),
        tax_rate: Some(Decimal::from_str("0.17").unwrap().into()),
        basic_eps: Some(usd_price("2.72").into()),
        diluted_eps: Some(usd_price("2.69").into()),
        basic_average_shares: Some(shares("1000000.25").into()),
        diluted_average_shares: Some(shares("1010000.5").into()),
    }
}

fn cashflow_row() -> CashflowRow {
    CashflowRow {
        period: ReportingPeriod::annual(2024).unwrap(),
        operating_cashflow: Some(usd("1200").into()),
        operating_cashflow_from_continuing_operations: Some(usd("1000").into()),
        capital_expenditures: Some(usd("-300").into()),
        purchase_of_business: Some(usd("-200").into()),
        free_cash_flow: Some(usd("900").into()),
        net_income: Some(usd("700").into()),
        depreciation_and_amortization: Some(usd("250").into()),
        stock_based_compensation: Some(usd("80").into()),
        change_in_working_capital: Some(usd("-40").into()),
        net_investment_income_adjustment: Some(usd("-5").into()),
        dividend_and_interest_income_adjustment: Some(usd("-5").into()),
        associates_and_joint_ventures_adjustment: Some(usd("-5").into()),
        foreign_exchange_gain_loss_adjustment: Some(usd("-5").into()),
        irregular_income_adjustment: Some(usd("-5").into()),
        asset_retirement_obligation_accretion_adjustment: Some(usd("-5").into()),
        investing_cashflow: Some(usd("-500").into()),
        financing_cashflow: Some(usd("-10").into()),
        issuance_of_debt: Some(usd("300").into()),
        repayment_of_debt: Some(usd("-150").into()),
        repurchase_of_capital_stock: Some(usd("-100").into()),
        cash_dividends_paid: Some(usd("-60").into()),
        common_stock_dividends_paid: Some(usd("-50").into()),
        end_cash_position: Some(usd("1000").into()),
        income_taxes_paid: Some(usd("-90").into()),
        diluted_adjusted_funds_from_operations: Some(usd("450").into()),
        diluted_adjusted_funds_from_operations_per_share: Some(usd_price("4.28").into()),
    }
}

fn balance_sheet_row() -> BalanceSheetRow {
    BalanceSheetRow {
        period: ReportingPeriod::annual(2024).unwrap(),
        total_assets: Some(usd("5000").into()),
        total_liabilities: Some(usd("2000").into()),
        total_equity: Some(usd("3000").into()),
        common_stock_equity: Some(usd("2900").into()),
        cash: Some(usd("600").into()),
        long_term_debt: Some(usd("1200").into()),
        shares_outstanding: Some(1_000_000.into()),
        treasury_shares: Some(20_000.into()),
        current_assets: Some(usd("2000").into()),
        current_liabilities: Some(usd("600").into()),
        accounts_receivable: Some(usd("400").into()),
        inventory: Some(usd("300").into()),
        accounts_payable: Some(usd("250").into()),
        net_property_plant_equipment: Some(usd("1800").into()),
        goodwill: Some(usd("700").into()),
        intangible_assets: Some(usd("250").into()),
        total_debt: Some(usd("1500").into()),
        current_debt: Some(usd("300").into()),
        cash_and_short_term_investments: Some(usd("800").into()),
        other_current_assets: Some(usd("150").into()),
        other_current_liabilities: Some(usd("120").into()),
        retained_earnings: Some(usd("900").into()),
        common_stock: Some(usd("100").into()),
        treasury_stock: Some(usd("-50").into()),
        minority_interest: None,
        working_capital: Some(usd("1400").into()),
        tangible_book_value: Some(usd("2050").into()),
        invested_capital: Some(usd("4500").into()),
        debt_maturities: Some(
            MaturitySchedule {
                year_1: Some(usd("300")),
                year_2: None,
                year_3: Some(usd("200")),
                year_4: Some(usd("100")),
                year_5: Some(usd("400")),
                beyond: Some(usd("520")),
                total: Some(usd("1500")),
            }
            .into(),
        ),
        operating_lease_maturities: None,
    }
}

/// Asserts that `row` serializes to an object holding exactly `expected` keys.
/// JSON object key order is not significant, so the key sets are compared sorted.
fn assert_serialized_keys(row: &impl serde::Serialize, mut expected: Vec<&str>) {
    let value: Value = from_str(&to_string(row).unwrap()).unwrap();
    let mut actual: Vec<&str> = value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected);
}

#[test]
fn income_statement_row_serializes_every_field_under_its_declared_name() {
    assert_serialized_keys(
        &income_row(),
        vec![
            "period",
            "total_revenue",
            "cost_of_revenue",
            "gross_profit",
            "research_and_development",
            "selling_general_and_administrative",
            "operating_expenses",
            "operating_income",
            "interest_income",
            "net_interest_income",
            "interest_expense",
            "ebit",
            "ebitda",
            "pretax_income",
            "income_tax_expense",
            "depreciation_and_amortization",
            "net_income_from_continuing_operations",
            "net_income_including_noncontrolling_interests",
            "net_income",
            "net_income_common_stockholders",
            "diluted_net_income_common_stockholders",
            "normalized_net_income",
            "total_unusual_items",
            "tax_effect_of_unusual_items",
            "irregular_income_expenses",
            "net_investment_income",
            "dividend_and_investment_income",
            "income_from_associates_and_joint_ventures",
            "foreign_exchange_gain_loss",
            "stock_based_compensation",
            "tax_rate",
            "basic_eps",
            "diluted_eps",
            "basic_average_shares",
            "diluted_average_shares",
        ],
    );
}

#[test]
fn balance_sheet_row_serializes_every_field_under_its_declared_name() {
    assert_serialized_keys(
        &balance_sheet_row(),
        vec![
            "period",
            "total_assets",
            "total_liabilities",
            "total_equity",
            "common_stock_equity",
            "cash",
            "long_term_debt",
            "shares_outstanding",
            "treasury_shares",
            "current_assets",
            "current_liabilities",
            "accounts_receivable",
            "inventory",
            "accounts_payable",
            "net_property_plant_equipment",
            "goodwill",
            "intangible_assets",
            "total_debt",
            "current_debt",
            "cash_and_short_term_investments",
            "other_current_assets",
            "other_current_liabilities",
            "retained_earnings",
            "common_stock",
            "treasury_stock",
            "minority_interest",
            "working_capital",
            "tangible_book_value",
            "invested_capital",
            "debt_maturities",
            "operating_lease_maturities",
        ],
    );
}

#[test]
fn cashflow_row_serializes_every_field_under_its_declared_name() {
    assert_serialized_keys(
        &cashflow_row(),
        vec![
            "period",
            "operating_cashflow",
            "operating_cashflow_from_continuing_operations",
            "capital_expenditures",
            "purchase_of_business",
            "free_cash_flow",
            "net_income",
            "depreciation_and_amortization",
            "stock_based_compensation",
            "change_in_working_capital",
            "net_investment_income_adjustment",
            "dividend_and_interest_income_adjustment",
            "associates_and_joint_ventures_adjustment",
            "foreign_exchange_gain_loss_adjustment",
            "irregular_income_adjustment",
            "asset_retirement_obligation_accretion_adjustment",
            "investing_cashflow",
            "financing_cashflow",
            "issuance_of_debt",
            "repayment_of_debt",
            "repurchase_of_capital_stock",
            "cash_dividends_paid",
            "common_stock_dividends_paid",
            "end_cash_position",
            "income_taxes_paid",
            "diluted_adjusted_funds_from_operations",
            "diluted_adjusted_funds_from_operations_per_share",
        ],
    );
}

/// Each value type on a statement row has its own wire encoding: `Money` and
/// `Price` are an amount string with a currency, and `QuantityAmount` is a
/// transparent decimal string. Share counts stay JSON integers, and a
/// maturity schedule is an object of its years.
#[test]
fn statement_value_types_have_their_expected_wire_encodings() {
    let income: Value = from_str(&to_string(&income_row()).unwrap()).unwrap();

    assert_eq!(income["period"], json!("2024"));
    assert_eq!(
        income["total_revenue"],
        json!({"amount": "10000", "currency": "USD"})
    );
    assert_eq!(
        income["basic_eps"],
        json!({"amount": "2.72", "currency": "USD"})
    );
    // Weighted-average shares are fractional: a transparent decimal *string*,
    // not a JSON number.
    assert_eq!(income["basic_average_shares"], json!("1000000.25"));
    assert_eq!(income["diluted_average_shares"], json!("1010000.5"));
    // The tax rate is a plain ratio with no currency.
    assert_eq!(income["tax_rate"], json!("0.17"));

    // The point-in-time share count stays an integral JSON number.
    let balance: Value = from_str(&to_string(&balance_sheet_row()).unwrap()).unwrap();
    assert_eq!(balance["shares_outstanding"], json!(1_000_000));
    assert_eq!(balance["treasury_shares"], json!(20_000));
    assert!(balance["minority_interest"].is_null());
    assert_eq!(
        balance["debt_maturities"],
        json!({
            "year_1": {"amount": "300", "currency": "USD"},
            "year_2": null,
            "year_3": {"amount": "200", "currency": "USD"},
            "year_4": {"amount": "100", "currency": "USD"},
            "year_5": {"amount": "400", "currency": "USD"},
            "beyond": {"amount": "520", "currency": "USD"},
            "total": {"amount": "1500", "currency": "USD"},
        })
    );
}

#[test]
fn statement_rows_round_trip_through_json() {
    let income = income_row();
    assert_eq!(
        from_str::<IncomeStatementRow>(&to_string(&income).unwrap()).unwrap(),
        income
    );

    let balance = balance_sheet_row();
    assert_eq!(
        from_str::<BalanceSheetRow>(&to_string(&balance).unwrap()).unwrap(),
        balance
    );

    let cashflow = cashflow_row();
    assert_eq!(
        from_str::<CashflowRow>(&to_string(&cashflow).unwrap()).unwrap(),
        cashflow
    );
}

/// Asserts that the period is 2024 and every other field serializes to null.
fn assert_only_period_is_set(row: &impl serde::Serialize) {
    let value: Value = from_str(&to_string(row).unwrap()).unwrap();
    assert_eq!(value["period"], "2024");
    for (field, value) in value.as_object().unwrap() {
        if field != "period" {
            assert!(value.is_null(), "{field} should be None");
        }
    }
}

/// Statement rows are forward-compatible payloads: omitting any optional field
/// deserializes to `None` rather than failing, so payloads written before these
/// fields existed still load.
#[test]
fn omitted_optional_fields_deserialize_to_none() {
    let only_period = r#"{"period":"2024"}"#;
    assert_only_period_is_set(&from_str::<IncomeStatementRow>(only_period).unwrap());
    assert_only_period_is_set(&from_str::<BalanceSheetRow>(only_period).unwrap());
    assert_only_period_is_set(&from_str::<CashflowRow>(only_period).unwrap());
}

/// Weighted-average share counts are non-negative by construction: a negative
/// value is rejected at deserialization rather than silently accepted.
#[test]
fn negative_weighted_average_shares_are_rejected() {
    let json = r#"{"period":"2024","basic_average_shares":"-1000"}"#;
    assert!(from_str::<IncomeStatementRow>(json).is_err());
}
