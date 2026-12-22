//! Metadata storage operations.
//!
//! This module handles the persistence and retrieval of NFT metadata
//! in Soroban's storage layer.

use soroban_sdk::{Address, Env, String};

use crate::errors::Error;
use crate::types::{
    CollectionMetadata, CreatorMetadata, DataKey, RoyaltyMetadata, TokenId, MAX_ROYALTY_BPS,
};

/// Persist the metadata URI for a token.
///
/// # Arguments
/// * `env` - The Soroban environment
/// * `token_id` - The token ID to store metadata for
/// * `uri` - The metadata URI to persist
///
/// # Storage
/// Uses persistent storage with key `DataKey::Metadata(token_id)`
/// Also maintains a metadata index at `DataKey::MetadataIndex(uri)` to prevent duplicates
///
/// # Example
/// ```rust,ignore
/// save_metadata(&env, 1, &String::from_str(&env, "ipfs://QmHash"));
/// ```
pub fn save_metadata(env: &Env, token_id: TokenId, uri: &String) {
    env.storage()
        .persistent()
        .set(&DataKey::Metadata(token_id), uri);
    // Maintain metadata index to prevent duplicate metadata URIs
    env.storage()
        .persistent()
        .set(&DataKey::MetadataIndex(uri.clone()), &token_id);
}

/// Validate a complete token metadata object before persisting its URI.
///
/// Unlike the legacy URI-only helper, this entry point checks every optional
/// field and attribute before writing anything to storage.
pub fn save_validated_metadata(
    env: &Env,
    token_id: TokenId,
    metadata: &crate::metadata::types::TokenMetadata,
) -> Result<(), Error> {
    crate::metadata::validation::validate_metadata(env, metadata)?;
    save_metadata(env, token_id, &metadata.metadata_uri);
    Ok(())
}

/// Load the metadata URI for a token.
///
/// # Arguments
/// * `env` - The Soroban environment
/// * `token_id` - The token ID to retrieve metadata for
///
/// # Returns
/// - `Ok(String)` - The metadata URI if found
/// - `Err(Error::TokenNotFound)` - If no metadata exists for the token
///
/// # Example
/// ```rust,ignore
/// let uri = get_metadata(&env, 1)?;
/// ```
pub fn get_metadata(env: &Env, token_id: TokenId) -> Result<String, Error> {
    env.storage()
        .persistent()
        .get(&DataKey::Metadata(token_id))
        .ok_or(Error::TokenNotFound)
}

/// Update the metadata URI for an existing token.
///
/// # Arguments
/// * `env` - The Soroban environment
/// * `token_id` - The token ID to update metadata for
/// * `uri` - The new metadata URI
///
/// # Returns
/// - `Ok(())` - If the update was successful
/// - `Err(Error::TokenNotFound)` - If no metadata exists for the token
///
/// # Example
/// ```rust,ignore
/// update_metadata(&env, 1, &String::from_str(&env, "ipfs://QmNewHash"))?;
/// ```
///
/// # Note
/// This function checks if metadata exists before updating to prevent
/// accidentally creating metadata for non-existent tokens.
/// Also updates the metadata index to maintain uniqueness constraint.
pub fn update_metadata(env: &Env, token_id: TokenId, uri: &String) -> Result<(), Error> {
    if !env.storage().persistent().has(&DataKey::Metadata(token_id)) {
        return Err(Error::TokenNotFound);
    }
    // Get old URI to remove from index
    let old_uri = env
        .storage()
        .persistent()
        .get::<DataKey, String>(&DataKey::Metadata(token_id))
        .ok_or(Error::TokenNotFound)?;
    // Remove old index entry
    env.storage()
        .persistent()
        .remove(&DataKey::MetadataIndex(old_uri));
    // Set new metadata and update index
    env.storage()
        .persistent()
        .set(&DataKey::Metadata(token_id), uri);
    env.storage()
        .persistent()
        .set(&DataKey::MetadataIndex(uri.clone()), &token_id);
    Ok(())
}

