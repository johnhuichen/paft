use paft::money::{
    Currency, ExchangeRate, IsoCurrency, Money, MoneyParseError, PriceAmount, QuantityAmount,
};
use paft::prelude::{
    IsoCurrency as PreludeIsoCurrency, PriceAmount as PreludePriceAmount,
    QuantityAmount as PreludeQuantityAmount,
};
use std::str::FromStr;

#[test]
fn facade_prelude_reexports_iso_currency() {
    let currency = Currency::Iso(PreludeIsoCurrency::USD);

    assert_eq!(currency, Currency::Iso(IsoCurrency::USD));
}

#[test]
fn facade_reexports_price_amount() {
    let amount: PriceAmount = PreludePriceAmount::new(paft::Decimal::from(123));
    assert_eq!(amount.as_decimal(), &paft::Decimal::from(123));
}

#[test]
fn facade_reexports_quantity_amount() {
    let amount: QuantityAmount =
        PreludeQuantityAmount::from_decimal(paft::Decimal::from(123)).unwrap();
    assert_eq!(amount.as_decimal(), &paft::Decimal::from(123));
}

#[test]
fn facade_reexports_exchange_rate() {
    let usd = Currency::Iso(IsoCurrency::USD);
    let dkk = Currency::Iso(IsoCurrency::DKK);
    let rate = ExchangeRate::new(usd.clone(), dkk.clone(), paft::Decimal::from(7)).unwrap();
    let converted = Money::new(paft::Decimal::from(2), usd)
        .unwrap()
        .convert(&rate);
    assert_eq!(converted, Money::new(paft::Decimal::from(14), dkk));
}

#[test]
fn facade_reexports_currency_parse_error() {
    let err: MoneyParseError =
        Currency::from_str("").expect_err("empty currency should fail to parse");

    assert!(matches!(
        err,
        MoneyParseError::InvalidEnumValue {
            enum_name: "Currency",
            ..
        }
    ));
}
