//! One type per line item of the statement rows.
//!
//! A field of [`IncomeStatementRow`](crate::IncomeStatementRow),
//! [`BalanceSheetRow`](crate::BalanceSheetRow) or
//! [`CashflowRow`](crate::CashflowRow) has the type of the line item it holds,
//! so it cannot hold another item's value. The types hold data only.
//!
//! A line item serializes as its value (`#[serde(transparent)]`), so a row's
//! JSON is the same as when its fields were bare values.
//!
//! The type of a line item is the `UpperCamelCase` form of its field name:
//! `long_term_debt` is [`LongTermDebt`]. A name that several rows share, such as
//! `net_income`, is one type; each row's field documents its own sign.

#[cfg(feature = "dataframe")]
use df_derive_macros::ToDataFrame;
use paft_decimal::Decimal;
use paft_money::{Money, Price, QuantityAmount};
use serde::{Deserialize, Serialize};

use crate::statements::MaturitySchedule;

/// A line item of a statement row: a named wrapper around the value it holds.
pub trait LineItem {
    /// What the line item holds: `Money`, `Decimal`, `u64`, `Price`,
    /// `QuantityAmount` or `MaturitySchedule`.
    type Value: Clone;

    /// The value the line item holds.
    fn value(&self) -> &Self::Value;
}

/// Reads the value of an optional line item, borrowing it.
///
/// `row.total_assets.value()` is an `Option<&Money>`. Use `.value().cloned()`
/// for an owned value.
pub trait OptionLineItemExt<T: LineItem> {
    /// The value of the line item, or `None` when the item is missing.
    fn value(&self) -> Option<&T::Value>;
}

impl<T: LineItem> OptionLineItemExt<T> for Option<T> {
    fn value(&self) -> Option<&T::Value> {
        self.as_ref().map(LineItem::value)
    }
}

