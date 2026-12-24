//! Configurable maximum royalty limit (issue #782).
//!
//! Provides a contract-wide, administrator-configurable ceiling on the royalty
//! percentage (in basis points) that creators may assign to any NFT. This
//! prevents excessively large royalty percentages from being configured by
//! restricting every royalty write — including default royalty updates,
//! mint-time assignments, and post-mint royalty updates — to values at or
//! below the stored maximum.
//!
//! # Storage
//! - Key: `DataKey::MaximumRoyaltyBps` (instance storage)
//! - Value: `u32` basis points (`100` bps = `1 %`, `10_000` bps = `100 %`)
//!
//! # Fallback
//! When no explicit maximum has been configured, the hard upper bound
//! [`MAX_ROYALTY_BPS`] (`10_000` bps = `100 %`) is returned so existing
//! behavior is preserved until an administrator opts in to a stricter cap.
//!
//! # Validation Rules
//! - `0..=MAX_ROYALTY_BPS` (`0..=10_000`) is valid; `0` disables all non-zero
//!   royalties.
//! - Any update above `MAX_ROYALTY_BPS` is rejected with
//!   [`Error::InvalidBasisPoints`] without modifying storage.
//! - Any creator royalty assignment above the stored ceiling is rejected with
//!   [`Error::RoyaltyTooHigh`].
//!
//! # Usage
//! ```ignore
//! // Administrator caps creator royalties at 15% (1_500 bps).
//! set_max_royalty_bps(&env, 1_500)?;
//!
//! // Read back the active ceiling.
//! assert_eq!(get_max_royalty_bps(&env), 1_500);
//!
//! // Validate an incoming royalty percentage against the ceiling.
//! validate_royalty_within_max(&env, 1_000)?; // Ok(())
//! validate_royalty_within_max(&env, 2_000)?; // Err(Error::RoyaltyTooHigh)
//! ```
//!
//! # Acceptance Criteria
//! - **Store maximum royalty** — [`set_max_royalty_bps`] / [`get_max_royalty_bps`]
//! - **Validate updates** — [`validate_max_royalty_bps`] checks `0..=MAX_ROYALTY_BPS`
//! - **Reject invalid values** — values above [`MAX_ROYALTY_BPS`] return [`Error::InvalidBasisPoints`]
//! - **Prevent royalty above maximum** — [`validate_royalty_within_max`] returns [`Error::RoyaltyTooHigh`]
//! - **Documentation** — inline module docs, `clips_nft/CONFIGURATION.md`, and `docs/ROYALTIES.md`

use soroban_sdk::Env;

pub use crate::storage_constants::MAX_ROYALTY_BPS;
use crate::types::{DataKey, Error};

// ─── Public API ───────────────────────────────────────────────────────────────

/// Validate a proposed maximum royalty limit (in basis points).
///
/// # Errors
/// Returns [`Error::InvalidBasisPoints`] when `bps > MAX_ROYALTY_BPS` (`10_000`).
pub fn validate_max_royalty_bps(bps: u32) -> Result<(), Error> {
    if bps > MAX_ROYALTY_BPS {
        return Err(Error::InvalidBasisPoints);
    }
    Ok(())
}

/// Persist the configurable maximum royalty limit in basis points.
///
/// # Errors
/// Returns [`Error::InvalidBasisPoints`] (standardized `InvalidRoyaltyBps`)
/// when `bps > MAX_ROYALTY_BPS` (`10_000`).
///
/// # Storage
/// Written to `DataKey::MaximumRoyaltyBps` in instance storage.
pub fn set_max_royalty_bps(env: &Env, bps: u32) -> Result<(), Error> {
    validate_max_royalty_bps(bps)?;
    env.storage()
        .instance()
        .set(&DataKey::MaximumRoyaltyBps, &bps);
    Ok(())
}

