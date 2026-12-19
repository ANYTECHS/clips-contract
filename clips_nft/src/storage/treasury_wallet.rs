use soroban_sdk::{Address, Env};

use crate::storage::{StorageKey, Error};

/// Persists the treasury wallet address in instance storage.
pub fn save_treasury_wallet(env: &Env, wallet: &Address) {
    env.storage()
        .instance()
        .set(&StorageKey::TreasuryWallet, wallet);
}

/// Retrieves the treasury wallet address from instance storage.
///
/// Returns `Error::NotInitialized` if no treasury wallet has been saved.
pub fn get_treasury_wallet(env: &Env) -> Result<Address, Error> {
    env.storage()
        .instance()
        .get(&StorageKey::TreasuryWallet)
        .ok_or(Error::NotInitialized)
}

/// Updates the treasury wallet address, requiring an existing wallet.
///
/// Returns `Error::NotInitialized` if no treasury wallet has been saved.
pub fn update_treasury_wallet(env: &Env, wallet: &Address) -> Result<(), Error> {
    if !env
        .storage()
        .instance()
        .has(&StorageKey::TreasuryWallet)
    {
        return Err(Error::NotInitialized);
    }

    env.storage()
        .instance()
        .set(&StorageKey::TreasuryWallet, wallet);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::testutils::Address as _;

    #[test]
    fn test_save_and_get_treasury_wallet() {
        let env = Env::default();
        let wallet = Address::generate(&env);

        save_treasury_wallet(&env, &wallet);

        let retrieved = get_treasury_wallet(&env).unwrap();
        assert_eq!(retrieved, wallet);
    }

    #[test]
    fn test_update_treasury_wallet() {
        let env = Env::default();
        let wallet = Address::generate(&env);
        let new_wallet = Address::generate(&env);

        save_treasury_wallet(&env, &wallet);
        update_treasury_wallet(&env, &new_wallet).unwrap();

        let retrieved = get_treasury_wallet(&env).unwrap();
        assert_eq!(retrieved, new_wallet);
    }

    #[test]
    fn test_get_treasury_wallet_not_initialized() {
        let env = Env::default();

        let result = get_treasury_wallet(&env);
        assert_eq!(result, Err(Error::NotInitialized));
    }

    #[test]
    fn test_update_treasury_wallet_not_initialized() {
        let env = Env::default();
        let wallet = Address::generate(&env);

        let result = update_treasury_wallet(&env, &wallet);
        assert_eq!(result, Err(Error::NotInitialized));
    }
}