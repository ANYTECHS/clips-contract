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
fn storage_constants_are_accessible_and_consistent() {
    use clips_nft::storage::constants::*;

    // Key prefixes must be non-empty and distinct.
    assert!(!KEY_PREFIX_TOKEN.is_empty());
    assert!(!KEY_PREFIX_COLLECTION.is_empty());
    assert!(!KEY_PREFIX_METADATA.is_empty());
    assert_ne!(KEY_PREFIX_TOKEN, KEY_PREFIX_COLLECTION);
    assert_ne!(KEY_PREFIX_TOKEN, KEY_PREFIX_METADATA);
    assert_ne!(KEY_PREFIX_COLLECTION, KEY_PREFIX_METADATA);

    // Limits must be positive and internally consistent.
    assert!(MAX_BATCH_SIZE > 0);
    assert!(MAX_METADATA_SIZE > 0);
    assert!(MAX_NAME_LENGTH > 0);
    assert!(MAX_SYMBOL_LENGTH > 0);
    assert!(MAX_NAME_LENGTH <= MAX_METADATA_SIZE);
    assert!(MAX_SYMBOL_LENGTH <= MAX_METADATA_SIZE);

    // Defaults must be within the configured limits.
    assert!(DEFAULT_BATCH_SIZE > 0);
    assert!(DEFAULT_BATCH_SIZE <= MAX_BATCH_SIZE);
    assert!(DEFAULT_ROYALTY_BPS <= MAX_ROYALTY_BPS);
    assert!(MAX_ROYALTY_BPS <= 10_000);
}

#[test]
fn storage_serializer_round_trips_contract_structs() {
    use clips_nft::storage::serializer::{deserialize, serialize};
    use clips_nft::types::{CollectionInfo, TokenMetadata};
    use soroban_sdk::{String, Vec};

    let env = Env::default();

    let metadata = TokenMetadata {
        name: String::from_str(&env, "Test Token"),
        symbol: String::from_str(&env, "TST"),
        description: String::from_str(&env, "A test token"),
        image: String::from_str(&env, "ipfs://image"),
        attributes: Vec::new(&env),
    };

    let encoded = serialize(&env, &metadata);
    let decoded: TokenMetadata = deserialize(&env, &encoded);
    assert_eq!(decoded, metadata);

    let collection = CollectionInfo {
        name: String::from_str(&env, "Test Collection"),
        symbol: String::from_str(&env, "TC"),
        description: String::from_str(&env, "A test collection"),
        image: String::from_str(&env, "ipfs://collection"),
        max_supply: 1_000,
        royalty_bps: 500,
    };

    let encoded = serialize(&env, &collection);
    let decoded: CollectionInfo = deserialize(&env, &encoded);
    assert_eq!(decoded, collection);
}

#[test]
fn storage_serializer_round_trips_primitive_values() {
    use clips_nft::storage::serializer::{deserialize, serialize};
    use soroban_sdk::{Address, String};

    let env = Env::default();

    let value = 42u32;
    let encoded = serialize(&env, &value);
    assert_eq!(deserialize::<u32>(&env, &encoded), value);

    let value = 1_234_567_890u128;
    let encoded = serialize(&env, &value);
    assert_eq!(deserialize::<u128>(&env, &encoded), value);

    let value = true;
    let encoded = serialize(&env, &value);
    assert_eq!(deserialize::<bool>(&env, &encoded), value);

    let value = String::from_str(&env, "hello");
    let encoded = serialize(&env, &value);
    assert_eq!(deserialize::<String>(&env, &encoded), value);

    let value = Address::generate(&env);
    let encoded = serialize(&env, &value);
    assert_eq!(deserialize::<Address>(&env, &encoded), value);
}

