paft-money
==========

Currency and money primitives for the paft ecosystem.

[![Crates.io](https://img.shields.io/crates/v/paft-money)](https://crates.io/crates/paft-money)
[![Docs.rs](https://docs.rs/paft-money/badge.svg)](https://docs.rs/paft-money)
[![Downloads](https://img.shields.io/crates/d/paft-money)](https://crates.io/crates/paft-money)

- `Currency` with ISO 4217 integration, built-in non-ISO codes, and typed fallback codes
- `Money` for full-precision currency amounts with checked arithmetic operators
- `Price` for full-precision quoted values
- `PriceAmount` and `QuantityAmount` for contextual market payload amounts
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
- `tracing`: enable lightweight instrumentation on `Money` construction

Quickstart
----------

Choose the level of structure you need:

- `Money` carries a currency, keeps full precision, and has checked arithmetic operators
- `Price` carries a currency and preserves provider quote precision; `to_money` converts it without rounding
- `PriceAmount` carries only the decimal amount; the surrounding record supplies the currency
- `QuantityAmount` carries a non-negative decimal quantity whose unit comes from the surrounding market record

```rust
use paft_decimal as decimal;
use paft_money::{Currency, IsoCurrency, Money, MoneyError, Price, PriceAmount, QuantityAmount};

fn run() -> Result<(), MoneyError> {
    let usd = Currency::Iso(IsoCurrency::USD);
    let quote = Price::new(decimal::parse_decimal("1.3578").unwrap(), usd.clone());
    let contextual_quote = PriceAmount::new(decimal::from_minor_units(13578, 4));
    assert_eq!(contextual_quote.as_decimal(), &quote.amount());

    let quantity = QuantityAmount::from_decimal(decimal::from_minor_units(250, 2)).unwrap();
    assert_eq!(quantity.to_string(), "2.5");

    let money = quote.to_money()?;
    let total = (&money * quantity.as_decimal().clone())?;
    assert_eq!(total.to_string(), "3.3945 USD");

    let tax = Money::new(decimal::parse_decimal("0.10").unwrap(), usd)?;
    let total = (&total + &tax)?;
    assert_eq!(total.to_string(), "3.4945 USD");

    // Money arithmetic keeps the exact result; round only when formatting output.
    let per_unit = (&total / decimal::parse_decimal("8").unwrap())?;
    assert_eq!(per_unit.to_string(), "0.4368125 USD");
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

Minor Units
-----------

`Money::new` requires a currency whose minor units are known: from ISO 4217,
or, for codes ISO doesn't describe, from the crate's built-in table of
non-ISO currencies (`BTC`, `ETH`, `USDC`, and other common crypto codes). It
returns `MoneyError::MetadataNotFound` for any other currency, such as `XAU`
or a provider-specific code. Deserialization doesn't check this, so stored
values in any currency keep loading.

Links
-----

- API docs: https://docs.rs/paft-money
- Workspace overview: https://github.com/paft-rs/paft/blob/main/README.md
- License: [LICENSE](../LICENSE)
