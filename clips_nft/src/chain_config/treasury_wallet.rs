//! Treasury Wallet Configuration — resolves issue #1509.
//!
//! Stores and validates the wallet address that receives platform fees.

use soroban_sdk::{Address, Env};

use crate::types::Error;
use super::keys::ConfigKey;

/// Retrieve the treasury wallet address from instance storage.
pub fn get_treasury_wallet(env: &Env) -> Option<Address> {
    env.storage().instance().get(&ConfigKey::TreasuryWallet)
}

/// Save the treasury wallet address to instance storage after validation.
///
/// Requires admin authorization, validates the address (rejecting the
/// contract's own address and blacklisted addresses), persists it, and
/// emits a configuration-updated event.
pub fn set_treasury_wallet(env: &Env, wallet: &Address) -> Result<(), Error> {
    crate::config_guard::require_config_admin(env)?;

    crate::config_validator::validate_address(env, wallet)?;

    env.storage()
        .instance()
        .set(&ConfigKey::TreasuryWallet, wallet);

    crate::config_updated_event::emit_config_updated(env, &ConfigKey::TreasuryWallet, wallet);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    fn setup() -> (Env, Address) {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        crate::config_guard::set_config_admin(&env, &admin);
        (env, admin)
    }

    #[test]
    fn test_set_and_get_treasury_wallet() {
        let (env, _admin) = setup();
        let wallet = Address::generate(&env);

        assert_eq!(get_treasury_wallet(&env), None);

        let result = set_treasury_wallet(&env, &wallet);
        assert!(result.is_ok());
        assert_eq!(get_treasury_wallet(&env), Some(wallet));
    }

    #[test]
    fn test_set_treasury_wallet_rejects_self_address() {
        let (env, _admin) = setup();
        let contract_id = env.current_contract_address();

        let result = set_treasury_wallet(&env, &contract_id);
        assert_eq!(result, Err(Error::InvalidAddress));
        assert_eq!(get_treasury_wallet(&env), None);
    }

    #[test]
    fn test_set_treasury_wallet_rejects_blacklisted_address() {
        let (env, _admin) = setup();
        let wallet = Address::generate(&env);
        crate::config_validator::blacklist_address(&env, &wallet);

        let result = set_treasury_wallet(&env, &wallet);
        assert_eq!(result, Err(Error::InvalidAddress));
        assert_eq!(get_treasury_wallet(&env), None);
    }

    #[test]
    fn test_set_treasury_wallet_requires_admin_auth() {
        let env = Env::default();
        let admin = Address::generate(&env);
        crate::config_guard::set_config_admin(&env, &admin);
        let wallet = Address::generate(&env);

        // No auths mocked: admin authorization must fail.
        let result = set_treasury_wallet(&env, &wallet);
        assert!(result.is_err());
        assert_eq!(get_treasury_wallet(&env), None);
    }
}