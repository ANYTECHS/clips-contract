//! Token metadata storage — save, retrieve, and update NFT metadata URIs.
//!
//! The metadata URI is validated on every write:
//!   1. URI format check (`metadata_uri_validator`, issue #561).
//!   2. URI size check (`metadata_config`, issue #560).
//!
//! # Storage
//! Key: `DataKey::Metadata(token_id)` (persistent storage).

use soroban_sdk::{Env, String};

use crate::metadata_config::validate_metadata_size;
use crate::metadata_uri_validator::validate_metadata_uri;
use crate::types::{DataKey, Error, TokenId};

/// Validate a metadata URI before writing it to storage.
fn validate_uri(env: &Env, uri: &String) -> Result<(), Error> {
    validate_metadata_uri(uri)?;
    validate_metadata_size(env, uri)
}

/// Persist the metadata URI for `token_id`.
///
/// Overwrites any URI already stored for the token.
///
/// # Errors
/// Returns [`Error::InvalidURI`] when the URI is malformed.
/// Returns [`Error::MetadataSizeTooLarge`] when the URI exceeds the configured limit.
pub fn save_metadata(env: &Env, token_id: TokenId, uri: &String) -> Result<(), Error> {
    validate_uri(env, uri)?;
    env.storage()
        .persistent()
        .set(&DataKey::Metadata(token_id), uri);
    Ok(())
}

/// Load the metadata URI for `token_id`.
///
/// # Errors
/// Returns [`Error::TokenNotFound`] when no metadata is stored for the token.
pub fn get_metadata(env: &Env, token_id: TokenId) -> Result<String, Error> {
    env.storage()
        .persistent()
        .get(&DataKey::Metadata(token_id))
        .ok_or(Error::TokenNotFound)
}

/// Return `true` when metadata is stored for `token_id`.
pub fn has_metadata(env: &Env, token_id: TokenId) -> bool {
    env.storage().persistent().has(&DataKey::Metadata(token_id))
}

/// Replace the metadata URI for `token_id`.
///
/// The stored URI stays unchanged when validation fails.
///
/// # Errors
/// Returns [`Error::TokenNotFound`] when no metadata is stored for the token.
/// Returns [`Error::InvalidURI`] when the URI is malformed.
/// Returns [`Error::MetadataSizeTooLarge`] when the URI exceeds the configured limit.
pub fn update_metadata(env: &Env, token_id: TokenId, uri: &String) -> Result<(), Error> {
    if !has_metadata(env, token_id) {
        return Err(Error::TokenNotFound);
    }
    validate_uri(env, uri)?;
    env.storage()
        .persistent()
        .set(&DataKey::Metadata(token_id), uri);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metadata_config::set_max_metadata_size;
    use crate::AtomicMintContract;
    use soroban_sdk::Env;

    fn with_contract<F, R>(f: F) -> R
    where
        F: FnOnce(&Env) -> R,
    {
        let env = Env::default();
        let contract_id = env.register(AtomicMintContract, ());
        env.as_contract(&contract_id, || f(&env))
    }

    #[test]
    fn save_and_get_metadata() {
        with_contract(|env| {
            let uri = String::from_str(env, "ipfs://clip/1");
            save_metadata(env, 1, &uri).unwrap();
            assert!(has_metadata(env, 1));
            assert_eq!(get_metadata(env, 1).unwrap(), uri);
        });
    }

    #[test]
    fn get_metadata_missing_returns_token_not_found() {
        with_contract(|env| {
            assert!(!has_metadata(env, 999));
            assert_eq!(get_metadata(env, 999), Err(Error::TokenNotFound));
        });
    }

    #[test]
    fn update_metadata_overwrites() {
        with_contract(|env| {
            let old = String::from_str(env, "ipfs://clip/1");
            let new = String::from_str(env, "ipfs://clip/1-v2");
            save_metadata(env, 1, &old).unwrap();
            update_metadata(env, 1, &new).unwrap();
            assert_eq!(get_metadata(env, 1).unwrap(), new);
        });
    }

    #[test]
    fn update_metadata_missing_returns_token_not_found() {
        with_contract(|env| {
            let uri = String::from_str(env, "ipfs://clip/9");
            assert_eq!(update_metadata(env, 9, &uri), Err(Error::TokenNotFound));
        });
    }

    #[test]
    fn save_metadata_rejects_invalid_uri() {
        with_contract(|env| {
            let uri = String::from_str(env, "http://example.com/1");
            assert_eq!(save_metadata(env, 1, &uri), Err(Error::InvalidURI));
            assert!(!has_metadata(env, 1));
        });
    }

    #[test]
    fn save_metadata_rejects_oversized_uri() {
        with_contract(|env| {
            set_max_metadata_size(env, 10).unwrap();
            let uri = String::from_str(env, "ipfs://clip/1");
            assert_eq!(
                save_metadata(env, 1, &uri),
                Err(Error::MetadataSizeTooLarge)
            );
            assert!(!has_metadata(env, 1));
        });
    }

    #[test]
    fn update_metadata_keeps_old_uri_when_validation_fails() {
        with_contract(|env| {
            let old = String::from_str(env, "ipfs://clip/1");
            let bad = String::from_str(env, "ftp://clip/1");
            save_metadata(env, 1, &old).unwrap();
            assert_eq!(update_metadata(env, 1, &bad), Err(Error::InvalidURI));
            assert_eq!(get_metadata(env, 1).unwrap(), old);
        });
    }

    #[test]
    fn tokens_have_separate_metadata() {
        with_contract(|env| {
            let first = String::from_str(env, "ipfs://clip/1");
            let second = String::from_str(env, "https://example.com/clip/2");
            save_metadata(env, 1, &first).unwrap();
            save_metadata(env, 2, &second).unwrap();
            assert_eq!(get_metadata(env, 1).unwrap(), first);
            assert_eq!(get_metadata(env, 2).unwrap(), second);
        });
    }
}
