//! Full-precision price type for quoted per-unit values.

use crate::currency::Currency;
use crate::decimal::{self, Decimal, ToPrimitive};
use crate::error::MoneyError;
use crate::exact::{CurrencyAmount, canonical_amount_format, copy_decimal};
use crate::money::Money;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::hash::{Hash, Hasher};

#[cfg(feature = "dataframe")]
use df_derive_macros::ToDataFrame;

/// Full-precision currency price for per-unit quoted values.
///
/// `Price` always carries a [`Currency`] but does not enforce the currency's
/// settlement exponent. Use it for quotes, OHLC values, option strikes, EPS,
/// dividend-per-share values, and other provider-quoted per-unit data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "dataframe", derive(ToDataFrame))]
pub struct Price {
    #[serde(with = "paft_decimal::serde::canonical_str")]
    amount: Decimal,
    #[cfg_attr(feature = "dataframe", df_derive(as_str))]
    currency: Currency,
}

/// Full-precision price amount whose currency is supplied by surrounding context.
///
/// Use `PriceAmount` for fields that are price-domain values but are already
/// denominated by an enclosing record, such as OHLC values in a candle or
/// levels in an order book. Use [`Price`] when the value must stand alone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
#[cfg_attr(feature = "dataframe", derive(ToDataFrame))]
pub struct PriceAmount {
    #[serde(with = "paft_decimal::serde::canonical_str")]
    amount: Decimal,
}

impl PriceAmount {
    /// Creates a contextual price amount.
    #[must_use]
    pub const fn new(amount: Decimal) -> Self {
        Self { amount }
    }

    /// Returns the wrapped decimal by reference.
    #[must_use]
    pub const fn as_decimal(&self) -> &Decimal {
        &self.amount
    }

    /// Returns the amount as a lossy `f64`, or `None` if the decimal backend cannot convert it.
    #[must_use]
    pub fn to_f64(&self) -> Option<f64> {
        self.amount.to_f64()
    }
}

impl Hash for PriceAmount {
    fn hash<H: Hasher>(&self, state: &mut H) {
        decimal::to_canonical_string(&self.amount).hash(state);
    }
}

impl fmt::Display for PriceAmount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&decimal::to_canonical_string(&self.amount))
    }
}

impl Price {
    /// Creates a full-precision price.
    #[must_use]
    pub const fn new(amount: Decimal, currency: Currency) -> Self {
        Self { amount, currency }
    }

    /// Returns the underlying decimal amount.
    #[must_use]
    pub fn amount(&self) -> Decimal {
        copy_decimal(&self.amount)
    }

    /// Returns the amount as a lossy `f64`, or `None` if the decimal backend cannot convert it.
    #[must_use]
    pub fn to_f64(&self) -> Option<f64> {
        self.amount.to_f64()
    }

    /// Returns the price currency.
    #[must_use]
    pub const fn currency(&self) -> &Currency {
        &self.currency
    }

    /// Converts the price into [`Money`] holding the same amount, without rounding.
    ///
    /// # Errors
    ///
    /// Propagates the errors returned by [`Money::new`].
    pub fn to_money(&self) -> Result<Money, MoneyError> {
        Money::new(self.amount(), self.currency.clone())
    }
}

impl CurrencyAmount for Price {
    fn raw_amount(&self) -> &Decimal {
        &self.amount
    }

    fn raw_currency(&self) -> &Currency {
        &self.currency
    }
}

impl Hash for Price {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.currency.hash(state);
        decimal::to_canonical_string(&self.amount).hash(state);
    }
}

impl fmt::Display for Price {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&canonical_amount_format(self))
    }
}

impl From<Money> for Price {
    fn from(money: Money) -> Self {
        Self::new(money.amount(), money.currency().clone())
    }
}
