//! Minting Fee Configuration — resolves issue #1132 and #1507.
//!
//! Stores and validates configurable fees charged whenever an NFT is minted.

use soroban_sdk::{Address, Env};

use crate::types::Error;
use super::keys::ConfigKey;

/// Maximum allowed minting fee (10,000,000,000 stroops or units).
pub const MAX_MINTING_FEE: i128 = 10_000_000_000;

/// Return the configured minting fee, defaulting to 0.
pub fn get_minting_fee(env: &Env) -> i128 {
    env.storage()
        .instance()
        .get(&ConfigKey::MintingFee)
        .unwrap_or(0)
}

/// Set the minting fee after validating that it is non-negative and within limits.
///
/// Requires the caller to be an authorized configuration admin.
///
/// # Errors
/// Returns [`Error::InvalidConfig`] if fee is negative or exceeds [`MAX_MINTING_FEE`].
/// Returns an authorization error if `updater` is not a config admin.
pub fn set_minting_fee(env: &Env, updater: Address, fee: i128) -> Result<(), Error> {
    crate::config_guard::require_config_admin(env, &updater)?;

    if fee < 0 || fee > MAX_MINTING_FEE {
        return Err(Error::InvalidConfig);
    }

    env.storage().instance().set(&ConfigKey::MintingFee, &fee);

    crate::config_updated_event::emit_config_updated(
        env,
        &updater,
        &ConfigKey::MintingFee,
        env.ledger().timestamp(),
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::Env;

    fn setup() -> (Env, Address) {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        crate::config_guard::set_config_admin(&env, &admin);
        (env, admin)
    }

    #[test]
    fn get_defaults_to_zero() {
        let env = Env::default();
        assert_eq!(get_minting_fee(&env), 0);
    }

    #[test]
    fn set_and_get_valid_value() {
        let (env, admin) = setup();
        set_minting_fee(&env, admin, 1_000).unwrap();
        assert_eq!(get_minting_fee(&env), 1_000);
    }

    #[test]
    fn set_zero_is_allowed() {
        let (env, admin) = setup();
        set_minting_fee(&env, admin, 0).unwrap();
        assert_eq!(get_minting_fee(&env), 0);
    }

    #[test]
    fn set_max_boundary_is_allowed() {
        let (env, admin) = setup();
        set_minting_fee(&env, admin, MAX_MINTING_FEE).unwrap();
        assert_eq!(get_minting_fee(&env), MAX_MINTING_FEE);
    }

    #[test]
    fn rejects_negative_fee() {
        let (env, admin) = setup();
        let result = set_minting_fee(&env, admin, -1);
        assert_eq!(result, Err(Error::InvalidConfig));
        assert_eq!(get_minting_fee(&env), 0);
    }

    #[test]
    fn rejects_over_max_fee() {
        let (env, admin) = setup();
        let result = set_minting_fee(&env, admin, MAX_MINTING_FEE + 1);
        assert_eq!(result, Err(Error::InvalidConfig));
        assert_eq!(get_minting_fee(&env), 0);
    }

    #[test]
    fn rejects_unauthorized_caller() {
        let (env, _admin) = setup();
        let stranger = Address::generate(&env);
        let result = set_minting_fee(&env, stranger, 500);
        assert!(result.is_err());
        assert_eq!(get_minting_fee(&env), 0);
    }
}