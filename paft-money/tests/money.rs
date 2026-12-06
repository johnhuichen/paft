use iso_currency::Currency as IsoCurrency;
use paft_decimal::Decimal;
use paft_money::{
    Currency, Locale, Money, MoneyError, clear_currency_metadata, override_currency_metadata,
    set_currency_metadata,
};
use std::str::FromStr;

#[cfg(feature = "dataframe")]
use paft_decimal as decimal;
#[cfg(all(feature = "dataframe", feature = "bigdecimal"))]
use paft_decimal::RoundingStrategy;
#[cfg(feature = "dataframe")]
use paft_utils::dataframe::ToDataFrame;
#[cfg(feature = "dataframe")]
use std::convert::TryFrom;

fn usd_str(amount: &str) -> Money {
    Money::new(
        Decimal::from_str(amount).unwrap(),
        Currency::Iso(IsoCurrency::USD),
    )
    .unwrap()
}

mod operator_tests {
    use super::*;

    fn usd(amount: i64) -> Money {
        Money::new(Decimal::from(amount), Currency::Iso(IsoCurrency::USD)).unwrap()
    }

    fn eur(amount: i64) -> Money {
        Money::new(Decimal::from(amount), Currency::Iso(IsoCurrency::EUR)).unwrap()
    }

    #[test]
    fn add_and_sub_same_currency() {
        let sum = (&usd(125) + &usd(75)).unwrap();
        assert_eq!(sum, usd(200));

        let diff = (&usd(125) - &usd(75)).unwrap();
        assert_eq!(diff, usd(50));
    }

    #[test]
    fn add_and_sub_reject_currency_mismatch() {
        assert!(matches!(
            &usd(100) + &eur(100),
            Err(MoneyError::CurrencyMismatch { .. })
        ));
        assert!(matches!(
            &usd(100) - &eur(100),
            Err(MoneyError::CurrencyMismatch { .. })
        ));
    }

    #[test]
    fn mul_and_div_by_scalar_keep_currency() {
        assert_eq!((&usd(100) * Decimal::from(2)).unwrap(), usd(200));
        assert_eq!((&usd(100) / Decimal::from(2)).unwrap(), usd(50));
    }

    #[test]
    fn results_are_not_rounded_to_minor_units() {
        assert_eq!(
            (&usd_str("0.01") / Decimal::from(4)).unwrap(),
            usd_str("0.0025")
        );
        assert_eq!(
            (&usd_str("1.005") + &usd_str("0.0001")).unwrap(),
            usd_str("1.0051")
        );
        assert_eq!(
            (&usd_str("1.25") * Decimal::from_str("0.333").unwrap()).unwrap(),
            usd_str("0.41625")
        );
    }

    #[test]
    fn div_by_zero_scalar_errors() {
        assert!(matches!(
            &usd(100) / Decimal::from(0),
            Err(MoneyError::DivisionByZero)
        ));
    }

    #[cfg(not(feature = "bigdecimal"))]
    #[test]
    fn mul_overflow_errors() {
        let max = Money::new(Decimal::MAX, Currency::Iso(IsoCurrency::JPY)).unwrap();
        assert!(matches!(
            &max * Decimal::from(2),
            Err(MoneyError::ConversionError)
        ));
    }

    #[cfg(not(feature = "bigdecimal"))]
    #[test]
    fn div_overflow_errors() {
        let max = Money::new(Decimal::MAX, Currency::Iso(IsoCurrency::USD)).unwrap();
        let tenth = Decimal::from_str("0.1").unwrap();
        assert!(matches!(&max / tenth, Err(MoneyError::ConversionError)));
        assert!(matches!(
            &max / &usd_str("0.1"),
            Err(MoneyError::ConversionError)
        ));
    }

    #[test]
    fn div_money_yields_decimal_ratio() {
        assert_eq!((&usd(1000) / &usd(40)).unwrap(), Decimal::from(25));
    }

    #[test]
    fn div_money_rejects_currency_mismatch() {
        assert!(matches!(
            &usd(100) / &eur(50),
            Err(MoneyError::CurrencyMismatch { .. })
        ));
    }

    #[test]
    fn div_money_rejects_zero_divisor() {
        assert!(matches!(
            &usd(100) / &usd(0),
            Err(MoneyError::DivisionByZero)
        ));
    }
}

#[test]
fn money_to_f64_returns_the_amount_as_a_float() {
    assert_eq!(usd_str("123.25").to_f64(), Some(123.25));
    assert_eq!(usd_str("-0.5").to_f64(), Some(-0.5));
    assert_eq!(usd_str("0").to_f64(), Some(0.0));

    let approx = usd_str("123.45").to_f64().unwrap();
    assert!((approx - 123.45).abs() < 1e-9);
}

fn set_test_metadata(code: &str, minor_units: u8) {
    set_currency_metadata(code, code, minor_units, code, true, Locale::EnUs).unwrap();
}

#[test]
fn money_new_requires_currency_metadata() {
    let code = "money_no_metadata";
    clear_currency_metadata(code);
    let currency = Currency::other(code).unwrap();
    assert!(matches!(
        Money::new(Decimal::from(1), currency),
        Err(MoneyError::MetadataNotFound { .. })
    ));
}

#[test]
fn money_value_survives_metadata_override_and_clear() {
    let code = "money_scale_change";
    clear_currency_metadata(code);
    set_test_metadata(code, 3);

    let currency = Currency::other(code).unwrap();
    let amount = || Decimal::from_str("1.23456").unwrap();
    let money = Money::new(amount(), currency.clone()).unwrap();

    override_currency_metadata(code, code, 2, code, true, Locale::EnUs).unwrap();
    let other = Money::new(Decimal::from_str("1.2").unwrap(), currency).unwrap();
    assert_eq!(money.amount(), amount());
    assert!((&money + &other).is_ok());

    clear_currency_metadata(code);
    assert_eq!(money.amount(), amount());
}

