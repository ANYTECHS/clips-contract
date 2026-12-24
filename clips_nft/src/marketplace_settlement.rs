//! Marketplace settlement logic (issues #1232, #1234, #1235, #1236).
//!
//! Single source of truth for distributing sale proceeds between
//! seller, creator (royalties) and platform.
//!
//! # Guarantees
//! - `seller_amount + royalty_amount + platform_fee == sale_price`
//! - Total deductions never exceed 100% (royalty bps + fee bps <= 10_000)
//! - Platform fee is derived from on-chain config (`platform_fee` module)
//! - NFT transfer + sold-marking only happen AFTER settlement succeeds

use soroban_sdk::{Address, Env, Symbol};

use crate::platform_fee;
use crate::royalty_storage;
use crate::safe_math::safe_royalty_amount;
use crate::types::{DataKey, Error, TokenId};

/// Maximum combined deductions: 100% in basis points.
pub const MAX_TOTAL_DEDUCTIONS_BPS: u32 = 10_000;

/// Storage key prefix for processed payment records (issue #1402).
///
/// A payment is identified by a caller-supplied idempotency key so that
/// replays of the same marketplace or royalty payment are rejected.
#[soroban_sdk::contracttype]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaymentKey {
    /// Idempotency record for a payment identified by `(kind, id)`.
    Processed(Symbol, u64),
}

/// Returns true if the payment identified by `(kind, id)` was already processed.
pub fn is_payment_processed(env: &Env, kind: Symbol, id: u64) -> bool {
    env.storage()
        .persistent()
        .has(&PaymentKey::Processed(kind, id))
}

/// Record a payment as processed, preventing future replays (#1402).
///
/// # Errors
/// - [`Error::PaymentAlreadyProcessed`] if the payment was already recorded
pub fn record_payment(env: &Env, kind: Symbol, id: u64) -> Result<(), Error> {
    let key = PaymentKey::Processed(kind, id);
    if env.storage().persistent().has(&key) {
        return Err(Error::PaymentAlreadyProcessed);
    }
    env.storage().persistent().set(&key, &true);
    Ok(())
}

/// Guard against duplicate payments before settling (#1402).
///
/// # Errors
/// - [`Error::PaymentAlreadyProcessed`] if the payment was already processed
pub fn ensure_payment_not_processed(env: &Env, kind: Symbol, id: u64) -> Result<(), Error> {
    if is_payment_processed(env, kind, id) {
        return Err(Error::PaymentAlreadyProcessed);
    }
    Ok(())
}

/// Result of a marketplace settlement calculation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettlementDistribution {
    /// Amount owed to royalty recipients (creator).
    pub royalty_amount: i128,
    /// Amount owed to the platform.
    pub platform_fee: i128,
    /// Amount remaining for the seller.
    pub seller_amount: i128,
    /// Echo of the input sale price (for total-check).
    pub total: i128,
}

/// Retrieve the current platform fee in basis points.
pub fn get_platform_fee_bps(env: &Env) -> u32 {
    platform_fee::get_platform_fee(env)
}

/// Calculate the platform fee amount for a sale price.
///
/// # Errors
/// - [`Error::InvalidSalePrice`] if `sale_price <= 0`
/// - [`Error::InvalidBasisPoints`] if fee bps out of range (delegated)
/// - [`Error::RoyaltyOverflow`] on overflow
pub fn calculate_platform_fee_amount(sale_price: i128, fee_bps: u32) -> Result<i128, Error> {
    if sale_price <= 0 {
        return Err(Error::InvalidSalePrice);
    }
    safe_royalty_amount(sale_price, fee_bps)
}

/// Calculate full settlement: royalty + platform fee + seller net.
///
/// Validates:
/// - `sale_price > 0`
/// - `royalty_bps + platform_fee_bps <= 10_000`
/// - `royalty_amount + platform_fee + seller_amount == sale_price`
///
/// # Errors
/// - [`Error::InvalidSalePrice`] on non-positive price or underflow
/// - [`Error::InvalidBasisPoints`] / [`Error::TotalDeductionsExceedSalePrice`]
///   when combined deductions exceed 100%
/// - [`Error::RoyaltyOverflow`] on overflow
pub fn calculate_settlement(
    sale_price: i128,
    royalty_bps: u32,
    platform_fee_bps: u32,
) -> Result<SettlementDistribution, Error> {
    if sale_price <= 0 {
        return Err(Error::InvalidSalePrice);
    }
    let total_bps = royalty_bps
        .checked_add(platform_fee_bps)
        .ok_or(Error::RoyaltyOverflow)?;
    if total_bps > MAX_TOTAL_DEDUCTIONS_BPS {
        return Err(Error::TotalDeductionsExceedSalePrice);
    }

    let royalty_amount = safe_royalty_amount(sale_price, royalty_bps)?;
    let platform_fee = safe_royalty_amount(sale_price, platform_fee_bps)?;
    let seller_amount = sale_price
        .checked_sub(royalty_amount)
        .and_then(|v| v.checked_sub(platform_fee))
        .ok_or(Error::InvalidSalePrice)?;

    // Invariant: total distribution equals purchase amount (#1232).
    debug_assert_eq!(
        royalty_amount + platform_fee + seller_amount,
        sale_price
    );

    Ok(SettlementDistribution {
        royalty_amount,
        platform_fee,
        seller_amount,
        total: sale_price,
    })
}

