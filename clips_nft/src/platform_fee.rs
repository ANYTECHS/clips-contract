//! Platform fee configuration.
//!
//! Stores the platform fee percentage in basis points (bps) collected during
//! marketplace transactions. Maximum allowed fee is 1 000 bps (10 %).
//!
//! # Storage
//! Key: `DataKey::PlatformFee` (instance storage)
//!
//! # Limits
//! `0` – `1_000` bps inclusive (0 % – 10 %)
//!
//! # Usage
//! ```ignore
//! // Set the platform fee to 2.5% (250 bps).
//! set_platform_fee(&env, 250)?;
//!
//! // Read it back (defaults to 0 bps when never set).
//! let fee_bps = get_platform_fee(&env);
//! ```

use soroban_sdk::Env;

use crate::types::{DataKey, Error};

pub use crate::storage_constants::{
    DEFAULT_PLATFORM_FEE_BPS, MAX_PLATFORM_FEE_BPS, MIN_PLATFORM_FEE_BPS,
};

/// Validate that a platform fee value (in basis points) is within allowed limits.
///
/// # Errors
/// Returns [`Error::InvalidBasisPoints`] if `fee_bps > MAX_PLATFORM_FEE_BPS`.
pub fn validate_platform_fee(fee_bps: u32) -> Result<(), Error> {
    if fee_bps > MAX_PLATFORM_FEE_BPS {
        return Err(Error::InvalidBasisPoints);
    }
    Ok(())
}

/// Store the platform fee in basis points.
///
/// # Errors
/// Returns [`Error::InvalidBasisPoints`] if `fee_bps > MAX_PLATFORM_FEE_BPS`.
pub fn set_platform_fee(env: &Env, fee_bps: u32) -> Result<(), Error> {
    validate_platform_fee(fee_bps)?;
    env.storage()
        .instance()
        .set(&DataKey::PlatformFee, &fee_bps);
    Ok(())
}

/// Return the current platform fee in basis points (defaults to [`DEFAULT_PLATFORM_FEE_BPS`] = `0`).
pub fn get_platform_fee(env: &Env) -> u32 {
    env.storage()
        .instance()
        .get(&DataKey::PlatformFee)
        .unwrap_or(DEFAULT_PLATFORM_FEE_BPS)
}

/// Return `true` if a platform fee has been explicitly stored.
pub fn has_platform_fee(env: &Env) -> bool {
    env.storage().instance().has(&DataKey::PlatformFee)
}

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

    #[test]
    fn defaults_to_zero_before_set() {
        with_contract(|env| {
            assert_eq!(get_platform_fee(env), DEFAULT_PLATFORM_FEE_BPS);
            assert!(!has_platform_fee(env));
        });
    }

    #[test]
    fn set_and_get_round_trip() {
        with_contract(|env| {
            set_platform_fee(env, 250).unwrap();
            assert_eq!(get_platform_fee(env), 250);
            assert!(has_platform_fee(env));
        });
    }

    #[test]
    fn accepts_zero_and_max_boundaries() {
        with_contract(|env| {
            set_platform_fee(env, MIN_PLATFORM_FEE_BPS).unwrap();
            assert_eq!(get_platform_fee(env), 0);

            set_platform_fee(env, MAX_PLATFORM_FEE_BPS).unwrap();
            assert_eq!(get_platform_fee(env), MAX_PLATFORM_FEE_BPS);
        });
    }

    #[test]
    fn rejects_fee_above_maximum() {
        with_contract(|env| {
            assert_eq!(
                set_platform_fee(env, MAX_PLATFORM_FEE_BPS + 1),
                Err(Error::InvalidBasisPoints)
            );
            assert_eq!(
                set_platform_fee(env, 10_000),
                Err(Error::InvalidBasisPoints)
            );
            assert_eq!(
                set_platform_fee(env, u32::MAX),
                Err(Error::InvalidBasisPoints)
            );
            assert!(!has_platform_fee(env));
            assert_eq!(get_platform_fee(env), DEFAULT_PLATFORM_FEE_BPS);
        });
    }

    #[test]
    fn overwrite_stores_latest_value() {
        with_contract(|env| {
            set_platform_fee(env, 100).unwrap();
            set_platform_fee(env, 500).unwrap();
            assert_eq!(get_platform_fee(env), 500);
        });
    }

    #[test]
    fn validate_platform_fee_checks_bounds() {
        assert!(validate_platform_fee(0).is_ok());
        assert!(validate_platform_fee(MAX_PLATFORM_FEE_BPS).is_ok());
        assert_eq!(
            validate_platform_fee(MAX_PLATFORM_FEE_BPS + 1),
            Err(Error::InvalidBasisPoints)
        );
    }
}