/// Check if metadata exists for a token.
///
/// # Arguments
/// * `env` - The Soroban environment
/// * `token_id` - The token ID to check
///
/// # Returns
/// `true` if metadata exists, `false` otherwise
///
/// # Example
/// ```rust,ignore
/// if metadata_exists(&env, 1) {
///     // Token has metadata
/// }
/// ```
pub fn metadata_exists(env: &Env, token_id: TokenId) -> bool {
    env.storage().persistent().has(&DataKey::Metadata(token_id))
}

/// Remove metadata for a token (used during burn operations).
///
/// # Arguments
/// * `env` - The Soroban environment
/// * `token_id` - The token ID to remove metadata for
///
/// # Example
/// ```rust,ignore
/// remove_metadata(&env, 1);
/// ```
///
/// # Note
/// This is typically called as part of the token burn process.
/// Also removes the metadata index entry to maintain consistency.
pub fn remove_metadata(env: &Env, token_id: TokenId) {
    // Get URI before removing to clean up index
    if let Some(uri) = env
        .storage()
        .persistent()
        .get::<DataKey, String>(&DataKey::Metadata(token_id))
    {
        env.storage()
            .persistent()
            .remove(&DataKey::MetadataIndex(uri));
    }
    env.storage()
        .persistent()
        .remove(&DataKey::Metadata(token_id));
}

/// Persist creator metadata for a token.
///
/// # Arguments
/// * `env` - The Soroban environment
/// * `token_id` - The token ID to store creator metadata for
/// * `creator` - The creator metadata to persist
pub fn save_creator_metadata(env: &Env, token_id: TokenId, creator: &CreatorMetadata) {
    env.storage()
        .persistent()
        .set(&DataKey::CreatorMetadata(token_id), creator);
}

/// Load creator metadata for a token.
///
/// # Returns
/// - `Ok(CreatorMetadata)` - The creator metadata if found
/// - `Err(Error::TokenNotFound)` - If no creator metadata exists for the token
pub fn get_creator_metadata(env: &Env, token_id: TokenId) -> Result<CreatorMetadata, Error> {
    env.storage()
        .persistent()
        .get(&DataKey::CreatorMetadata(token_id))
        .ok_or(Error::TokenNotFound)
}

/// Update creator metadata for an existing token.
///
/// # Returns
/// - `Ok(())` - If the update was successful
/// - `Err(Error::TokenNotFound)` - If no creator metadata exists for the token
pub fn update_creator_metadata(
    env: &Env,
    token_id: TokenId,
    creator: &CreatorMetadata,
) -> Result<(), Error> {
    if !env
        .storage()
        .persistent()
        .has(&DataKey::CreatorMetadata(token_id))
    {
        return Err(Error::TokenNotFound);
    }
    env.storage()
        .persistent()
        .set(&DataKey::CreatorMetadata(token_id), creator);
    Ok(())
}

/// Remove creator metadata for a token (used during burn operations).
pub fn remove_creator_metadata(env: &Env, token_id: TokenId) {
    env.storage()
        .persistent()
        .remove(&DataKey::CreatorMetadata(token_id));
}

/// Persist royalty metadata for a token after validating it.
///
/// # Validation
/// The royalty percentage must not exceed `MAX_ROYALTY_BPS` (100%).
///
/// # Returns
/// - `Ok(())` - If the royalty metadata was valid and persisted
/// - `Err(Error::InvalidRoyalty)` - If the royalty percentage is out of range
pub fn save_royalty_metadata(
    env: &Env,
    token_id: TokenId,
    royalty: &RoyaltyMetadata,
) -> Result<(), Error> {
    validate_royalty(royalty)?;
    env.storage()
        .persistent()
        .set(&DataKey::RoyaltyMetadata(token_id), royalty);
    Ok(())
}

