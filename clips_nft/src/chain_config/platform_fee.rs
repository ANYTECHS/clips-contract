//! Chain-level platform fee configuration.
//!
//! Stores the platform fee percentage in basis points under
//! [`ConfigKey::PlatformFee`] in instance storage.

use soroban_sdk::Env;

use crate::types::Error;
use super::keys::ConfigKey;

/// Maximum allowed platform fee: 10 % (`1_000` basis points).
pub use crate::storage_constants::{DEFAULT_PLATFORM_FEE_BPS, MAX_PLATFORM_FEE_BPS};

/// Validate that `fee_bps` does not exceed [`MAX_PLATFORM_FEE_BPS`].
///
/// # Errors
/// Returns [`Error::InvalidBasisPoints`] if `fee_bps > MAX_PLATFORM_FEE_BPS`.
pub fn validate_platform_fee(fee_bps: u32) -> Result<(), Error> {
    if fee_bps > MAX_PLATFORM_FEE_BPS {
        return Err(Error::InvalidBasisPoints);
    }
    Ok(())
}

/// Returns the current platform fee in basis points, defaulting to `0`.
pub fn get_platform_fee(env: &Env) -> u32 {
    env.storage()
        .instance()
        .get(&ConfigKey::PlatformFee)
        .unwrap_or(DEFAULT_PLATFORM_FEE_BPS)
}

/// Returns `true` if a platform fee has been explicitly stored.
pub fn has_platform_fee(env: &Env) -> bool {
    env.storage().instance().has(&ConfigKey::PlatformFee)
}

/// Sets the platform fee in basis points.
///
/// # Errors
/// Returns [`Error::InvalidBasisPoints`] if `fee_bps` exceeds [`MAX_PLATFORM_FEE_BPS`].
pub fn set_platform_fee(env: &Env, fee_bps: u32) -> Result<(), Error> {
    validate_platform_fee(fee_bps)?;
    env.storage()
        .instance()
        .set(&ConfigKey::PlatformFee, &fee_bps);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AtomicMintContract;

    fn with_contract<F, R>(f: F) -> R
    where
        F: FnOnce(&Env) -> R,
    {
        let env = Env::default();
        let contract_id = env.register(AtomicMintContract, ());
        env.as_contract(&contract_id, || f(&env))
    }

    #[test]
    fn test_platform_fee_get_and_set() {
        with_contract(|env| {
            assert_eq!(get_platform_fee(env), 0);
            assert!(!has_platform_fee(env));

            assert!(set_platform_fee(env, 500).is_ok());
            assert_eq!(get_platform_fee(env), 500);
            assert!(has_platform_fee(env));

            assert!(set_platform_fee(env, MAX_PLATFORM_FEE_BPS).is_ok());
            assert_eq!(get_platform_fee(env), MAX_PLATFORM_FEE_BPS);

            assert_eq!(
                set_platform_fee(env, MAX_PLATFORM_FEE_BPS + 1),
                Err(Error::InvalidBasisPoints)
            );
            assert_eq!(get_platform_fee(env), MAX_PLATFORM_FEE_BPS);
        });
    }
}
