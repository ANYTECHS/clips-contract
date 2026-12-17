#![cfg(test)]

use clips_nft::{storage::keys::StorageKey, AtomicMintContract};
use soroban_sdk::{testutils::Address as _, Address, Env};

#[test]
fn instance_storage_supports_read_write_update_and_delete() {
    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        let key = StorageKey::NextTokenId;
        let storage = env.storage().instance();

        assert!(!storage.has(&key));

        storage.set(&key, &1u32);
        assert_eq!(storage.get::<_, u32>(&key), Some(1));

        storage.set(&key, &2u32);
        assert_eq!(storage.get::<_, u32>(&key), Some(2));

        storage.remove(&key);
        assert!(!storage.has(&key));
        assert_eq!(storage.get::<_, u32>(&key), None);
    });
}

#[test]
fn instance_storage_handles_multiple_keys_independently() {
    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        let storage = env.storage().instance();
        let key_a = StorageKey::NextTokenId;
        let key_b = StorageKey::Admin;

        assert!(!storage.has(&key_a));
        assert!(!storage.has(&key_b));

        storage.set(&key_a, &10u32);
        storage.set(&key_b, &20u32);

        assert_eq!(storage.get::<_, u32>(&key_a), Some(10));
        assert_eq!(storage.get::<_, u32>(&key_b), Some(20));

        // Updating one key does not affect the other.
        storage.set(&key_a, &11u32);
        assert_eq!(storage.get::<_, u32>(&key_a), Some(11));
        assert_eq!(storage.get::<_, u32>(&key_b), Some(20));

        // Removing one key leaves the other intact.
        storage.remove(&key_a);
        assert!(!storage.has(&key_a));
        assert_eq!(storage.get::<_, u32>(&key_a), None);
        assert!(storage.has(&key_b));
        assert_eq!(storage.get::<_, u32>(&key_b), Some(20));
    });
}

#[test]
fn instance_storage_remove_then_get_returns_none() {
    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        let storage = env.storage().instance();
        let key = StorageKey::NextTokenId;

        storage.set(&key, &42u32);
        assert_eq!(storage.get::<_, u32>(&key), Some(42));

        storage.remove(&key);
        assert_eq!(storage.get::<_, u32>(&key), None);

        // Removing a missing key is a no-op and does not panic.
        storage.remove(&key);
        assert_eq!(storage.get::<_, u32>(&key), None);

        // Re-setting after removal works.
        storage.set(&key, &7u32);
        assert_eq!(storage.get::<_, u32>(&key), Some(7));
    });
}

#[test]
fn instance_storage_overwrite_semantics() {
    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        let storage = env.storage().instance();
        let key = StorageKey::NextTokenId;

        storage.set(&key, &1u32);
        storage.set(&key, &2u32);
        storage.set(&key, &3u32);

        assert_eq!(storage.get::<_, u32>(&key), Some(3));
        assert!(storage.has(&key));
    });
}

#[test]
fn persistent_storage_supports_read_write_update_and_delete() {
    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        let key = StorageKey::NextTokenId;
        let storage = env.storage().persistent();

        assert!(!storage.has(&key));

        storage.set(&key, &1u32);
        assert_eq!(storage.get::<_, u32>(&key), Some(1));

        storage.set(&key, &2u32);
        assert_eq!(storage.get::<_, u32>(&key), Some(2));

        storage.remove(&key);
        assert!(!storage.has(&key));
        assert_eq!(storage.get::<_, u32>(&key), None);
    });
}

#[test]
fn persistent_storage_handles_multiple_keys_independently() {
    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        let storage = env.storage().persistent();
        let key_a = StorageKey::NextTokenId;
        let key_b = StorageKey::Admin;

        storage.set(&key_a, &100u32);
        storage.set(&key_b, &200u32);

        assert_eq!(storage.get::<_, u32>(&key_a), Some(100));
        assert_eq!(storage.get::<_, u32>(&key_b), Some(200));

        storage.remove(&key_b);
        assert!(!storage.has(&key_b));
        assert_eq!(storage.get::<_, u32>(&key_b), None);
        assert_eq!(storage.get::<_, u32>(&key_a), Some(100));
    });
}