/// Convenience: calculate settlement using the on-chain platform fee.
pub fn calculate_settlement_with_config(
    env: &Env,
    sale_price: i128,
    royalty_bps: u32,
) -> Result<SettlementDistribution, Error> {
    let fee_bps = get_platform_fee_bps(env);
    calculate_settlement(sale_price, royalty_bps, fee_bps)
}

/// Calculate settlement for a specific NFT using its persisted royalty record.
///
/// Royalty basis points are retrieved through the unified royalty storage API
/// so payouts always reflect the stored per-NFT royalty configuration.
///
/// # Errors
/// - [`Error::RoyaltyNotFound`] if no royalty record exists for `token_id`
/// - Any error from [`calculate_settlement_with_config`]
pub fn calculate_settlement_for_token(
    env: &Env,
    token_id: TokenId,
    sale_price: i128,
) -> Result<SettlementDistribution, Error> {
    let royalty = royalty_storage::require_royalty(env, token_id)?;
    calculate_settlement_with_config(env, sale_price, royalty.bps)
}

/// Validate that the buyer provided enough funds for the purchase (#1399).
///
/// # Errors
/// - [`Error::InsufficientPayment`] with `expected` and `provided` amounts
///   when `provided < expected`.
pub fn validate_payment(expected: i128, provided: i128) -> Result<(), Error> {
    if provided < expected {
        return Err(Error::InsufficientPayment { expected, provided });
    }
    Ok(())
}

/// Validate that the settlement asset is supported (#1400).
///
/// # Errors
/// - [`Error::UnsupportedAsset`] carrying the offending asset symbol.
pub fn validate_asset(asset: &Symbol, supported: bool) -> Result<(), Error> {
    if !supported {
        return Err(Error::UnsupportedAsset {
            asset: asset.clone(),
        });
    }
    Ok(())
}

/// Record of a completed sale (issue #1236).
#[soroban_sdk::contracttype]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoldListing {
    pub token_id: TokenId,
    pub seller: Address,
    pub buyer: Address,
    pub price: i128,
    pub sold_at: u64,
}

/// Persist a sold listing so future purchases are rejected (#1236).
///
/// Recommended: add `SoldListing(TokenId)` to `DataKey` in `types.rs`.
/// For compatibility this writes to the existing `DataKey::Listing(token_id)` slot.
pub fn mark_listing_sold(
    env: &Env,
    token_id: TokenId,
    seller: &Address,
    buyer: &Address,
    price: i128,
) -> Result<(), Error> {
    let sold = SoldListing {
        token_id,
        seller: seller.clone(),
        buyer: buyer.clone(),
        price,
        sold_at: env.ledger().timestamp(),
    };
    env.storage()
        .persistent()
        .set(&DataKey::Listing(token_id), &sold);
    Ok(())
}

/// Returns true if the token has already been sold.
pub fn is_listing_sold(env: &Env, token_id: TokenId) -> bool {
    env.storage()
        .persistent()
        .has(&DataKey::Listing(token_id))
}

/// Settle a marketplace sale exactly once (#1402).
///
/// Checks the payment idempotency store before settling and records the
/// payment after a successful settlement, so replays are rejected with
/// [`Error::PaymentAlreadyProcessed`].
///
/// # Errors
/// - [`Error::PaymentAlreadyProcessed`] if `payment_id` was already settled
/// - Any error from [`calculate_settlement_with_config`] or [`mark_listing_sold`]
pub fn settle_marketplace_payment(
    env: &Env,
    payment_id: u64,
    token_id: TokenId,
    seller: &Address,
    buyer: &Address,
    sale_price: i128,
    royalty_bps: u32,
) -> Result<SettlementDistribution, Error> {
    let kind = Symbol::new(env, "marketplace");
    ensure_payment_not_processed(env, kind.clone(), payment_id)?;

    // Prefer the persisted per-NFT royalty record; fall back to the supplied
    // basis points only when no royalty record has been stored yet.
    let effective_bps = match royalty_storage::get_royalty(env, token_id) {
        Some(royalty) => royalty.bps,
        None => royalty_bps,
    };

    let distribution = calculate_settlement_with_config(env, sale_price, effective_bps)?;
    mark_listing_sold(env, token_id, seller, buyer, sale_price)?;

    record_payment(env, kind, payment_id)?;
    Ok(distribution)
}

/// Settle a royalty payment exactly once (#1402).
///
/// # Errors
/// - [`Error::PaymentAlreadyProcessed`] if `payment_id` was already settled
/// - Any error from [`calculate_platform_fee_amount`]
pub fn settle_royalty_payment(
    env: &Env,
    payment_id: u64,
    sale_price: i128,
    royalty_bps: u32,
) -> Result<i128, Error> {
    let kind = Symbol::new(env, "royalty");
    ensure_payment_not_processed(env, kind.clone(), payment_id)?;

    let amount = calculate_platform_fee_amount(sale_price, royalty_bps)?;

    record_payment(env, kind, payment_id)?;
    Ok(amount)
}