#[test]
fn storage_serializer_handles_empty_and_invalid_input() {
    use clips_nft::storage::serializer::{deserialize, serialize, SerializerError};
    use soroban_sdk::{Bytes, String};

    let env = Env::default();

    // Serializing an empty string still round-trips.
    let empty = String::from_str(&env, "");
    let encoded = serialize(&env, &empty);
    assert_eq!(deserialize::<String>(&env, &encoded), empty);

    // Deserializing empty bytes fails with an error rather than panicking.
    let empty_bytes = Bytes::new(&env);
    let result = deserialize::<u32>(&env, &empty_bytes);
    assert!(result.is_err());

    // Deserializing malformed bytes fails with an error.
    let mut malformed = Bytes::new(&env);
    malformed.push_back(0xFF);
    malformed.push_back(0xFF);
    malformed.push_back(0xFF);
    let result = deserialize::<u32>(&env, &malformed);
    assert!(result.is_err());

    // Deserializing bytes of the wrong type fails with an error.
    let encoded_string = serialize(&env, &String::from_str(&env, "not a number"));
    let result = deserialize::<u32>(&env, &encoded_string);
    assert!(result.is_err());

    // Error type is exposed and comparable.
    let err = SerializerError::InvalidData;
    assert_eq!(err, SerializerError::InvalidData);
}

#[test]
fn storage_keys_are_unique() {
    use soroban_sdk::Vec;

    let env = Env::default();
    let keys: Vec<StorageKey> = Vec::from_array(
        &env,
        [
            StorageKey::NextTokenId,
            StorageKey::Admin,
            StorageKey::Config,
            StorageKey::Owner,
            StorageKey::TreasuryWallet,
        ],
    );

    for i in 0..keys.len() {
        for j in (i + 1)..keys.len() {
            assert_ne!(keys.get(i).unwrap(), keys.get(j).unwrap());
        }
    }
}

#[test]
fn config_storage_set_get_round_trip() {
    use clips_nft::storage::config::{get_config, set_config, Config};

    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        let config = Config {
            max_batch_size: 50,
            max_metadata_size: 1024,
            default_royalty_bps: 500,
        };

        set_config(&env, &config);
        let stored = get_config(&env).unwrap();
        assert_eq!(stored, config);

        let updated = Config {
            max_batch_size: 100,
            max_metadata_size: 2048,
            default_royalty_bps: 250,
        };
        set_config(&env, &updated);
        assert_eq!(get_config(&env).unwrap(), updated);
    });
}

#[test]
fn config_storage_missing_returns_error() {
    use clips_nft::storage::config::get_config;

    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        assert!(get_config(&env).is_err());
    });
}

#[test]
fn owner_storage_save_read_update() {
    use clips_nft::storage::owner::{get_owner, set_owner};

    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);
    let owner = Address::generate(&env);
    let new_owner = Address::generate(&env);

    env.as_contract(&contract_id, || {
        set_owner(&env, &owner);
        assert_eq!(get_owner(&env).unwrap(), owner);

        set_owner(&env, &new_owner);
        assert_eq!(get_owner(&env).unwrap(), new_owner);
    });
}

#[test]
fn owner_storage_missing_returns_error() {
    use clips_nft::storage::owner::get_owner;

    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        assert!(get_owner(&env).is_err());
    });
}

#[test]
fn treasury_wallet_storage_save_retrieve_update() {
    use clips_nft::storage::treasury::{get_treasury_wallet, set_treasury_wallet};

    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);
    let wallet = Address::generate(&env);
    let new_wallet = Address::generate(&env);

    env.as_contract(&contract_id, || {
        set_treasury_wallet(&env, &wallet);
        assert_eq!(get_treasury_wallet(&env).unwrap(), wallet);

        set_treasury_wallet(&env, &new_wallet);
        assert_eq!(get_treasury_wallet(&env).unwrap(), new_wallet);
    });
}

#[test]
fn treasury_wallet_storage_missing_returns_error() {
    use clips_nft::storage::treasury::get_treasury_wallet;

    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        assert!(get_treasury_wallet(&env).is_err());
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

#[test]
fn storage_facade_round_trips_u32_in_instance_storage() {
    use clips_nft::storage::{get, has, remove, set};

    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        let key = StorageKey::NextTokenId;

        assert!(!has(&env, &key));
        assert!(get::<u32>(&env, &key).is_err());

        set(&env, &key, &42u32);
        assert!(has(&env, &key));
        assert_eq!(get::<u32>(&env, &key).unwrap(), 42);

        set(&env, &key, &43u32);
        assert_eq!(get::<u32>(&env, &key).unwrap(), 43);

        remove(&env, &key);
        assert!(!has(&env, &key));
        assert!(get::<u32>(&env, &key).is_err());
    });
}

