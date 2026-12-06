use crate::currency::Currency;
use crate::decimal::{self, Decimal};
use crate::error::MoneyError;

pub trait CurrencyAmount {
    fn raw_amount(&self) -> &Decimal;

    fn raw_currency(&self) -> &Currency;
}

#[inline]
pub fn copy_decimal(value: &Decimal) -> Decimal {
    decimal::clone_decimal(value)
}

fn checked_add_decimal_inner(lhs: &Decimal, rhs: &Decimal) -> Option<Decimal> {
    decimal::checked_add(lhs, rhs)
}

fn checked_sub_decimal_inner(lhs: &Decimal, rhs: &Decimal) -> Option<Decimal> {
    decimal::checked_sub(lhs, rhs)
}

fn checked_mul_decimal_inner(lhs: &Decimal, rhs: &Decimal) -> Option<Decimal> {
    decimal::checked_mul(lhs, rhs)
}

fn checked_div_decimal_inner(lhs: &Decimal, rhs: &Decimal) -> Option<Decimal> {
    decimal::checked_div(lhs, rhs)
}

pub fn checked_add_decimal(lhs: &Decimal, rhs: &Decimal) -> Result<Decimal, MoneyError> {
    checked_add_decimal_inner(lhs, rhs).ok_or(MoneyError::ConversionError)
}

pub fn checked_sub_decimal(lhs: &Decimal, rhs: &Decimal) -> Result<Decimal, MoneyError> {
    checked_sub_decimal_inner(lhs, rhs).ok_or(MoneyError::ConversionError)
}

pub fn checked_mul_decimal(lhs: &Decimal, rhs: &Decimal) -> Result<Decimal, MoneyError> {
    checked_mul_decimal_inner(lhs, rhs).ok_or(MoneyError::ConversionError)
}

pub fn checked_div_decimal(lhs: &Decimal, rhs: &Decimal) -> Result<Decimal, MoneyError> {
    if rhs == &decimal::zero() {
        return Err(MoneyError::DivisionByZero);
    }
    checked_div_decimal_inner(lhs, rhs).ok_or(MoneyError::ConversionError)
}

fn canonical_format(amount: &Decimal, currency: &Currency) -> String {
    format!(
        "{} {}",
        decimal::to_canonical_string(amount),
        currency.code()
    )
}

pub fn canonical_amount_format(amount: &impl CurrencyAmount) -> String {
    canonical_format(amount.raw_amount(), amount.raw_currency())
}

pub fn ensure_same_currency(expected: &Currency, found: &Currency) -> Result<(), MoneyError> {
    if expected != found {
        return Err(MoneyError::CurrencyMismatch {
            expected: expected.clone(),
            found: found.clone(),
        });
    }
    Ok(())
}