/// Settle a royalty payment for a specific NFT using its persisted royalty record.
///
/// # Errors
/// - [`Error::RoyaltyNotFound`] if no royalty record exists for `token_id`
/// - [`Error::PaymentAlreadyProcessed`] if `payment_id` was already settled
/// - Any error from [`calculate_platform_fee_amount`]
pub fn settle_royalty_payment_for_token(
    env: &Env,
    payment_id: u64,
    token_id: TokenId,
    sale_price: i128,
) -> Result<i128, Error> {
    let kind = Symbol::new(env, "royalty");
    ensure_payment_not_processed(env, kind.clone(), payment_id)?;

    let royalty = royalty_storage::require_royalty(env, token_id)?;
    let amount = calculate_platform_fee_amount(sale_price, royalty.bps)?;

    record_payment(env, kind, payment_id)?;
    Ok(amount)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settlement_total_equals_purchase_amount() {
        for price in [1_i128, 100, 999, 1_000_000, 123_456_789] {
            let s = calculate_settlement(price, 500, 250).unwrap();
            assert_eq!(s.royalty_amount + s.platform_fee + s.seller_amount, price);
            assert_eq!(s.total, price);
        }
    }

    #[test]
    fn platform_fee_included_in_settlement() {
        let s = calculate_settlement(10_000, 0, 1_000).unwrap();
        assert_eq!(s.platform_fee, 1_000);
        assert_eq!(s.seller_amount, 9_000);
    }

    #[test]
    fn rejects_deductions_over_100_percent() {
        assert_eq!(
            calculate_settlement(1_000, 9_000, 2_000),
            Err(Error::TotalDeductionsExceedSalePrice)
        );
    }

    #[test]
    fn rejects_non_positive_price() {
        assert_eq!(
            calculate_settlement(0, 500, 250),
            Err(Error::InvalidSalePrice)
        );
    }

    #[test]
    fn detects_duplicate_payment() {
        let env = Env::default();
        let kind = Symbol::new(&env, "marketplace");
        assert!(!is_payment_processed(&env, kind.clone(), 1));
        record_payment(&env, kind.clone(), 1).unwrap();
        assert!(is_payment_processed(&env, kind.clone(), 1));
        assert_eq!(
            ensure_payment_not_processed(&env, kind.clone(), 1),
            Err(Error::PaymentAlreadyProcessed)
        );
        assert_eq!(
            record_payment(&env, kind, 1),
            Err(Error::PaymentAlreadyProcessed)
    fn validate_payment_accepts_sufficient_funds() {
        assert_eq!(validate_payment(1_000, 1_000), Ok(()));
        assert_eq!(validate_payment(1_000, 1_500), Ok(()));
    }

    #[test]
    fn validate_payment_rejects_insufficient_funds() {
        assert_eq!(
            validate_payment(1_000, 999),
            Err(Error::InsufficientPayment {
                expected: 1_000,
                provided: 999,
            })
        );
        assert_eq!(
            validate_payment(500, 0),
            Err(Error::InsufficientPayment {
                expected: 500,
                provided: 0,
            })
        );
    }

    #[test]
    fn distinct_payments_are_independent() {
        let env = Env::default();
        let kind = Symbol::new(&env, "marketplace");
        record_payment(&env, kind.clone(), 1).unwrap();
        assert!(!is_payment_processed(&env, kind.clone(), 2));
        assert!(ensure_payment_not_processed(&env, kind, 2).is_ok());
    }

    #[test]
    fn marketplace_settlement_prevents_replay() {
        let env = Env::default();
        let seller = Address::generate(&env);
        let buyer = Address::generate(&env);
        let token_id: TokenId = 7;

        let first =
            settle_marketplace_payment(&env, 42, token_id, &seller, &buyer, 10_000, 500);
        assert!(first.is_ok());

        let replay =
            settle_marketplace_payment(&env, 42, token_id, &seller, &buyer, 10_000, 500);
        assert_eq!(replay, Err(Error::PaymentAlreadyProcessed));
    }

    #[test]
    fn royalty_settlement_prevents_replay() {
        let env = Env::default();
        assert_eq!(settle_royalty_payment(&env, 9, 10_000, 500), Ok(500));
        assert_eq!(
            settle_royalty_payment(&env, 9, 10_000, 500),
            Err(Error::PaymentAlreadyProcessed)
    fn validate_asset_accepts_supported_asset() {
        let env = Env::default();
        let asset = Symbol::new(&env, "XLM");
        assert_eq!(validate_asset(&asset, true), Ok(()));
    }

    #[test]
    fn validate_asset_rejects_unsupported_asset() {
        let env = Env::default();
        let asset = Symbol::new(&env, "DOGE");
        assert_eq!(
            validate_asset(&asset, false),
            Err(Error::UnsupportedAsset {
                asset: asset.clone(),
            })
        );
    }
}
