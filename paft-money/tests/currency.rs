//! Tests covering canonical/alias behavior for currencies.

use iso_currency::Currency as IsoCurrency;
use paft_money::{Currency, OtherCurrency};
use paft_utils::{MAX_CANONICAL_TOKEN_LEN, StringCode};
use std::str::FromStr;

struct Case {
    variant: Currency,
    canonical: &'static str,
    aliases: &'static [&'static str],
}

#[test]
fn currency_round_trips_display_fromstr_and_serde() {
    for case in cases() {
        assert_round_trip(&case);
    }
}

#[test]
fn currency_other_values_uppercase_and_round_trip() {
    let parsed = Currency::from_str("usd-lite").unwrap();
    assert_eq!(parsed.to_string(), "USD_LITE");

    let json = serde_json::to_string(&parsed).unwrap();
    assert_eq!(json, "\"USD_LITE\"");
    let back: Currency = serde_json::from_str(&json).unwrap();
    assert_eq!(back, parsed);
}

#[test]
fn other_currency_serde_uses_checked_constructor() {
    let other = OtherCurrency::from_str("my token").unwrap();
    assert_eq!(serde_json::to_string(&other).unwrap(), "\"MY_TOKEN\"");

    let back: OtherCurrency = serde_json::from_str("\"my token\"").unwrap();
    assert_eq!(back, other);

    assert!(serde_json::from_str::<OtherCurrency>("\"USD\"").is_err());
    assert!(serde_json::from_str::<OtherCurrency>("\"BTC\"").is_err());
}

#[test]
fn currency_other_rejects_overlong_tokens() {
    let input = "x".repeat(MAX_CANONICAL_TOKEN_LEN + 1);
    assert!(OtherCurrency::from_str(&input).is_err());
    assert!(Currency::from_str(&input).is_err());

    let json = serde_json::to_string(&input).unwrap();
    assert!(serde_json::from_str::<OtherCurrency>(&json).is_err());
    assert!(serde_json::from_str::<Currency>(&json).is_err());
}

#[test]
fn currency_string_code_reports_other_as_non_canonical() {
    let other = Currency::from_str("usd-lite").unwrap();

    assert!(!StringCode::is_canonical(&other));
    assert!(StringCode::is_canonical(&Currency::BTC));
    assert!(StringCode::is_canonical(&Currency::Iso(IsoCurrency::USD)));
}

#[test]
fn currency_from_str_and_serde_reject_empty() {
    let err = Currency::from_str("").unwrap_err();
    assert!(matches!(
        err,
        paft_money::MoneyParseError::InvalidEnumValue { enum_name, value }
            if enum_name == "Currency" && value.is_empty()
    ));

    let result: Result<Currency, _> = serde_json::from_str("\"\"");
    assert!(result.is_err());
}

#[test]
fn currency_rejects_malformed_modeled_codes() {
    for input in ["$USD", "BTC!", "---USDC"] {
        let err = Currency::from_str(input).unwrap_err();
        assert!(matches!(
            err,
            paft_money::MoneyParseError::InvalidEnumValue { enum_name, value }
                if enum_name == "Currency" && value == input
        ));
    }

    let result: Result<Currency, _> = serde_json::from_str("\"USD!\"");
    assert!(result.is_err());
}

#[test]
fn currency_rejects_malformed_metadata_known_other_codes() {
    for input in ["$DOGE", "SOL!", "---BNB"] {
        let err = Currency::from_str(input).unwrap_err();
        assert!(matches!(
            err,
            paft_money::MoneyParseError::InvalidEnumValue { enum_name, value }
                if enum_name == "Currency" && value == input
        ));
    }

    let result: Result<Currency, _> = serde_json::from_str("\"$DOGE\"");
    assert!(result.is_err());
}

#[test]
fn currency_decimal_place_expectations() {
    assert_eq!(Currency::Iso(IsoCurrency::JPY).decimal_places().unwrap(), 0);
    assert_eq!(Currency::Iso(IsoCurrency::KRW).decimal_places().unwrap(), 0);
    assert_eq!(Currency::BTC.decimal_places().unwrap(), 8);
    assert_eq!(Currency::ETH.decimal_places().unwrap(), 18);
    assert_eq!(Currency::XMR.decimal_places().unwrap(), 12);
}

fn iso_case(iso: IsoCurrency) -> Case {
    Case {
        variant: Currency::Iso(iso),
        canonical: iso.code(),
        aliases: &[],
    }
}

fn cases() -> Vec<Case> {
    let mut cases: Vec<Case> = [
        IsoCurrency::USD,
        IsoCurrency::EUR,
        IsoCurrency::GBP,
        IsoCurrency::JPY,
        IsoCurrency::CAD,
        IsoCurrency::AUD,
        IsoCurrency::CHF,
        IsoCurrency::CNY,
        IsoCurrency::HKD,
        IsoCurrency::SGD,
        IsoCurrency::INR,
        IsoCurrency::BRL,
        IsoCurrency::MXN,
        IsoCurrency::KRW,
        IsoCurrency::NZD,
        IsoCurrency::NOK,
        IsoCurrency::SEK,
        IsoCurrency::DKK,
        IsoCurrency::PLN,
        IsoCurrency::CZK,
        IsoCurrency::HUF,
        IsoCurrency::RUB,
        IsoCurrency::TRY,
        IsoCurrency::ZAR,
        IsoCurrency::ILS,
        IsoCurrency::THB,
        IsoCurrency::MYR,
        IsoCurrency::PHP,
        IsoCurrency::IDR,
        IsoCurrency::VND,
    ]
    .into_iter()
    .map(iso_case)
    .collect();
    cases.extend([
        Case {
            variant: Currency::BTC,
            canonical: "BTC",
            aliases: &[],
        },
        Case {
            variant: Currency::ETH,
            canonical: "ETH",
            aliases: &[],
        },
        Case {
            variant: Currency::XMR,
            canonical: "XMR",
            aliases: &[],
        },
    ]);
    cases
}

fn assert_round_trip(case: &Case) {
    let display = case.variant.to_string();
    assert_eq!(display, case.canonical);
    assert_eq!(case.variant.code(), case.canonical);

    let parsed = Currency::from_str(case.canonical).unwrap();
    assert_eq!(parsed, case.variant);

    let json = serde_json::to_string(&case.variant).unwrap();
    assert_eq!(json, format!("\"{}\"", case.canonical));
    let back: Currency = serde_json::from_str(&json).unwrap();
    assert_eq!(back, case.variant);

    for alias in case.aliases {
        let parsed_alias = Currency::from_str(alias).unwrap();
        assert_eq!(parsed_alias, case.variant);

        let redisplay = parsed_alias.to_string();
        assert_eq!(redisplay, case.canonical);

        let reparsed = Currency::from_str(parsed_alias.code()).unwrap();
        assert_eq!(reparsed, case.variant);

        let alias_json = format!("\"{alias}\"");
        let alias_back: Currency = serde_json::from_str(&alias_json).unwrap();
        assert_eq!(alias_back, case.variant);
    }
}