/// Return the configurable maximum royalty in basis points.
///
/// Falls back to [`MAX_ROYALTY_BPS`] (`10_000` = `100 %`) if never explicitly set.
pub fn get_max_royalty_bps(env: &Env) -> u32 {
    env.storage()
        .instance()
        .get(&DataKey::MaximumRoyaltyBps)
        .unwrap_or(MAX_ROYALTY_BPS)
}

/// Return `true` if an explicit maximum royalty has been configured.
pub fn has_max_royalty_bps(env: &Env) -> bool {
    env.storage().instance().has(&DataKey::MaximumRoyaltyBps)
}

/// Return `true` if `bps` is at or below the configured maximum royalty.
pub fn allowed_royalty_bps(env: &Env, bps: u32) -> bool {
    bps <= get_max_royalty_bps(env)
}

/// Verify that `bps` respects the configured maximum royalty.
///
/// # Errors
/// Returns [`Error::RoyaltyTooHigh`] (standardized `RoyaltyAboveMaximum`)
/// when `bps > get_max_royalty_bps(env)`.
pub fn validate_royalty_within_max(env: &Env, bps: u32) -> Result<(), Error> {
    if bps > get_max_royalty_bps(env) {
        return Err(Error::RoyaltyTooHigh);
    }
    Ok(())
}

/// Standardized royalty validation error variants.
///
/// These map onto the existing [`Error`] discriminants so that callers can
/// reason about royalty failures in a uniform way:
///
/// | Variant                | [`Error`] variant           |
/// |------------------------|-----------------------------|
/// | `RoyaltyAboveMaximum`  | `Error::RoyaltyTooHigh`     |
/// | `InvalidRoyaltyBps`    | `Error::InvalidBasisPoints` |
/// | `InvalidRecipient`     | `Error::InvalidRecipient`   |
/// | `InvalidRoyaltyState`  | `Error::InvalidConfig`      |
/// | `UnauthorizedUpdate`   | `Error::Unauthorized`       |
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoyaltyError {
    /// Royalty exceeds the configured maximum.
    RoyaltyAboveMaximum,
    /// Royalty basis points are out of range.
    InvalidRoyaltyBps,
    /// Royalty recipient address is invalid.
    InvalidRecipient,
    /// Royalty configuration is in an invalid state.
    InvalidRoyaltyState,
    /// Caller is not authorized to update royalties.
    UnauthorizedUpdate,
}

impl RoyaltyError {
    /// Map the standardized royalty error onto the contract [`Error`].
    pub fn to_error(self) -> Error {
        match self {
            RoyaltyError::RoyaltyAboveMaximum => Error::RoyaltyTooHigh,
            RoyaltyError::InvalidRoyaltyBps => Error::InvalidBasisPoints,
            RoyaltyError::InvalidRecipient => Error::InvalidRecipient,
            RoyaltyError::InvalidRoyaltyState => Error::InvalidConfig,
            RoyaltyError::UnauthorizedUpdate => Error::Unauthorized,
        }
    }
}

/// Verify that `bps` respects the configured maximum royalty, returning the
/// standardized [`RoyaltyError::RoyaltyAboveMaximum`] on failure.
///
/// # Errors
/// Returns [`Error::RoyaltyTooHigh`] when `bps > get_max_royalty_bps(env)`.
pub fn validate_royalty_standardized(env: &Env, bps: u32) -> Result<(), Error> {
    if bps > get_max_royalty_bps(env) {
        return Err(RoyaltyError::RoyaltyAboveMaximum.to_error());
    }
    Ok(())
}

