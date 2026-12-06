paft-money
==========

Currency and money primitives for the paft ecosystem.

[![Crates.io](https://img.shields.io/crates/v/paft-money)](https://crates.io/crates/paft-money)
[![Docs.rs](https://docs.rs/paft-money/badge.svg)](https://docs.rs/paft-money)
[![Downloads](https://img.shields.io/crates/d/paft-money)](https://crates.io/crates/paft-money)

- `Currency` with ISO 4217 integration, built-in non-ISO codes, and typed fallback codes
- `Money` for full-precision currency amounts with checked arithmetic operators
- `Price` and `MonetaryAmount` for full-precision quoted values and exact totals
- `PriceAmount` and `QuantityAmount` for contextual market payload amounts
- Runtime metadata overlays for ISO-None codes such as `XAU`/`XDR` and custom currencies
- Optional DataFrame export, tracing, and `bigdecimal` backend support

Install
-------

Prefer the facade crate for most applications:

```toml
[dependencies]
paft = "0.9.0"
```

Advanced (direct dependency, default backend):

```toml
[dependencies]
paft-money = "0.9.0"
paft-decimal = "0.9.0" # only needed when using decimal helpers directly
```

Alternate decimal backend:

```toml
[dependencies]
paft-money = { version = "0.9.0", features = ["bigdecimal"] }
```

With DataFrame integration:

```toml
[dependencies]
paft-money = { version = "0.9.0", features = ["dataframe"] }
paft-utils = { version = "0.9.0", default-features = false, features = ["dataframe"] } # trait imports for direct users
```

Features
--------

- `bigdecimal`: switch to arbitrary precision decimals
- `dataframe`: Polars integration for money types; direct users import `ToDataFrame`/`ToDataFrameVec` from `paft_utils::dataframe`
- `tracing`: enable lightweight instrumentation on constructors, parsers, currency metadata helpers, and money operations

Quickstart
----------

Choose the level of structure you need:

- `Money` carries a currency, keeps full precision, and has checked arithmetic operators
- `Price` carries a currency and preserves provider quote precision
- `MonetaryAmount` carries a currency and preserves exact totals/intermediates until final settlement rounding
- `PriceAmount` carries only the decimal amount; attach a currency with `with_currency` when it needs to stand alone
- `QuantityAmount` carries a non-negative decimal quantity whose unit comes from the surrounding market record

```rust
use paft_decimal::{self as decimal, RoundingStrategy};
use paft_money::{
    Currency, IsoCurrency, MonetaryAmount, Money, MoneyError, Price, PriceAmount, QuantityAmount,
};

fn run() -> Result<(), MoneyError> {
    let usd = Currency::Iso(IsoCurrency::USD);
    let quote = Price::from_canonical_str("1.3578", usd.clone())?;
    let contextual_quote = PriceAmount::new(decimal::from_minor_units(13578, 4));
    assert_eq!(contextual_quote.with_currency(usd.clone()), quote);

    let quantity = QuantityAmount::from_decimal(decimal::from_minor_units(250, 2)).unwrap();
    let exact_total = quote.try_total(&quantity)?;
    assert_eq!(quantity.to_string(), "2.5");
    let adjustment = MonetaryAmount::from_canonical_str("0.0049", usd)?;
    let subtotal = exact_total.try_add(&adjustment)?;
    let money = subtotal.to_money_with(
        RoundingStrategy::MidpointAwayFromZero,
        None,
    )?;
    assert_eq!(money.format(), "3.4 USD");

    let tax = Money::new(decimal::parse_decimal("0.10").unwrap(), Currency::Iso(IsoCurrency::USD))?;
    let total = (&money + &tax)?;
    assert_eq!(total.format(), "3.5 USD");

    // Money arithmetic keeps the exact result; round only when formatting output.
    let per_unit = (&total / decimal::parse_decimal("8").unwrap())?;
    assert_eq!(per_unit.format(), "0.4375 USD");
    Ok(())
}

run().unwrap();
```

Money Precision and Serde
-------------------------

`Money` stores an amount and a currency. Construction and every operation keep
the exact amount; nothing is rounded to the currency's minor units. The
operators `&a + &b`, `&a - &b`, `&a * d`, `&a / d` and `&a / &b` return a
`Result` instead of panicking: they fail on a currency mismatch, a zero
divisor, or overflow of the decimal backend.

`Money` serializes as:

```json
{"amount":"12.34","currency":"USD"}
```

Equality and hashing compare the numeric value, ignoring trailing zeros, and
the currency. Deserialization accepts an amount of any precision, and accepts
and ignores the `minor_units` key that earlier versions wrote.

Currency Metadata
-----------------

For ISO codes without a prescribed minor-unit exponent, or for custom
currencies, register metadata before constructing `Money`:

```rust
use paft_decimal::parse_decimal;
use paft_money::{Currency, Locale, Money, set_currency_metadata};

set_currency_metadata("XAU", "Gold", 3, "XAU", true, Locale::EnUs).unwrap();

let gold = Money::new(parse_decimal("1.2345").unwrap(), Currency::try_from_str("XAU").unwrap()).unwrap();
assert_eq!(gold.format(), "1.2345 XAU");
```

`set_currency_metadata` refuses to change an already-known scale. Use
`override_currency_metadata` only when a scale change is intentional.

Links
-----

- API docs: https://docs.rs/paft-money
- Workspace overview: https://github.com/paft-rs/paft/blob/main/README.md
- License: [LICENSE](../LICENSE)
