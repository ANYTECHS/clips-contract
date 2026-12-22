//! Chain-level marketplace transaction fee configuration.
//!
//! Stores the marketplace transaction fee in basis points under
//! [`ConfigKey::MarketplaceFee`] in instance storage, separate from royalty fees.

use soroban_sdk::Env;

use crate::types::Error;
use super::keys::ConfigKey;

/// Maximum allowed marketplace fee: 10 % (`1_000` basis points).
pub use crate::storage_constants::{DEFAULT_MARKETPLACE_FEE_BPS, MAX_MARKETPLACE_FEE_BPS};

/// Validate that `fee_bps` does not exceed [`MAX_MARKETPLACE_FEE_BPS`].
///
/// # Errors
/// Returns [`Error::InvalidBasisPoints`] if `fee_bps > MAX_MARKETPLACE_FEE_BPS`.
pub fn validate_marketplace_fee(fee_bps: u32) -> Result<(), Error> {
    if fee_bps > MAX_MARKETPLACE_FEE_BPS {
        return Err(Error::InvalidBasisPoints);
    }
    Ok(())
}

/// Returns the current marketplace fee in basis points, defaulting to `0`.
pub fn get_marketplace_fee(env: &Env) -> u32 {
    env.storage()
        .instance()
        .get(&ConfigKey::MarketplaceFee)
        .unwrap_or(DEFAULT_MARKETPLACE_FEE_BPS)
}

/// Returns `true` if a marketplace fee has been explicitly stored.
pub fn has_marketplace_fee(env: &Env) -> bool {
    env.storage().instance().has(&ConfigKey::MarketplaceFee)
}

/// Sets the marketplace transaction fee in basis points.
///
/// # Errors
/// Returns [`Error::InvalidBasisPoints`] if `fee_bps` exceeds [`MAX_MARKETPLACE_FEE_BPS`].
pub fn set_marketplace_fee(env: &Env, fee_bps: u32) -> Result<(), Error> {
    validate_marketplace_fee(fee_bps)?;
    env.storage()
        .instance()
        .set(&ConfigKey::MarketplaceFee, &fee_bps);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain_config::platform_fee::{get_platform_fee, set_platform_fee};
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
    fn test_marketplace_fee_get_and_set() {
        with_contract(|env| {
            assert_eq!(get_marketplace_fee(env), 0);
            assert!(!has_marketplace_fee(env));

            assert!(set_marketplace_fee(env, 250).is_ok());
            assert_eq!(get_marketplace_fee(env), 250);
            assert!(has_marketplace_fee(env));

            assert!(set_marketplace_fee(env, MAX_MARKETPLACE_FEE_BPS).is_ok());
            assert_eq!(get_marketplace_fee(env), MAX_MARKETPLACE_FEE_BPS);

            assert_eq!(
                set_marketplace_fee(env, MAX_MARKETPLACE_FEE_BPS + 1),
                Err(Error::InvalidBasisPoints)
            );
            assert_eq!(get_marketplace_fee(env), MAX_MARKETPLACE_FEE_BPS);
        });
    }

    #[test]
    fn test_marketplace_fee_is_independent_of_platform_fee() {
        with_contract(|env| {
            set_platform_fee(env, 100).unwrap();
            set_marketplace_fee(env, 300).unwrap();
            assert_eq!(get_platform_fee(env), 100);
            assert_eq!(get_marketplace_fee(env), 300);
        });
    }
}
