//! Currency and money primitives for the paft ecosystem.
//!
//! Minor units: if ISO 4217 defines a minor-unit exponent for a currency, that
//! exponent is used. Otherwise (for example `XAU`, `XDR`, crypto codes and
//! provider-specific codes) the crate consults its built-in table of non-ISO
//! currencies. [`Money::new`] returns `MoneyError::MetadataNotFound` for a
//! currency neither lists. [`Money`] never rounds to those minor units.
//!
//! # Decimal backend
//!
//! Decimal helpers live in the lightweight [`paft_decimal`](https://docs.rs/paft-decimal)
//! crate, which provides the [`paft_decimal::Decimal`] type,
//! [`paft_decimal::RoundingStrategy`], and supporting
//! utilities used throughout `paft`. By default it uses
//! [`rust_decimal`](https://docs.rs/rust_decimal) providing 28 fractional
//! digits of precision with a fast fixed-size representation. Alternatively,
//! enabling the `bigdecimal` feature switches the backend to
//! [`bigdecimal`](https://docs.rs/bigdecimal) for effectively unbounded
//! precision backed by big integers.
//!
//! The public API, serde representation (amounts encoded as strings and
//! currencies as ISO codes), and `DataFrame` integration remain stable across
//! backends. The primary trade-offs are performance (the `bigdecimal` backend
//! may allocate more often) and precision.
//!
//! # Currency value types
//!
//! The ecosystem exposes complementary concrete types for different financial
//! meanings:
//! - [`paft_decimal`](https://docs.rs/paft-decimal): backend-agnostic helpers
//!   such as [`paft_decimal::parse_decimal`], [`paft_decimal::from_minor_units`],
//!   [`paft_decimal::zero`], and [`paft_decimal::one`].
//! - [`Money`]: full-precision currency amounts with checked arithmetic
//!   operators.
//! - [`Price`]: full-precision per-unit/per-share quoted values.
//! - [`PriceAmount`]: a full-precision price whose currency is supplied by
//!   surrounding context.
//! - [`QuantityAmount`]: full-precision non-negative market quantities whose
//!   unit is supplied by surrounding context.
//!
//! # Quickstart
//!
//! Create money in ISO currencies and add, subtract, scale and divide it with
//! operators that return a `Result` instead of panicking.
//!
//! ```rust
//! # use paft_money::IsoCurrency;
//! # use paft_decimal::parse_decimal;
//! # use paft_money::{Currency, Money};
//! # fn run() -> Result<(), paft_money::MoneyError> {
//! let usd = Currency::Iso(IsoCurrency::USD);
//! let price = Money::new(parse_decimal("12.34").unwrap(), usd.clone())?;
//! let tax   = Money::new(parse_decimal("1.23").unwrap(), usd)?;
//! let total = (&price + &tax)?;
//! assert_eq!(total.to_string(), "13.57 USD");
//!
//! // Nothing is rounded to cents.
//! let quarter = (&total / parse_decimal("4").unwrap())?;
//! assert_eq!(quarter.to_string(), "3.3925 USD");
//!
//! // Cross-currency arithmetic is rejected
//! let eur = Money::new(parse_decimal("5").unwrap(), Currency::Iso(IsoCurrency::EUR))?;
//! assert!((&price + &eur).is_err());
//! # Ok(()) } run().unwrap();
//! ```
//!
//! # Serde
//!
//! Amounts serialize as strings (to avoid exponent notation) and currencies
//! serialize as their codes. Example:
//!
//! ```rust
//! # use paft_money::IsoCurrency;
//! # use paft_decimal::parse_decimal;
//! # use paft_money::{Currency, Money};
//! let usd = Money::new(parse_decimal("12.34").unwrap(), Currency::Iso(IsoCurrency::USD)).unwrap();
//! let json = serde_json::to_string(&usd).unwrap();
//! assert_eq!(json, "{\"amount\":\"12.34\",\"currency\":\"USD\"}");
//! ```
//!
//! Deserialization accepts an amount of any precision, and accepts and ignores
//! the `minor_units` key that earlier versions wrote.
//!
//! # Feature flags
//!
//! - `bigdecimal`: switch to arbitrary precision decimals (slower, allocates for large values).
//! - `dataframe`: enables `serde`/`polars`/`df-derive-macros` integration for dataframes.
//!
//! Regardless of backend, serde and the high-level API remain stable.

#![cfg_attr(docsrs, feature(doc_cfg))]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub(crate) mod decimal;
mod exact;

pub mod currency;
mod currency_utils;
/// Error types shared across the money crate.
pub mod error;
pub mod money;
mod price;
mod quantity;

pub use currency::{Currency, OtherCurrency};
pub use error::{MoneyError, MoneyParseError};
pub use money::{ExchangeRate, Money};
pub use price::{Price, PriceAmount};
pub use quantity::QuantityAmount;

/// Re-export `iso_currency::Currency` for convenience.
pub use iso_currency::Currency as IsoCurrency;
