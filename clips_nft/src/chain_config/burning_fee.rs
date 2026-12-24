//! Burning Fee Configuration — resolves issue #1133 and #1508.
//!
//! Stores and validates configurable fees charged whenever an NFT is burned.

use soroban_sdk::{Address, Env};

use crate::types::Error;
use super::keys::ConfigKey;

/// Maximum allowed burning fee.
pub const MAX_BURNING_FEE: i128 = 10_000_000_000;

/// Return the configured burning fee, defaulting to 0.
pub fn get_burning_fee(env: &Env) -> i128 {
    env.storage()
        .instance()
        .get(&ConfigKey::BurningFee)
        .unwrap_or(0)
}

/// Set the burning fee after validating that it is non-negative and within limits.
///
/// Requires the `admin` to be an authorized configuration admin.
///
/// # Errors
/// Returns [`Error::InvalidConfig`] if fee is negative or exceeds [`MAX_BURNING_FEE`].
/// Returns an authorization error if `admin` is not a configuration admin.
pub fn set_burning_fee(env: &Env, admin: Address, fee: i128) -> Result<(), Error> {
    crate::config_guard::require_config_admin(env, &admin)?;

    if fee < 0 || fee > MAX_BURNING_FEE {
        return Err(Error::InvalidConfig);
    }

    env.storage().instance().set(&ConfigKey::BurningFee, &fee);

    crate::config_updated_event::emit_config_updated(
        env,
        &admin,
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
        assert_eq!(get_burning_fee(&env), 0);
    }

    #[test]
    fn set_and_get_valid_value() {
        let (env, admin) = setup();
        set_burning_fee(&env, admin, 500).unwrap();
        assert_eq!(get_burning_fee(&env), 500);
    }

    #[test]
    fn set_zero_is_valid() {
        let (env, admin) = setup();
        set_burning_fee(&env, admin, 0).unwrap();
        assert_eq!(get_burning_fee(&env), 0);
    }

    #[test]
    fn set_max_boundary_is_valid() {
        let (env, admin) = setup();
        set_burning_fee(&env, admin, MAX_BURNING_FEE).unwrap();
        assert_eq!(get_burning_fee(&env), MAX_BURNING_FEE);
    }

    #[test]
    fn rejects_negative_fee() {
        let (env, admin) = setup();
        let result = set_burning_fee(&env, admin, -1);
        assert_eq!(result, Err(Error::InvalidConfig));
        assert_eq!(get_burning_fee(&env), 0);
    }

    #[test]
    fn rejects_over_max_fee() {
        let (env, admin) = setup();
        let result = set_burning_fee(&env, admin, MAX_BURNING_FEE + 1);
        assert_eq!(result, Err(Error::InvalidConfig));
        assert_eq!(get_burning_fee(&env), 0);
    }

    #[test]
    fn rejects_unauthorized_caller() {
        let (env, _admin) = setup();
        let unauthorized = Address::generate(&env);
        let result = set_burning_fee(&env, unauthorized, 100);
        assert!(result.is_err());
        assert_eq!(get_burning_fee(&env), 0);
    }
}