// ─── Unit tests ───────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AtomicMintContract;
    use soroban_sdk::Env;

    fn with_contract<F, R>(f: F) -> R
    where
        F: FnOnce(&Env) -> R,
    {
        let env = Env::default();
        let contract_id = env.register(AtomicMintContract, ());
        env.as_contract(&contract_id, || f(&env))
    }

    // ── get_max_royalty_bps ───────────────────────────────────────────────────
    #[test]
    fn returns_max_constant_before_any_set() {
        with_contract(|env| {
            assert_eq!(get_max_royalty_bps(env), MAX_ROYALTY_BPS);
            assert!(!has_max_royalty_bps(env));
        });
    }

    // ── set_max_royalty_bps ───────────────────────────────────────────────────
    #[test]
    fn set_and_get_round_trip() {
        with_contract(|env| {
            set_max_royalty_bps(env, 1_000).unwrap();
            assert_eq!(get_max_royalty_bps(env), 1_000);
            assert!(has_max_royalty_bps(env));
        });
    }

    #[test]
    fn zero_is_accepted() {
        with_contract(|env| {
            set_max_royalty_bps(env, 0).unwrap();
            assert_eq!(get_max_royalty_bps(env), 0);
        });
    }

    #[test]
    fn max_constant_is_accepted() {
        with_contract(|env| {
            set_max_royalty_bps(env, MAX_ROYALTY_BPS).unwrap();
            assert_eq!(get_max_royalty_bps(env), MAX_ROYALTY_BPS);
        });
    }

    #[test]
    fn above_max_constant_rejected() {
        with_contract(|env| {
            assert_eq!(
                set_max_royalty_bps(env, MAX_ROYALTY_BPS + 1),
                Err(Error::InvalidBasisPoints)
            );
            assert!(!has_max_royalty_bps(env));
        });
    }

    #[test]
    fn large_values_rejected_without_overwriting_existing() {
        with_contract(|env| {
            set_max_royalty_bps(env, 2_000).unwrap();
            assert_eq!(
                set_max_royalty_bps(env, 50_000),
                Err(Error::InvalidBasisPoints)
            );
            assert_eq!(
                set_max_royalty_bps(env, u32::MAX),
                Err(Error::InvalidBasisPoints)
            );
            assert_eq!(get_max_royalty_bps(env), 2_000);
        });
    }

    #[test]
    fn overwrite_stores_latest_value() {
        with_contract(|env| {
            set_max_royalty_bps(env, 100).unwrap();
            set_max_royalty_bps(env, 5_000).unwrap();
            assert_eq!(get_max_royalty_bps(env), 5_000);
        });
    }

    #[test]
    fn validate_max_royalty_bps_checks_bounds() {
        assert!(validate_max_royalty_bps(0).is_ok());
        assert!(validate_max_royalty_bps(MAX_ROYALTY_BPS).is_ok());
        assert_eq!(
            validate_max_royalty_bps(MAX_ROYALTY_BPS + 1),
            Err(Error::InvalidBasisPoints)
        );
    }

    // ── allowed_royalty_bps / validate_royalty_within_max ─────────────────────
    #[test]
    fn default_max_allows_up_to_ten_thousand() {
        with_contract(|env| {
            assert!(allowed_royalty_bps(env, MAX_ROYALTY_BPS));
            assert!(validate_royalty_within_max(env, MAX_ROYALTY_BPS).is_ok());
            assert!(!allowed_royalty_bps(env, MAX_ROYALTY_BPS + 1));
            assert_eq!(
                validate_royalty_within_max(env, MAX_ROYALTY_BPS + 1),
                Err(Error::RoyaltyTooHigh)
            );
        });
    }

    #[test]
    fn stricter_max_rejects_previously_valid_values() {
        with_contract(|env| {
            set_max_royalty_bps(env, 1_000).unwrap();
            assert!(allowed_royalty_bps(env, 1_000));
            assert!(validate_royalty_within_max(env, 1_000).is_ok());

            assert!(!allowed_royalty_bps(env, 1_001));
            assert_eq!(
                validate_royalty_within_max(env, 1_001),
                Err(Error::RoyaltyTooHigh)
            );
        });
    }

    #[test]
    fn zero_max_allows_only_zero() {
        with_contract(|env| {
            set_max_royalty_bps(env, 0).unwrap();
            assert!(allowed_royalty_bps(env, 0));
            assert!(!allowed_royalty_bps(env, 1));
        });
    }
}
