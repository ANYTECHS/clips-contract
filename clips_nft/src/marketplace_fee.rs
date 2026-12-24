//! Marketplace transaction fee configuration.
//!
//! Stores the marketplace transaction fee percentage in basis points (bps)
//! separately from creator royalty fees (`DataKey::DefaultRoyaltyBps`,
//! `DataKey::MaximumRoyaltyBps`, `DataKey::Royalty(_)`) and platform fees
//! (`DataKey::PlatformFee`).
//!
//! # Storage
//! Key: `DataKey::MarketplaceFee` (instance storage)
//!
//! # Limits
//! `0` – `1_000` bps inclusive (0 % – 10 %)
//!
//! # Usage
//! ```ignore
//! // Set the marketplace transaction fee to 2.5% (250 bps).
//! set_marketplace_fee(&env, 250)?;
//!
//! // Read it back (defaults to 0 bps when never set).
//! let fee_bps = get_marketplace_fee(&env);
//! ```

use soroban_sdk::Env;

use crate::types::{DataKey, Error};

pub use crate::storage_constants::{
    DEFAULT_MARKETPLACE_FEE_BPS, MAX_MARKETPLACE_FEE_BPS, MIN_MARKETPLACE_FEE_BPS,
};

/// Validate that a marketplace transaction fee (in basis points) is within allowed limits.
///
/// # Errors
/// Returns [`Error::InvalidBasisPoints`] if `fee_bps > MAX_MARKETPLACE_FEE_BPS`.
pub fn validate_marketplace_fee(fee_bps: u32) -> Result<(), Error> {
    if fee_bps > MAX_MARKETPLACE_FEE_BPS {
        return Err(Error::InvalidBasisPoints);
    }
    Ok(())
}

/// Store the marketplace transaction fee in basis points.
///
/// Stored independently from royalty fee settings so marketplace fees can be
/// updated without modifying creator royalties.
///
/// # Errors
/// Returns [`Error::InvalidBasisPoints`] if `fee_bps > MAX_MARKETPLACE_FEE_BPS`.
pub fn set_marketplace_fee(env: &Env, fee_bps: u32) -> Result<(), Error> {
    validate_marketplace_fee(fee_bps)?;
    env.storage()
        .instance()
        .set(&DataKey::MarketplaceFee, &fee_bps);
    Ok(())
}

/// Return the current marketplace transaction fee in basis points
/// (defaults to [`DEFAULT_MARKETPLACE_FEE_BPS`] = `0`).
pub fn get_marketplace_fee(env: &Env) -> u32 {
    env.storage()
        .instance()
        .get(&DataKey::MarketplaceFee)
        .unwrap_or(DEFAULT_MARKETPLACE_FEE_BPS)
}

/// Return `true` if a marketplace transaction fee has been explicitly stored.
pub fn has_marketplace_fee(env: &Env) -> bool {
    env.storage().instance().has(&DataKey::MarketplaceFee)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::default_royalty::{get_default_royalty_bps, set_default_royalty_bps};
    use crate::platform_fee::{get_platform_fee, set_platform_fee};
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

    #[test]
    fn defaults_to_zero_before_set() {
        with_contract(|env| {
            assert_eq!(get_marketplace_fee(env), DEFAULT_MARKETPLACE_FEE_BPS);
            assert!(!has_marketplace_fee(env));
        });
    }

    #[test]
    fn set_and_get_round_trip() {
        with_contract(|env| {
            set_marketplace_fee(env, 250).unwrap();
            assert_eq!(get_marketplace_fee(env), 250);
            assert!(has_marketplace_fee(env));
        });
    }

    #[test]
    fn accepts_zero_and_max_boundaries() {
        with_contract(|env| {
            set_marketplace_fee(env, MIN_MARKETPLACE_FEE_BPS).unwrap();
            assert_eq!(get_marketplace_fee(env), 0);

            set_marketplace_fee(env, MAX_MARKETPLACE_FEE_BPS).unwrap();
            assert_eq!(get_marketplace_fee(env), MAX_MARKETPLACE_FEE_BPS);
        });
    }

    #[test]
    fn rejects_fee_above_maximum() {
        with_contract(|env| {
            assert_eq!(
                set_marketplace_fee(env, MAX_MARKETPLACE_FEE_BPS + 1),
                Err(Error::InvalidBasisPoints)
            );
            assert_eq!(
                set_marketplace_fee(env, 10_000),
                Err(Error::InvalidBasisPoints)
            );
            assert_eq!(
                set_marketplace_fee(env, u32::MAX),
                Err(Error::InvalidBasisPoints)
            );
            assert!(!has_marketplace_fee(env));
            assert_eq!(get_marketplace_fee(env), DEFAULT_MARKETPLACE_FEE_BPS);
        });
    }

    #[test]
    fn overwrite_stores_latest_value() {
        with_contract(|env| {
            set_marketplace_fee(env, 150).unwrap();
            set_marketplace_fee(env, 400).unwrap();
            assert_eq!(get_marketplace_fee(env), 400);
        });
    }

    #[test]
    fn stored_separately_from_royalty_and_platform_fees() {
        with_contract(|env| {
            set_default_royalty_bps(env, 750).unwrap();
            set_platform_fee(env, 100).unwrap();
            set_marketplace_fee(env, 250).unwrap();

            assert_eq!(get_default_royalty_bps(env), 750);
            assert_eq!(get_platform_fee(env), 100);
            assert_eq!(get_marketplace_fee(env), 250);

            // Updating marketplace fee does not alter royalty or platform fee.
            set_marketplace_fee(env, 300).unwrap();
            assert_eq!(get_default_royalty_bps(env), 750);
            assert_eq!(get_platform_fee(env), 100);
            assert_eq!(get_marketplace_fee(env), 300);
        });
    }
}