#[test]
fn persistent_storage_remove_then_get_returns_none() {
    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        let storage = env.storage().persistent();
        let key = StorageKey::NextTokenId;

        storage.set(&key, &9u32);
        storage.remove(&key);
        assert_eq!(storage.get::<_, u32>(&key), None);

        // Removing a missing key is a no-op.
        storage.remove(&key);
        assert_eq!(storage.get::<_, u32>(&key), None);

        // Re-setting after removal works.
        storage.set(&key, &5u32);
        assert_eq!(storage.get::<_, u32>(&key), Some(5));
    });
}

#[test]
fn persistent_storage_overwrite_semantics() {
    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        let storage = env.storage().persistent();
        let key = StorageKey::NextTokenId;

        storage.set(&key, &1u32);
        storage.set(&key, &2u32);
        storage.set(&key, &3u32);

        assert_eq!(storage.get::<_, u32>(&key), Some(3));
        assert!(storage.has(&key));
    });
}

#[test]
fn missing_key_get_returns_none_for_both_storages() {
    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        let key = StorageKey::NextTokenId;

        assert_eq!(env.storage().instance().get::<_, u32>(&key), None);
        assert_eq!(env.storage().persistent().get::<_, u32>(&key), None);
        assert!(!env.storage().instance().has(&key));
        assert!(!env.storage().persistent().has(&key));
    });
}

#[test]
fn storage_isolates_instance_and_persistent_namespaces() {
    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        let key = StorageKey::NextTokenId;

        env.storage().instance().set(&key, &1u32);
        env.storage().persistent().set(&key, &2u32);

        assert_eq!(env.storage().instance().get::<_, u32>(&key), Some(1));
        assert_eq!(env.storage().persistent().get::<_, u32>(&key), Some(2));

        env.storage().instance().remove(&key);
        assert_eq!(env.storage().instance().get::<_, u32>(&key), None);
        assert_eq!(env.storage().persistent().get::<_, u32>(&key), Some(2));
    });
}

#[test]
fn storage_supports_address_values() {
    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);
    let owner = Address::generate(&env);
    let new_owner = Address::generate(&env);

    env.as_contract(&contract_id, || {
        let key = StorageKey::Admin;

        env.storage().instance().set(&key, &owner);
        assert_eq!(env.storage().instance().get::<_, Address>(&key), Some(owner.clone()));

        // Overwrite with a new address.
        env.storage().instance().set(&key, &new_owner);
        assert_eq!(
            env.storage().instance().get::<_, Address>(&key),
            Some(new_owner.clone())
        );

        env.storage().instance().remove(&key);
        assert_eq!(env.storage().instance().get::<_, Address>(&key), None);
    });
}

#[test]
fn storage_supports_boolean_values() {
    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        let key = StorageKey::NextTokenId;

        env.storage().persistent().set(&key, &false);
        assert_eq!(env.storage().persistent().get::<_, bool>(&key), Some(false));

        env.storage().persistent().set(&key, &true);
        assert_eq!(env.storage().persistent().get::<_, bool>(&key), Some(true));

        env.storage().persistent().remove(&key);
        assert_eq!(env.storage().persistent().get::<_, bool>(&key), None);
    });
}

#[test]
#[should_panic]
fn reading_key_with_wrong_type_panics() {
    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        let key = StorageKey::NextTokenId;

        // Store a u32, then attempt to read it as an Address (corrupted/mismatched type).
        env.storage().instance().set(&key, &1u32);
        let _ = env.storage().instance().get::<_, Address>(&key);
    });
}

#[test]
#[should_panic]
fn reading_persistent_key_with_wrong_type_panics() {
    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        let key = StorageKey::NextTokenId;

        env.storage().persistent().set(&key, &1u32);
        let _ = env.storage().persistent().get::<_, Address>(&key);
    });
}

#[test]
fn storage_has_reflects_presence_after_operations() {
    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        let key = StorageKey::NextTokenId;

        assert!(!env.storage().instance().has(&key));
        env.storage().instance().set(&key, &1u32);
        assert!(env.storage().instance().has(&key));
        env.storage().instance().remove(&key);
        assert!(!env.storage().instance().has(&key));

        assert!(!env.storage().persistent().has(&key));
        env.storage().persistent().set(&key, &1u32);
        assert!(env.storage().persistent().has(&key));
        env.storage().persistent().remove(&key);
        assert!(!env.storage().persistent().has(&key));
    });
}