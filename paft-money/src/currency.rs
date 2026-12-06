//! Currency enumeration with ISO 4217 support and extensible fallback.

use std::str::FromStr;

use paft_utils::{Canonical, StringCode, has_canonical_token_boundaries};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::IsoCurrency;
use crate::currency_utils::non_iso_minor_units;
use crate::error::{MoneyError, MoneyParseError};

/// Provider-specific currency code that is not modeled by [`Currency`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct OtherCurrency(Canonical);

impl OtherCurrency {
    #[doc(hidden)]
    pub(crate) const fn from_canonical_unchecked(code: Canonical) -> Self {
        Self(code)
    }
}

impl AsRef<str> for OtherCurrency {
    fn as_ref(&self) -> &str {
        self.0.as_ref()
    }
}

impl FromStr for OtherCurrency {
    type Err = MoneyParseError;

    /// Builds an unknown currency code, rejecting tokens modeled by [`Currency`].
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match Currency::from_str(input)? {
            Currency::Other(code) => Ok(code),
            _ => Err(MoneyParseError::InvalidEnumValue {
                enum_name: "Currency",
                value: input.to_string(),
            }),
        }
    }
}

impl std::fmt::Display for OtherCurrency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_ref())
    }
}

impl Serialize for OtherCurrency {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_ref())
    }
}

impl<'de> Deserialize<'de> for OtherCurrency {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Self::from_str(&raw).map_err(serde::de::Error::custom)
    }
}

/// Currency enumeration with major currencies and extensible fallback.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Currency {
    /// ISO 4217 currency code (backed by `iso_currency` crate)
    Iso(IsoCurrency),
    /// Bitcoin (non-ISO)
    BTC,
    /// Ethereum (non-ISO)
    ETH,
    /// Monero (non-ISO)
    XMR,
    /// USDC
    USDC,
    /// USDT
    USDT,
    /// Unknown or provider-specific currency
    Other(OtherCurrency),
}

impl Currency {
    /// Returns the number of decimal places (minor units) for this currency.
    ///
    /// If ISO 4217 defines a minor-unit exponent, that exponent is used.
    /// Otherwise (ISO currencies without one such as `XAU`/`XDR`, the built-in
    /// non-ISO variants, and `Other` codes), the crate's table of non-ISO
    /// currencies is consulted.
    ///
    /// # Errors
    /// Returns `MoneyError::MetadataNotFound` when neither ISO 4217 nor the
    /// non-ISO table lists the currency.
    pub fn decimal_places(&self) -> Result<u8, MoneyError> {
        if let Self::Iso(iso) = self
            && let Some(exp) = iso.exponent().and_then(|e| u8::try_from(e).ok())
        {
            return Ok(exp);
        }

        non_iso_minor_units(self.code()).ok_or_else(|| MoneyError::MetadataNotFound {
            currency: self.clone(),
        })
    }

    /// Returns the canonical string code for this value.
    #[must_use]
    pub fn code(&self) -> &str {
        match self {
            Self::Iso(iso) => iso.code(),
            Self::BTC => "BTC",
            Self::ETH => "ETH",
            Self::XMR => "XMR",
            Self::USDC => "USDC",
            Self::USDT => "USDT",
            Self::Other(c) => c.as_ref(),
        }
    }
}

impl std::fmt::Display for Currency {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}

impl AsRef<str> for Currency {
    fn as_ref(&self) -> &str {
        self.code()
    }
}

impl Serialize for Currency {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.code())
    }
}

impl<'de> Deserialize<'de> for Currency {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Self::from_str(&raw).map_err(serde::de::Error::custom)
    }
}

impl FromStr for Currency {
    type Err = MoneyParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Err(MoneyParseError::InvalidEnumValue {
                enum_name: "Currency",
                value: input.to_string(),
            });
        }
        if !has_canonical_token_boundaries(trimmed) {
            return Err(MoneyParseError::InvalidEnumValue {
                enum_name: "Currency",
                value: input.to_string(),
            });
        }
        let canonical =
            Canonical::try_new(trimmed).map_err(|_| MoneyParseError::InvalidEnumValue {
                enum_name: "Currency",
                value: input.to_string(),
            })?;
        let canon = canonical.as_ref();

        let known = if canon == "BTC" {
            Some(Self::BTC)
        } else if canon == "ETH" {
            Some(Self::ETH)
        } else if canon == "XMR" {
            Some(Self::XMR)
        } else if canon == "USDC" {
            Some(Self::USDC)
        } else if canon == "USDT" {
            Some(Self::USDT)
        } else {
            IsoCurrency::from_code(canon).map(Self::Iso)
        };

        if let Some(currency) = known {
            return Ok(currency);
        }

        Ok(Self::Other(OtherCurrency::from_canonical_unchecked(
            canonical,
        )))
    }
}

impl StringCode for Currency {
    fn code(&self) -> &str {
        Self::code(self)
    }

    fn is_canonical(&self) -> bool {
        !matches!(self, Self::Other(_))
    }
}
