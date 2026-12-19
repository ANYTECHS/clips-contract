//! Collection supply storage.
//!
//! Tracks the number of NFTs minted per collection.
//!
//! # Storage
//! Key: [`DataKey::CollectionSupply(u32)`] (persistent storage).

use soroban_sdk::Env;

use crate::types::{DataKey, Error};

/// Increment the minted supply counter for the given collection by one.
///
/// # Errors
/// Returns [`Error::SupplyOverflow`] when the counter would exceed `u32::MAX`.
pub fn increment_collection_supply(env: &Env, collection_id: u32) -> Result<u32, Error> {
    let current = get_collection_supply(env, collection_id);
    let next = current.checked_add(1).ok_or(Error::SupplyOverflow)?;
    env.storage()
        .persistent()
        .set(&DataKey::CollectionSupply(collection_id), &next);
    Ok(next)
}

/// Return the current minted supply for a collection (defaults to `0`).
pub fn get_collection_supply(env: &Env, collection_id: u32) -> u32 {
    env.storage()
        .persistent()
        .get(&DataKey::CollectionSupply(collection_id))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AtomicMintContract;
    use soroban_sdk::Env;

    #[test]
    fn get_collection_supply_defaults_to_zero() {
        let env = Env::default();
        let contract_id = env.register(AtomicMintContract, ());
        env.as_contract(&contract_id, || f(&env))
    }

    #[test]
    fn increment_collection_supply_increases_by_one() {
        let env = Env::default();
        let collection_id = 1;
        increment_collection_supply(&env, collection_id).unwrap();
        assert_eq!(get_collection_supply(&env, collection_id), 1);
        increment_collection_supply(&env, collection_id).unwrap();
        assert_eq!(get_collection_supply(&env, collection_id), 2);
    }

    #[test]
    fn different_collections_have_separate_supplies() {
        let env = Env::default();
        let collection_1 = 1;
        let collection_2 = 2;
        increment_collection_supply(&env, collection_1).unwrap();
        increment_collection_supply(&env, collection_1).unwrap();
        assert_eq!(get_collection_supply(&env, collection_1), 2);
        assert_eq!(get_collection_supply(&env, collection_2), 0);
        increment_collection_supply(&env, collection_2).unwrap();
        assert_eq!(get_collection_supply(&env, collection_2), 1);
    }

    #[test]
    fn increment_collection_supply_overflows_safely() {
        let env = Env::default();
        env.storage()
            .persistent()
            .set(&DataKey::CollectionSupply(1), &u32::MAX);

        assert_eq!(
            increment_collection_supply(&env, 1),
            Err(Error::SupplyOverflow)
        );
        assert_eq!(get_collection_supply(&env, 1), u32::MAX);
    }
}