/// Declares the line item types, each a tuple struct holding its value.
///
/// The value type is one identifier. Items whose value is a struct flatten it
/// for dataframe export, so its columns keep their names; items whose value is
/// a bare number export a `field_0` column. Only `u64` items are `Copy`: `Decimal`
/// is not `Copy` under the `bigdecimal` backend.
macro_rules! line_items {
    ($($name:ident($value:ident);)+) => {
        $(line_items!(@item $name $value);)+
    };
    (@item $name:ident Decimal) => {
        line_items!(@declare $name Decimal [] []);
    };
    (@item $name:ident u64) => {
        line_items!(@declare $name u64 [Copy] []);
    };
    (@item $name:ident $value:ident) => {
        line_items!(@declare $name $value [] [#[cfg_attr(feature = "dataframe", df_derive(flatten))]]);
    };
    (@declare $name:ident $value:ident [$($copy:ident)?] [$($flatten:tt)*]) => {
        #[doc = concat!("A statement line item holding a [`", stringify!($value), "`].")]
        #[derive(Debug, Clone, $($copy,)? PartialEq, Eq, Serialize, Deserialize)]
        #[cfg_attr(feature = "dataframe", derive(ToDataFrame))]
        #[serde(transparent)]
        pub struct $name(
            $($flatten)*
            #[doc = "The value."]
            pub $value,
        );

        impl LineItem for $name {
            type Value = $value;

            fn value(&self) -> &$value {
                &self.0
            }
        }

        impl From<$value> for $name {
            fn from(value: $value) -> Self {
                Self(value)
            }
        }
    };
}

line_items! {
    // Income statement
    TotalRevenue(Money);
    CostOfRevenue(Money);
    GrossProfit(Money);
    ResearchAndDevelopment(Money);
    SellingGeneralAndAdministrative(Money);
    OperatingExpenses(Money);
    OperatingIncome(Money);
    InterestIncome(Money);
    NetInterestIncome(Money);
    InterestExpense(Money);
    Ebit(Money);
    Ebitda(Money);
    PretaxIncome(Money);
    IncomeTaxExpense(Money);
    NetIncomeFromContinuingOperations(Money);
    NetIncomeIncludingNoncontrollingInterests(Money);
    NetIncomeCommonStockholders(Money);
    DilutedNetIncomeCommonStockholders(Money);
    NormalizedNetIncome(Money);
    TotalUnusualItems(Money);
    TaxEffectOfUnusualItems(Money);
    IrregularIncomeExpenses(Money);
    NetInvestmentIncome(Money);
    DividendAndInvestmentIncome(Money);
    IncomeFromAssociatesAndJointVentures(Money);
    ForeignExchangeGainLoss(Money);
    TaxRate(Decimal);
    BasicEps(Price);
    DilutedEps(Price);
    BasicAverageShares(QuantityAmount);
    DilutedAverageShares(QuantityAmount);

    // Balance sheet
    TotalAssets(Money);
    TotalLiabilities(Money);
    TotalEquity(Money);
    CommonStockEquity(Money);
    Cash(Money);
    LongTermDebt(Money);
    SharesOutstanding(u64);
    TreasuryShares(u64);
    CurrentAssets(Money);
    CurrentLiabilities(Money);
    AccountsReceivable(Money);
    Inventory(Money);
    AccountsPayable(Money);
    NetPropertyPlantEquipment(Money);
    Goodwill(Money);
    IntangibleAssets(Money);
    TotalDebt(Money);
    CurrentDebt(Money);
    CashAndShortTermInvestments(Money);
    OtherCurrentAssets(Money);
    OtherCurrentLiabilities(Money);
    RetainedEarnings(Money);
    CommonStock(Money);
    TreasuryStock(Money);
    MinorityInterest(Money);
    WorkingCapital(Money);
    TangibleBookValue(Money);
    InvestedCapital(Money);
    DebtMaturities(MaturitySchedule);
    OperatingLeaseMaturities(MaturitySchedule);

    // Cash flow statement
    OperatingCashflow(Money);
    OperatingCashflowFromContinuingOperations(Money);
    CapitalExpenditures(Money);
    PurchaseOfBusiness(Money);
    FreeCashFlow(Money);
    ChangeInWorkingCapital(Money);
    InvestingCashflow(Money);
    FinancingCashflow(Money);
    IssuanceOfDebt(Money);
    RepaymentOfDebt(Money);
    RepurchaseOfCapitalStock(Money);
    CashDividendsPaid(Money);
    CommonStockDividendsPaid(Money);
    EndCashPosition(Money);
    IncomeTaxesPaid(Money);
    DilutedAdjustedFundsFromOperations(Money);
    DilutedAdjustedFundsFromOperationsPerShare(Price);
    NetInvestmentIncomeAdjustment(Money);
    DividendAndInterestIncomeAdjustment(Money);
    AssociatesAndJointVenturesAdjustment(Money);
    ForeignExchangeGainLossAdjustment(Money);
    IrregularIncomeAdjustment(Money);
    AssetRetirementObligationAccretionAdjustment(Money);

    // Shared by more than one row
    DepreciationAndAmortization(Money);
    NetIncome(Money);
    StockBasedCompensation(Money);
}

#[cfg(test)]
mod tests {
    use paft_money::{Currency, IsoCurrency};

    use super::*;

    fn usd(amount: i64) -> Money {
        Money::new(Decimal::from(amount), Currency::Iso(IsoCurrency::USD)).unwrap()
    }

    #[test]
    fn value_borrows_a_present_item_and_is_none_for_a_missing_one() {
        let present: Option<TotalAssets> = Some(usd(5).into());
        let missing: Option<TotalAssets> = None;
        assert_eq!(present.value(), Some(&usd(5)));
        assert_eq!(missing.value(), None);
        assert_eq!(present.value().cloned(), Some(usd(5)));
    }

    #[test]
    fn value_reads_a_bare_item_and_every_value_type() {
        assert_eq!(LineItem::value(&TotalAssets(usd(5))), &usd(5));
        assert_eq!(Some(SharesOutstanding(7)).value(), Some(&7_u64));
        assert_eq!(
            Some(TaxRate::from(Decimal::from(1))).value(),
            Some(&Decimal::from(1))
        );
    }

    #[test]
    fn a_line_item_serializes_as_its_value() {
        let item = LongTermDebt(usd(5));
        assert_eq!(
            serde_json::to_string(&item).unwrap(),
            serde_json::to_string(&usd(5)).unwrap()
        );
        let back: LongTermDebt =
            serde_json::from_str(&serde_json::to_string(&item).unwrap()).unwrap();
        assert_eq!(back, item);
        assert_eq!(serde_json::to_string(&SharesOutstanding(7)).unwrap(), "7");
    }
}
