//! Minor-unit scales for currencies that ISO 4217 doesn't describe.
//!
//! If ISO defines a minor-unit exponent, that exponent is the source of truth
//! and this table isn't consulted. The table covers the built-in non-ISO
//! variants and common crypto codes; `Currency::decimal_places` returns
//! `MoneyError::MetadataNotFound` for any other currency.

use paft_utils::canonicalize;

/// Canonical code and minor units for currencies without an ISO exponent.
const NON_ISO_MINOR_UNITS: &[(&str, u8)] = &[
    ("BTC", 8),
    ("ETH", 18),
    ("XMR", 12),
    ("USDC", 6),
    ("USDT", 6),
    ("BNB", 8),
    ("ADA", 6),
    ("SOL", 9),
    ("XRP", 6),
    ("DOT", 10),
    ("DOGE", 8),
    ("AVAX", 8),
    ("LINK", 8),
    ("LTC", 8),
    ("MATIC", 8),
    ("UNI", 8),
];

/// Returns the minor units listed for `code`, if any.
pub fn non_iso_minor_units(code: &str) -> Option<u8> {
    let canonical = canonicalize(code);
    NON_ISO_MINOR_UNITS
        .iter()
        .find(|(listed, _)| *listed == canonical.as_ref())
        .map(|(_, minor_units)| *minor_units)
}