/// Load royalty metadata for a token.
///
/// # Returns
/// - `Ok(RoyaltyMetadata)` - The royalty metadata if found
/// - `Err(Error::TokenNotFound)` - If no royalty metadata exists for the token
pub fn get_royalty_metadata(env: &Env, token_id: TokenId) -> Result<RoyaltyMetadata, Error> {
    env.storage()
        .persistent()
        .get(&DataKey::RoyaltyMetadata(token_id))
        .ok_or(Error::TokenNotFound)
}

/// Update royalty metadata for an existing token after validating it.
///
/// # Returns
/// - `Ok(())` - If the update was successful
/// - `Err(Error::TokenNotFound)` - If no royalty metadata exists for the token
/// - `Err(Error::InvalidRoyalty)` - If the royalty percentage is out of range
pub fn update_royalty_metadata(
    env: &Env,
    token_id: TokenId,
    royalty: &RoyaltyMetadata,
) -> Result<(), Error> {
    if !env
        .storage()
        .persistent()
        .has(&DataKey::RoyaltyMetadata(token_id))
    {
        return Err(Error::TokenNotFound);
    }
    validate_royalty(royalty)?;
    env.storage()
        .persistent()
        .set(&DataKey::RoyaltyMetadata(token_id), royalty);
    Ok(())
}

/// Remove royalty metadata for a token (used during burn operations).
pub fn remove_royalty_metadata(env: &Env, token_id: TokenId) {
    env.storage()
        .persistent()
        .remove(&DataKey::RoyaltyMetadata(token_id));
}

/// Validate royalty metadata.
///
/// Ensures the royalty percentage does not exceed `MAX_ROYALTY_BPS`.
pub fn validate_royalty(royalty: &RoyaltyMetadata) -> Result<(), Error> {
    if royalty.percentage > MAX_ROYALTY_BPS {
        return Err(Error::InvalidRoyalty);
    }
    Ok(())
}

/// Persist collection metadata.
pub fn save_collection_metadata(env: &Env, collection: &CollectionMetadata) {
    env.storage()
        .persistent()
        .set(&DataKey::CollectionMetadata, collection);
}

/// Load collection metadata.
///
/// # Returns
/// - `Ok(CollectionMetadata)` - The collection metadata if found
/// - `Err(Error::TokenNotFound)` - If no collection metadata exists
pub fn get_collection_metadata(env: &Env) -> Result<CollectionMetadata, Error> {
    env.storage()
        .persistent()
        .get(&DataKey::CollectionMetadata)
        .ok_or(Error::TokenNotFound)
}

/// Update collection metadata for an existing collection.
///
/// # Returns
/// - `Ok(())` - If the update was successful
/// - `Err(Error::TokenNotFound)` - If no collection metadata exists
pub fn update_collection_metadata(
    env: &Env,
    collection: &CollectionMetadata,
) -> Result<(), Error> {
    if !env.storage().persistent().has(&DataKey::CollectionMetadata) {
        return Err(Error::TokenNotFound);
    }
    env.storage()
        .persistent()
        .set(&DataKey::CollectionMetadata, collection);
    Ok(())
}

