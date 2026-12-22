//! Contract owner storage (issue #1467).
//!
//! Stores and retrieves the contract owner address during initialization.
//!
//! # Storage
//! Key: `DataKey::ContractOwner` (instance storage)

use soroban_sdk::{Address, Env};

use crate::types::DataKey;

/// Persist the contract owner address.
pub fn set_contract_owner(env: &Env, owner: &Address) {
    env.storage().instance().set(&DataKey::ContractOwner, owner);
}

/// Return the contract owner address, if one has been stored.
pub fn get_contract_owner(env: &Env) -> Option<Address> {
    env.storage().instance().get(&DataKey::ContractOwner)
}

/// Return `true` when a contract owner has been stored.
pub fn has_contract_owner(env: &Env) -> bool {
    env.storage().instance().has(&DataKey::ContractOwner)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AtomicMintContract;
    use soroban_sdk::{testutils::Address as _, Env};

    fn with_contract<F, R>(f: F) -> R
    where
        F: FnOnce(&Env) -> R,
    {
        let env = Env::default();
        let contract_id = env.register(AtomicMintContract, ());
        env.as_contract(&contract_id, || f(&env))
    }

    #[test]
    fn stores_contract_owner() {
        with_contract(|env| {
            let owner = Address::generate(env);
            set_contract_owner(env, &owner);
            assert_eq!(get_contract_owner(env), Some(owner));
            assert!(has_contract_owner(env));
        });
    }

    #[test]
    fn returns_none_before_initialization() {
        with_contract(|env| {
            assert_eq!(get_contract_owner(env), None);
            assert!(!has_contract_owner(env));
        });
    }

    #[test]
    fn overwrites_previous_owner() {
        with_contract(|env| {
            let first = Address::generate(env);
            let second = Address::generate(env);
            set_contract_owner(env, &first);
            set_contract_owner(env, &second);
            assert_eq!(get_contract_owner(env), Some(second));
        });
    }
}
