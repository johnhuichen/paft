#[cfg(feature = "bigdecimal")]
use paft_money::Money;
use paft_money::{Currency, MoneyError};
use std::str::FromStr;

#[test]
fn test_currency_parsing_accepts_aliases_and_unknown() {
    let bitcoin = Currency::from_str("BITCOIN").unwrap();
    assert!(matches!(bitcoin, Currency::Other(_)));
    assert_eq!(bitcoin.to_string(), "BITCOIN");
    let u = Currency::from_str("UNKNOWN").unwrap();
    assert_eq!(u.to_string(), "UNKNOWN");
}

#[test]
fn test_currency_normalization_trims_whitespace() {
    assert_eq!(Currency::from_str(" usd \t").unwrap().to_string(), "USD");
    assert_eq!(
        Currency::from_str("  custom ").unwrap().to_string(),
        "CUSTOM"
    );

    assert!(Currency::from_str("   ").is_err());
}

#[test]
fn test_non_iso_decimal_places_come_from_the_builtin_table() {
    assert_eq!(Currency::BTC.decimal_places().unwrap(), 8);
    assert_eq!(Currency::ETH.decimal_places().unwrap(), 18);
    assert_eq!(Currency::XMR.decimal_places().unwrap(), 12);
    assert_eq!(Currency::USDC.decimal_places().unwrap(), 6);
    assert_eq!(Currency::USDT.decimal_places().unwrap(), 6);

    let xrp = Currency::from_str("xrp").unwrap();
    assert_eq!(xrp.decimal_places().unwrap(), 6);
}

#[test]
fn test_unknown_currency_has_no_decimal_places() {
    let unknown = Currency::from_str("custom_token").unwrap();
    assert!(matches!(
        unknown.decimal_places().unwrap_err(),
        MoneyError::MetadataNotFound { ref currency } if currency == &unknown
    ));
}

#[test]
fn test_iso_currencies_without_exponent_have_no_decimal_places() {
    use iso_currency::Currency as IsoCurrency;

    for currency in [
        Currency::Iso(IsoCurrency::XAU),
        Currency::Iso(IsoCurrency::XDR),
    ] {
        assert!(matches!(
            currency.decimal_places().unwrap_err(),
            MoneyError::MetadataNotFound { currency: ref missing } if missing == &currency
        ));
    }
}

#[cfg(feature = "bigdecimal")]
#[test]
fn test_bigdecimal_accepts_large_magnitudes() {
    let amount = "123456789012345678901234567890.123456789012345678";
    let money = Money::new(paft_decimal::parse_decimal(amount).unwrap(), Currency::ETH).unwrap();
    assert_eq!(money.amount().to_string(), amount);
}
