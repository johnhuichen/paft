//! Locale definitions recorded in currency metadata.

/// Supported locales recorded as a currency's default locale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Locale {
    /// English (United States): grouping 3-3-3, `,` thousands, `.` decimal.
    EnUs,
    /// English (India): grouping 3-2-2, `,` thousands, `.` decimal.
    EnIn,
    /// English (Europe): grouping 3-3-3, `.` thousands, `,` decimal.
    EnEu,
    /// English (Belarus): grouping 3-3-3, space thousands, `,` decimal.
    EnBy,
}