#[test]
fn test_money_display() {
    let usd = Money::new(
        Decimal::from_str("123.45").unwrap(),
        Currency::Iso(IsoCurrency::USD),
    )
    .unwrap();
    assert_eq!(format!("{usd}"), "123.45 USD");

    let eur = Money::new(
        Decimal::from_str("99.99").unwrap(),
        Currency::Iso(IsoCurrency::EUR),
    )
    .unwrap();
    assert_eq!(format!("{eur}"), "99.99 EUR");

    // Test with trailing zeros removed
    let jpy = Money::new(
        Decimal::from_str("100.00").unwrap(),
        Currency::Iso(IsoCurrency::JPY),
    )
    .unwrap();
    assert_eq!(format!("{jpy}"), "100 JPY");
}

#[cfg(all(feature = "dataframe", not(feature = "bigdecimal")))]
#[test]
fn test_money_dataframe_rust_decimal_backend() {
    use polars::prelude::AnyValue;

    let usd = Money::new(
        Decimal::from_str("123.45").unwrap(),
        Currency::Iso(IsoCurrency::USD),
    )
    .unwrap();

    let df = usd.to_dataframe().unwrap();
    assert_eq!(df.height(), 1);

    let amount_value = df.column("amount").unwrap().get(0).unwrap();
    match amount_value {
        AnyValue::Decimal(value, _, scale) => {
            assert_eq!(scale, 10);
            let df_amount =
                decimal::from_minor_units(value, u32::try_from(scale).expect("scale fits in u32"));
            assert_eq!(df_amount, usd.amount());
        }
        other => panic!("expected decimal value, got {other:?}"),
    }

    let currency_value = df.column("currency").unwrap().get(0).unwrap();
    match currency_value {
        AnyValue::String(s) => assert_eq!(s, "USD"),
        AnyValue::StringOwned(s) => assert_eq!(s.as_str(), "USD"),
        other => panic!("expected string value, got {other:?}"),
    }
}

#[cfg(all(feature = "dataframe", feature = "bigdecimal"))]
#[test]
fn test_money_dataframe_bigdecimal_backend() {
    use polars::prelude::AnyValue;

    let eth_amount = Decimal::from_str("1.234567890123456789012345").unwrap();
    let eth = Money::new(eth_amount, Currency::ETH).unwrap();

    let df = eth.to_dataframe().unwrap();
    assert_eq!(df.height(), 1);

    let amount_value = df.column("amount").unwrap().get(0).unwrap();
    match amount_value {
        AnyValue::Decimal(value, _, scale) => {
            assert_eq!(scale, 10);
            let df_amount =
                decimal::from_minor_units(value, u32::try_from(scale).expect("scale fits in u32"));
            let expected = decimal::round_dp_with_strategy(
                &eth.amount(),
                u32::try_from(scale).expect("scale fits in u32"),
                RoundingStrategy::ToZero,
            );
            assert_eq!(df_amount, expected);
        }
        other => panic!("expected decimal value, got {other:?}"),
    }

    let currency_value = df.column("currency").unwrap().get(0).unwrap();
    match currency_value {
        AnyValue::String(s) => assert_eq!(s, "ETH"),
        AnyValue::StringOwned(s) => assert_eq!(s.as_str(), "ETH"),
        other => panic!("expected string value, got {other:?}"),
    }
}

#[test]
fn money_hash_eq_consistency_across_scales() {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let trailing = usd_str("1.230");
    let canonical = usd_str("1.23");

    assert_eq!(trailing, canonical);

    let mut hasher_a = DefaultHasher::new();
    trailing.hash(&mut hasher_a);
    let mut hasher_b = DefaultHasher::new();
    canonical.hash(&mut hasher_b);
    assert_eq!(hasher_a.finish(), hasher_b.finish());

    assert_ne!(
        usd_str("1.23"),
        Money::new(
            Decimal::from_str("1.23").unwrap(),
            Currency::Iso(IsoCurrency::EUR)
        )
        .unwrap()
    );
}

#[test]
fn money_serializes_amount_and_currency_only() {
    let json = serde_json::to_string(&usd_str("1.2345")).unwrap();
    assert_eq!(json, "{\"amount\":\"1.2345\",\"currency\":\"USD\"}");
}

#[test]
fn money_serde_accepts_any_precision() {
    let raw = "{\"amount\":\"1.23456789\",\"currency\":\"USD\"}";
    let money: Money = serde_json::from_str(raw).unwrap();
    assert_eq!(money, usd_str("1.23456789"));
}

#[test]
fn money_serde_accepts_and_ignores_minor_units() {
    let raw = "{\"amount\":\"1.234\",\"currency\":\"USD\",\"minor_units\":2}";
    let money: Money = serde_json::from_str(raw).unwrap();
    assert_eq!(money, usd_str("1.234"));

    let trailing = "{\"amount\":\"1.230\",\"currency\":\"USD\",\"minor_units\":2}";
    let money: Money = serde_json::from_str(trailing).unwrap();
    assert_eq!(money, usd_str("1.23"));
}

#[test]
fn money_serde_loads_without_current_metadata() {
    let code = "money_serde_no_metadata";
    clear_currency_metadata(code);

    let raw = "{\"amount\":\"1.234\",\"currency\":\"MONEY_SERDE_NO_METADATA\",\"minor_units\":3}";
    let money: Money = serde_json::from_str(raw).unwrap();
    assert_eq!(money.amount(), Decimal::from_str("1.234").unwrap());
    assert_eq!(money.currency(), &Currency::other(code).unwrap());
}
