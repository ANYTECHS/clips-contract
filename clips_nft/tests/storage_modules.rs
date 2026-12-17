#![cfg(test)]

use clips_nft::{storage::keys::StorageKey, AtomicMintContract};
use soroban_sdk::Env;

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