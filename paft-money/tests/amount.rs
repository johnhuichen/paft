use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use iso_currency::Currency as IsoCurrency;
use serde_json::json;

use paft_decimal::{self as decimal, Decimal, NonNegativeDecimal};
use paft_money::{Currency, Price, PriceAmount, QuantityAmount};

const fn usd() -> Currency {
    Currency::Iso(IsoCurrency::USD)
}

fn parse_decimal(input: &str) -> Decimal {
    decimal::parse_decimal(input).expect("valid decimal")
}

fn usd_price(amount: &str) -> Price {
    Price::new(parse_decimal(amount), usd())
}

#[test]
fn decimal_facade_behaviour() {
    let parsed = decimal::parse_decimal("  +123.450 ").unwrap();
    assert_eq!(parsed, parse_decimal("123.45"));

    assert_eq!(decimal::parse_decimal("1e2"), None);
    assert_eq!(decimal::parse_decimal("   "), None);

    let from_units = decimal::from_minor_units(12345, 3);
    assert_eq!(from_units, parse_decimal("12.345"));

    assert_eq!(decimal::zero(), parse_decimal("0"));
    assert_eq!(decimal::one(), parse_decimal("1"));
}

#[test]
fn price_preserves_market_precision() {
    let price = usd_price("1.3578");
    assert_eq!(price.amount(), parse_decimal("1.3578"));
    assert_eq!(price.to_string(), "1.3578 USD");
}

#[test]
fn price_to_money_keeps_the_exact_amount() {
    let money = usd_price("1.3578").to_money().unwrap();
    assert_eq!(money.amount(), parse_decimal("1.3578"));
    assert_eq!(money.currency(), &usd());

    let no_metadata = Price::new(
        parse_decimal("1"),
        "NO_METADATA".parse::<Currency>().unwrap(),
    );
    assert!(no_metadata.to_money().is_err());
}

#[test]
fn price_serde_accepts_over_minor_unit_precision() {
    let decoded: Price = serde_json::from_value(json!({
        "amount": "1.3578",
        "currency": "USD",
    }))
    .unwrap();

    assert_eq!(decoded.amount(), parse_decimal("1.3578"));
    assert_eq!(decoded.currency(), &usd());
}

#[test]
fn price_amount_is_contextual_decimal() {
    let amount = PriceAmount::new(parse_decimal("1.35780"));

    assert_eq!(amount.as_decimal(), &parse_decimal("1.35780"));
    assert_eq!(amount.to_string(), "1.3578");
}

#[test]
fn price_and_price_amount_to_f64_return_the_amount_as_a_float() {
    assert_eq!(usd_price("1.375").to_f64(), Some(1.375));
    assert_eq!(usd_price("-42").to_f64(), Some(-42.0));
    let approx = usd_price("1.3578").to_f64().unwrap();
    assert!((approx - 1.3578).abs() < 1e-12);

    assert_eq!(
        PriceAmount::new(parse_decimal("0.0625")).to_f64(),
        Some(0.0625)
    );
    assert_eq!(PriceAmount::new(parse_decimal("-7.5")).to_f64(), Some(-7.5));
    assert_eq!(PriceAmount::new(decimal::zero()).to_f64(), Some(0.0));
}

#[test]
fn price_amount_serde_is_transparent() {
    let amount = PriceAmount::new(parse_decimal("1.35780"));

    assert_eq!(serde_json::to_value(amount).unwrap(), json!("1.3578"));

    let decoded: PriceAmount = serde_json::from_value(json!("1.3578")).unwrap();
    assert_eq!(decoded.as_decimal(), &parse_decimal("1.3578"));
}

#[test]
fn price_amount_hash_uses_canonical_decimal() {
    let amount = PriceAmount::new(parse_decimal("10.0"));
    let amount_again = PriceAmount::new(parse_decimal("10.00"));

    let mut hasher_a = DefaultHasher::new();
    amount.hash(&mut hasher_a);

    let mut hasher_b = DefaultHasher::new();
    amount_again.hash(&mut hasher_b);

    assert_eq!(hasher_a.finish(), hasher_b.finish());
}

#[test]
fn quantity_amount_is_non_negative_contextual_decimal() {
    let quantity = QuantityAmount::from_decimal(parse_decimal("0.000001")).unwrap();

    assert_eq!(quantity.as_decimal(), &parse_decimal("0.000001"));
    assert_eq!(quantity.to_string(), "0.000001");
    assert_eq!(
        NonNegativeDecimal::from(quantity).as_decimal(),
        &parse_decimal("0.000001")
    );

    let err = QuantityAmount::from_decimal(parse_decimal("-0.1")).unwrap_err();
    assert_eq!(err.type_name(), "NonNegativeDecimal");
}

#[test]
fn quantity_amount_serde_is_transparent() {
    let quantity = QuantityAmount::from_decimal(parse_decimal("123.4560")).unwrap();

    assert_eq!(quantity.to_string(), "123.456");
    assert_eq!(serde_json::to_value(quantity).unwrap(), json!("123.456"));

    let decoded: QuantityAmount = serde_json::from_value(json!("123.456")).unwrap();
    assert_eq!(decoded.as_decimal(), &parse_decimal("123.456"));
    assert!(serde_json::from_value::<QuantityAmount>(json!("-1")).is_err());
}

#[test]
fn quantity_amount_hash_uses_canonical_decimal() {
    let quantity = QuantityAmount::from_decimal(parse_decimal("10.0")).unwrap();
    let quantity_again = QuantityAmount::from_decimal(parse_decimal("10.00")).unwrap();

    let mut hasher_a = DefaultHasher::new();
    quantity.hash(&mut hasher_a);

    let mut hasher_b = DefaultHasher::new();
    quantity_again.hash(&mut hasher_b);

    assert_eq!(hasher_a.finish(), hasher_b.finish());
}
