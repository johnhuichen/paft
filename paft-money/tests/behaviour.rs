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

fn set_metadata(code: &str, name: &str, units: u8) {
    use paft_money::Locale;
    paft_money::set_currency_metadata(
        code,
        name.to_string(),
        units,
        code.to_string(),
        true,
        Locale::EnUs,
    )
    .unwrap();
}

#[test]
fn money_new_keeps_full_precision() {
    set_metadata("TOK", "Token", 4);
    let currency = Currency::try_from_str("TOK").unwrap();

    assert_eq!(money("1.23456", currency).amount(), dec("1.23456"));
    assert_eq!(money("0.004", usd()).amount(), dec("0.004"));

    paft_money::clear_currency_metadata("TOK");
}

#[test]
fn money_format_is_stable() {
    assert_eq!(money("123456.789", usd()).format(), "123456.789 USD");
    assert_eq!(money("-0.50", usd()).format(), "-0.5 USD");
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
fn currency_decimal_places_fallback_and_metadata() {
    let xau = Currency::Iso(IsoCurrency::XAU);
    assert!(xau.decimal_places().is_err());
    set_metadata("XAU", "Gold", 3);
    assert_eq!(xau.decimal_places().unwrap(), 3);
    paft_money::clear_currency_metadata("XAU");
}

#[test]
fn currency_minor_unit_scale_limits() {
    let usd = usd();
    assert_eq!(usd.minor_unit_scale().unwrap(), 100);

    let eth_scale = Currency::ETH.minor_unit_scale().unwrap();
    assert_eq!(eth_scale, 1_000_000_000_000_000_000);

    assert!(
        Currency::try_from_str("OVER18")
            .map(|currency| currency.minor_unit_scale())
            .unwrap()
            .is_err()
    );
}

#[test]
fn money_equality_ignores_trailing_zeros() {
    assert_eq!(money("1.230", usd()), money("1.23", usd()));
}