#[test]
fn storage_facade_round_trips_address_in_instance_storage() {
    use clips_nft::storage::{get, has, remove, set};

    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);
    let owner = Address::generate(&env);

    env.as_contract(&contract_id, || {
        let key = StorageKey::Admin;

        assert!(!has(&env, &key));
        set(&env, &key, &owner);
        assert!(has(&env, &key));
        assert_eq!(get::<Address>(&env, &key).unwrap(), owner);

        remove(&env, &key);
        assert!(!has(&env, &key));
        assert!(get::<Address>(&env, &key).is_err());
    });
}

#[test]
fn storage_facade_round_trips_bool_in_instance_storage() {
    use clips_nft::storage::{get, has, remove, set};

    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        let key = StorageKey::NextTokenId;

        set(&env, &key, &false);
        assert!(has(&env, &key));
        assert!(!get::<bool>(&env, &key).unwrap());

        set(&env, &key, &true);
        assert!(get::<bool>(&env, &key).unwrap());

        remove(&env, &key);
        assert!(!has(&env, &key));
        assert!(get::<bool>(&env, &key).is_err());
    });
}

#[test]
fn storage_facade_get_missing_key_returns_storage_not_found() {
    use clips_nft::storage::{get, StorageError};

    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        let key = StorageKey::NextTokenId;

        let result = get::<u32>(&env, &key);
        assert_eq!(result, Err(StorageError::StorageNotFound));

        let result = get::<Address>(&env, &key);
        assert_eq!(result, Err(StorageError::StorageNotFound));
    });
}

#[test]
fn storage_facade_has_reflects_presence_after_set_and_remove() {
    use clips_nft::storage::{has, remove, set};

    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        let key = StorageKey::NextTokenId;

        assert!(!has(&env, &key));
        set(&env, &key, &1u32);
        assert!(has(&env, &key));
        remove(&env, &key);
        assert!(!has(&env, &key));
        // Removing a missing key is a no-op.
        remove(&env, &key);
        assert!(!has(&env, &key));
    });
}

#[test]
fn storage_owner_module_saves_and_gets_owner() {
    use clips_nft::storage::owner::{get_owner, save_owner};

    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);
    let owner = Address::generate(&env);
    let new_owner = Address::generate(&env);

    env.as_contract(&contract_id, || {
        assert!(get_owner(&env).is_err());

        save_owner(&env, &owner);
        assert_eq!(get_owner(&env).unwrap(), owner);

        save_owner(&env, &new_owner);
        assert_eq!(get_owner(&env).unwrap(), new_owner);
    });
}

#[test]
fn storage_administrator_module_adds_and_checks_admins() {
    use clips_nft::storage::administrator::{add_admin, is_admin};

    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);
    let admin = Address::generate(&env);
    let other = Address::generate(&env);

    env.as_contract(&contract_id, || {
        assert!(!is_admin(&env, &admin));

        add_admin(&env, &admin);
        assert!(is_admin(&env, &admin));
        assert!(!is_admin(&env, &other));
    });
}

#[test]
fn storage_config_module_sets_and_gets_config() {
    use clips_nft::storage::config::{get_config, set_config};

    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);

    env.as_contract(&contract_id, || {
        assert!(get_config(&env).is_err());

        set_config(&env, &1_000u32);
        assert_eq!(get_config(&env).unwrap(), 1_000u32);

        set_config(&env, &2_000u32);
        assert_eq!(get_config(&env).unwrap(), 2_000u32);
    });
}

#[test]
fn storage_feature_modules_are_accessible_via_storage_root() {
    // Ensure the feature modules are re-exported from the storage root.
    use clips_nft::storage::{administrator, config, owner};

    let env = Env::default();
    let contract_id = env.register_contract(None, AtomicMintContract);
    let owner_addr = Address::generate(&env);
    let admin_addr = Address::generate(&env);

    env.as_contract(&contract_id, || {
        owner::save_owner(&env, &owner_addr);
        assert_eq!(owner::get_owner(&env).unwrap(), owner_addr);

        administrator::add_admin(&env, &admin_addr);
        assert!(administrator::is_admin(&env, &admin_addr));

        config::set_config(&env, &500u32);
        assert_eq!(config::get_config(&env).unwrap(), 500u32);
    });
}