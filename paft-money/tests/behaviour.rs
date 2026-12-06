use iso_currency::Currency as IsoCurrency;
use paft_decimal::{self as decimal, Decimal};
use paft_money::{Currency, Money};
use serde_json::{from_value, json, to_value};

const fn usd() -> Currency {
    Currency::Iso(IsoCurrency::USD)
}

fn dec(lit: &str) -> Decimal {
    decimal::parse_decimal(lit).expect("valid decimal literal")
}

fn money(amount: &str, currency: Currency) -> Money {
    Money::new(dec(amount), currency).unwrap()
}

#[test]
fn money_new_keeps_full_precision() {
    assert_eq!(
        money("1.2345678912", Currency::BTC).amount(),
        dec("1.2345678912")
    );
    assert_eq!(money("0.004", usd()).amount(), dec("0.004"));
}

#[test]
fn money_display_is_stable() {
    assert_eq!(money("123456.789", usd()).to_string(), "123456.789 USD");
    assert_eq!(money("-0.50", usd()).to_string(), "-0.5 USD");
}

#[test]
fn money_arithmetic_same_currency_is_exact() {
    let a = money("10.00", usd());
    let b = money("2.555", usd());

    assert_eq!((&a + &b).unwrap().amount(), dec("12.555"));
    assert_eq!((&a - &b).unwrap().amount(), dec("7.445"));
    assert_eq!((&a * dec("1.001")).unwrap().amount(), dec("10.01"));
    assert_eq!((&a / dec("8")).unwrap().amount(), dec("1.25"));
    assert_eq!((&b / &a).unwrap(), dec("0.2555"));

    let third = (&a / dec("3")).unwrap();
    assert_ne!(third.amount(), dec("3.33"));
    assert_eq!(third.amount(), dec("10") / dec("3"));
}

#[test]
fn money_arithmetic_currency_mismatch_errors() {
    let usd = money("10.00", usd());
    let eur = money("10.00", Currency::Iso(IsoCurrency::EUR));

    assert!((&usd + &eur).is_err());
    assert!((&usd - &eur).is_err());
    assert!((&usd / &eur).is_err());
}

#[test]
fn serde_roundtrips_money() {
    let original = money("123.456", usd());
    let value = to_value(&original).unwrap();
    assert_eq!(value, json!({"amount": "123.456", "currency": "USD"}));
    let parsed: Money = from_value(value).unwrap();
    assert_eq!(parsed, original);
}

#[test]
fn serde_accepts_and_ignores_cached_minor_units() {
    let parsed: Money =
        from_value(json!({"amount": "1.234", "currency": "USD", "minor_units": 2})).unwrap();
    assert_eq!(parsed, money("1.234", usd()));
}

#[test]
fn currency_decimal_places_uses_iso_then_non_iso_table() {
    assert_eq!(usd().decimal_places().unwrap(), 2);
    assert_eq!(Currency::BTC.decimal_places().unwrap(), 8);
    assert_eq!(Currency::ETH.decimal_places().unwrap(), 18);
    assert_eq!(
        "SOL".parse::<Currency>().unwrap().decimal_places().unwrap(),
        9
    );
    assert!(Currency::Iso(IsoCurrency::XAU).decimal_places().is_err());
    assert!(
        "NO_METADATA"
            .parse::<Currency>()
            .unwrap()
            .decimal_places()
            .is_err()
    );
}

#[test]
fn money_equality_ignores_trailing_zeros() {
    assert_eq!(money("1.230", usd()), money("1.23", usd()));
}