/// Remove collection metadata.
pub fn remove_collection_metadata(env: &Env) {
    env.storage().persistent().remove(&DataKey::CollectionMetadata);
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{Address, Env, String};

    // ========== save_metadata and get_metadata tests ==========
    #[ignore]
    #[test]
    fn test_save_and_get_metadata() {
        let env = Env::default();
        let token_id = 1u32;
        let uri = String::from_str(&env, "ipfs://QmTestHash");

        save_metadata(&env, token_id, &uri);
        let retrieved = get_metadata(&env, token_id);

        assert!(retrieved.is_ok());
        assert_eq!(retrieved.unwrap(), uri);
    }
    #[ignore]
    #[test]
    fn test_get_metadata_not_found() {
        let env = Env::default();
        let token_id = 999u32;

        let result = get_metadata(&env, token_id);
        assert_eq!(result, Err(Error::TokenNotFound));
    }
    #[ignore]
    #[test]
    fn test_save_metadata_overwrites_existing() {
        let env = Env::default();
        let token_id = 2u32;
        let uri1 = String::from_str(&env, "ipfs://QmFirstHash");
        let uri2 = String::from_str(&env, "ipfs://QmSecondHash");

        save_metadata(&env, token_id, &uri1);
        save_metadata(&env, token_id, &uri2);

        let retrieved = get_metadata(&env, token_id).unwrap();
        assert_eq!(retrieved, uri2);
    }

    // ========== metadata_exists tests ==========
    #[ignore]
    #[test]
    fn test_metadata_exists_true() {
        let env = Env::default();
        let token_id = 3u32;
        let uri = String::from_str(&env, "ipfs://QmHash");

        save_metadata(&env, token_id, &uri);
        assert!(metadata_exists(&env, token_id));
    }
    #[ignore]
    #[test]
    fn test_metadata_exists_false() {
        let env = Env::default();
        let token_id = 999u32;

        assert!(!metadata_exists(&env, token_id));
    }
    #[ignore]
    #[test]
    fn test_metadata_exists_after_removal() {
        let env = Env::default();
        let token_id = 4u32;
        let uri = String::from_str(&env, "ipfs://QmHash");

        save_metadata(&env, token_id, &uri);
        assert!(metadata_exists(&env, token_id));

        remove_metadata(&env, token_id);
        assert!(!metadata_exists(&env, token_id));
    }

    // ========== update_metadata tests ==========
    #[ignore]
    #[test]
    fn test_update_metadata_success() {
        let env = Env::default();
        let token_id = 5u32;
        let uri1 = String::from_str(&env, "ipfs://QmOldHash");
        let uri2 = String::from_str(&env, "ipfs://QmNewHash");

        save_metadata(&env, token_id, &uri1);
        let result = update_metadata(&env, token_id, &uri2);

        assert!(result.is_ok());

        let retrieved = get_metadata(&env, token_id).unwrap();
        assert_eq!(retrieved, uri2);
    }
    #[ignore]
    #[test]
    fn test_update_metadata_not_found_fails() {
        let env = Env::default();
        let token_id = 999u32;
        let uri = String::from_str(&env, "ipfs://QmHash");

        let result = update_metadata(&env, token_id, &uri);
        assert_eq!(result, Err(Error::TokenNotFound));
    }

    // ========== remove_metadata tests ==========
    #[ignore]
    #[test]
    fn test_remove_metadata_success() {
        let env = Env::default();
        let token_id = 6u32;
        let uri = String::from_str(&env, "ipfs://QmHash");

        save_metadata(&env, token_id, &uri);
        assert!(metadata_exists(&env, token_id));

        remove_metadata(&env, token_id);
        assert!(!metadata_exists(&env, token_id));
    }
    #[ignore]
    #[test]
    fn test_remove_metadata_not_exists() {
        let env = Env::default();
        let token_id = 999u32;

        // Should not panic when removing non-existent metadata
        remove_metadata(&env, token_id);
        assert!(!metadata_exists(&env, token_id));
    }
    #[ignore]
    #[test]
    fn test_remove_metadata_then_get_fails() {
        let env = Env::default();
        let token_id = 7u32;
        let uri = String::from_str(&env, "ipfs://QmHash");

        save_metadata(&env, token_id, &uri);
        remove_metadata(&env, token_id);

        let result = get_metadata(&env, token_id);
        assert_eq!(result, Err(Error::TokenNotFound));
    }

    // ========== Multiple tokens tests ==========
    #[ignore]
    #[test]
    fn test_multiple_tokens_independent_storage() {
        let env = Env::default();
        let uri1 = String::from_str(&env, "ipfs://QmToken1");
        let uri2 = String::from_str(&env, "ipfs://QmToken2");
        let uri3 = String::from_str(&env, "ipfs://QmToken3");

        save_metadata(&env, 1, &uri1);
        save_metadata(&env, 2, &uri2);
        save_metadata(&env, 3, &uri3);

        assert_eq!(get_metadata(&env, 1).unwrap(), uri1);
        assert_eq!(get_metadata(&env, 2).unwrap(), uri2);
        assert_eq!(get_metadata(&env, 3).unwrap(), uri3);
    }
    #[ignore]
    #[test]
    fn test_update_one_token_does_not_affect_others() {
        let env = Env::default();
        let uri1 = String::from_str(&env, "ipfs://QmToken1");
        let uri2 = String::from_str(&env, "ipfs://QmToken2");
        let uri2_new = String::from_str(&env, "ipfs://QmToken2Updated");

        save_metadata(&env, 1, &uri1);
        save_metadata(&env, 2, &uri2);

        update_metadata(&env, 2, &uri2_new).unwrap();

        assert_eq!(get_metadata(&env, 1).unwrap(), uri1);
        assert_eq!(get_metadata(&env, 2).unwrap(), uri2_new);
    }
    #[ignore]
    #[test]
    fn test_remove_one_token_does_not_affect_others() {
        let env = Env::default();
        let uri1 = String::from_str(&env, "ipfs://QmToken1");
        let uri2 = String::from_str(&env, "ipfs://QmToken2");

        save_metadata(&env, 1, &uri1);
        save_metadata(&env, 2, &uri2);

        remove_metadata(&env, 1);

        assert!(!metadata_exists(&env, 1));
        assert!(metadata_exists(&env, 2));
        assert_eq!(get_metadata(&env, 2).unwrap(), uri2);
    }

    // ========== Creator metadata tests ==========
    #[ignore]
    #[test]
    fn test_save_and_get_creator_metadata() {
        let env = Env::default();
        let token_id = 10u32;
        let creator = CreatorMetadata {
            address: Address::generate(&env),
            display_name: String::from_str(&env, "Artist"),
            verified: true,
        };

        save_creator_metadata(&env, token_id, &creator);
        let retrieved = get_creator_metadata(&env, token_id).unwrap();

        assert_eq!(retrieved.address, creator.address);
        assert_eq!(retrieved.display_name, creator.display_name);
        assert!(retrieved.verified);
    }
    #[ignore]
    #[test]
    fn test_get_creator_metadata_not_found() {
        let env = Env::default();
        let result = get_creator_metadata(&env, 999u32);
        assert_eq!(result, Err(Error::TokenNotFound));
    }
    #[ignore]
    #[test]
    fn test_update_creator_metadata_success() {
        let env = Env::default();
        let token_id = 11u32;
        let creator = CreatorMetadata {
            address: Address::generate(&env),
            display_name: String::from_str(&env, "Artist"),
            verified: false,
        };
        let updated = CreatorMetadata {
            address: Address::generate(&env),
            display_name: String::from_str(&env, "Verified Artist"),
            verified: true,
        };

        save_creator_metadata(&env, token_id, &creator);
        update_creator_metadata(&env, token_id, &updated).unwrap();

        let retrieved = get_creator_metadata(&env, token_id).unwrap();
        assert_eq!(retrieved.display_name, updated.display_name);
        assert!(retrieved.verified);
    }
    #[ignore]
    #[test]
    fn test_update_creator_metadata_not_found_fails() {
        let env = Env::default();
        let creator = CreatorMetadata {
            address: Address::generate(&env),
            display_name: String::from_str(&env, "Artist"),
            verified: false,
        };
        let result = update_creator_metadata(&env, 999u32, &creator);
        assert_eq!(result, Err(Error::TokenNotFound));
    }
    #[ignore]
    #[test]
    fn test_remove_creator_metadata() {
        let env = Env::default();
        let token_id = 12u32;
        let creator = CreatorMetadata {
            address: Address::generate(&env),
            display_name: String::from_str(&env, "Artist"),
            verified: true,
        };

        save_creator_metadata(&env, token_id, &creator);
        remove_creator_metadata(&env, token_id);

        assert_eq!(get_creator_metadata(&env, token_id), Err(Error::TokenNotFound));
    }

    // ========== Royalty metadata tests ==========
    #[ignore]
    #[test]
    fn test_save_and_get_royalty_metadata() {
        let env = Env::default();
        let token_id = 20u32;
        let royalty = RoyaltyMetadata {
            recipient: Address::generate(&env),
            percentage: 500,
        };

        save_royalty_metadata(&env, token_id, &royalty).unwrap();
        let retrieved = get_royalty_metadata(&env, token_id).unwrap();

        assert_eq!(retrieved.recipient, royalty.recipient);
        assert_eq!(retrieved.percentage, 500);
    }
    #[ignore]
    #[test]
    fn test_save_royalty_metadata_invalid_percentage_fails() {
        let env = Env::default();
        let royalty = RoyaltyMetadata {
            recipient: Address::generate(&env),
            percentage: MAX_ROYALTY_BPS + 1,
        };

        let result = save_royalty_metadata(&env, 21u32, &royalty);
        assert_eq!(result, Err(Error::InvalidRoyalty));
    }
    #[ignore]
    #[test]
    fn test_get_royalty_metadata_not_found() {
        let env = Env::default();
        let result = get_royalty_metadata(&env, 999u32);
        assert_eq!(result, Err(Error::TokenNotFound));
    }
    #[ignore]
    #[test]
    fn test_update_royalty_metadata_success() {
        let env = Env::default();
        let token_id = 22u32;
        let royalty = RoyaltyMetadata {
            recipient: Address::generate(&env),
            percentage: 250,
        };
        let updated = RoyaltyMetadata {
            recipient: Address::generate(&env),
            percentage: 750,
        };

        save_royalty_metadata(&env, token_id, &royalty).unwrap();
        update_royalty_metadata(&env, token_id, &updated).unwrap();

        let retrieved = get_royalty_metadata(&env, token_id).unwrap();
        assert_eq!(retrieved.percentage, 750);
    }
    #[ignore]
    #[test]
    fn test_update_royalty_metadata_invalid_percentage_fails() {
        let env = Env::default();
        let token_id = 23u32;
        let royalty = RoyaltyMetadata {
            recipient: Address::generate(&env),
            percentage: 250,
        };
        let invalid = RoyaltyMetadata {
            recipient: Address::generate(&env),
            percentage: MAX_ROYALTY_BPS + 1,
        };

        save_royalty_metadata(&env, token_id, &royalty).unwrap();
        let result = update_royalty_metadata(&env, token_id, &invalid);
        assert_eq!(result, Err(Error::InvalidRoyalty));
    }
    #[ignore]
    #[test]
    fn test_update_royalty_metadata_not_found_fails() {
        let env = Env::default();
        let royalty = RoyaltyMetadata {
            recipient: Address::generate(&env),
            percentage: 250,
        };
        let result = update_royalty_metadata(&env, 999u32, &royalty);
        assert_eq!(result, Err(Error::TokenNotFound));
    }
    #[ignore]
    #[test]
    fn test_remove_royalty_metadata() {
        let env = Env::default();
        let token_id = 24u32;
        let royalty = RoyaltyMetadata {
            recipient: Address::generate(&env),
            percentage: 500,
        };

        save_royalty_metadata(&env, token_id, &royalty).unwrap();
        remove_royalty_metadata(&env, token_id);

        assert_eq!(get_royalty_metadata(&env, token_id), Err(Error::TokenNotFound));
    }

    // ========== Collection metadata tests ==========
    #[ignore]
    #[test]
    fn test_save_and_get_collection_metadata() {
        let env = Env::default();
        let collection = CollectionMetadata {
            name: String::from_str(&env, "My Collection"),
            symbol: String::from_str(&env, "MYC"),
            description: String::from_str(&env, "A test collection"),
            banner_uri: String::from_str(&env, "ipfs://QmBanner"),
        };

        save_collection_metadata(&env, &collection);
        let retrieved = get_collection_metadata(&env).unwrap();

        assert_eq!(retrieved.name, collection.name);
        assert_eq!(retrieved.symbol, collection.symbol);
        assert_eq!(retrieved.description, collection.description);
        assert_eq!(retrieved.banner_uri, collection.banner_uri);
    }
    #[ignore]
    #[test]
    fn test_get_collection_metadata_not_found() {
        let env = Env::default();
        let result = get_collection_metadata(&env);
        assert_eq!(result, Err(Error::TokenNotFound));
    }
    #[ignore]
    #[test]
    fn test_update_collection_metadata_success() {
        let env = Env::default();
        let collection = CollectionMetadata {
            name: String::from_str(&env, "My Collection"),
            symbol: String::from_str(&env, "MYC"),
            description: String::from_str(&env, "A test collection"),
            banner_uri: String::from_str(&env, "ipfs://QmBanner"),
        };
        let updated = CollectionMetadata {
            name: String::from_str(&env, "Updated Collection"),
            symbol: String::from_str(&env, "UPD"),
            description: String::from_str(&env, "Updated description"),
            banner_uri: String::from_str(&env, "ipfs://QmNewBanner"),
        };

        save_collection_metadata(&env, &collection);
        update_collection_metadata(&env, &updated).unwrap();

        let retrieved = get_collection_metadata(&env).unwrap();
        assert_eq!(retrieved.name, updated.name);
        assert_eq!(retrieved.symbol, updated.symbol);
    }
    #[ignore]
    #[test]
    fn test_update_collection_metadata_not_found_fails() {
        let env = Env::default();
        let collection = CollectionMetadata {
            name: String::from_str(&env, "My Collection"),
            symbol: String::from_str(&env, "MYC"),
            description: String::from_str(&env, "A test collection"),
            banner_uri: String::from_str(&env, "ipfs://QmBanner"),
        };
        let result = update_collection_metadata(&env, &collection);
        assert_eq!(result, Err(Error::TokenNotFound));
    }
    #[ignore]
    #[test]
    fn test_remove_collection_metadata() {
        let env = Env::default();
        let collection = CollectionMetadata {
            name: String::from_str(&env, "My Collection"),
            symbol: String::from_str(&env, "MYC"),
            description: String::from_str(&env, "A test collection"),
            banner_uri: String::from_str(&env, "ipfs://QmBanner"),
        };

        save_collection_metadata(&env, &collection);
        remove_collection_metadata(&env);

        assert_eq!(get_collection_metadata(&env), Err(Error::TokenNotFound));
    }
}

#[cfg(test)]
mod issue_1474_storage_tests {
    use super::*;
    use crate::AtomicMintContract;
    use crate::metadata::types::TokenMetadata;
    use soroban_sdk::{Env, String};

    fn with_contract<F: FnOnce(&Env)>(f: F) {
        let env = Env::default();
        let contract_id = env.register(AtomicMintContract, ());
        env.as_contract(&contract_id, || f(&env));
    }

    #[test]
    fn persists_metadata_only_after_validation() {
        with_contract(|env| {
            let metadata = TokenMetadata::new(env, String::from_str(env, "ipfs://valid-metadata"));
            assert_eq!(save_validated_metadata(env, 1, &metadata), Ok(()));
            assert_eq!(get_metadata(env, 1), Ok(String::from_str(env, "ipfs://valid-metadata")));
        });
    }

    #[test]
    fn invalid_metadata_is_not_written() {
        with_contract(|env| {
            let metadata = TokenMetadata::new(env, String::from_str(env, "ftp://unsupported"));
            assert_eq!(save_validated_metadata(env, 2, &metadata), Err(Error::InvalidURI));
            assert!(!metadata_exists(env, 2));
        });
    }
}
