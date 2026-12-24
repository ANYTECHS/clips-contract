//! Maximum Collection Size Configuration — resolves issue #1143.
//!
//! Stores and validates the maximum number of NFTs that can exist within the collection.

use soroban_sdk::Env;

use crate::types::Error;
use super::keys::ConfigKey;
use super::admin::require_config_admin;

/// Default maximum collection size.
pub const DEFAULT_MAX_COLLECTION_SIZE: u32 = 10_000;
/// Minimum allowed collection size.
pub const MIN_COLLECTION_SIZE_LIMIT: u32 = 1;
/// Maximum allowed collection size.
pub const MAX_COLLECTION_SIZE_LIMIT: u32 = 100_000;

/// Return the configured maximum collection size, defaulting to [`DEFAULT_MAX_COLLECTION_SIZE`].
pub fn get_max_collection_size(env: &Env) -> u32 {
    env.storage()
        .instance()
        .get(&ConfigKey::MaxCollectionSize)
        .unwrap_or(DEFAULT_MAX_COLLECTION_SIZE)
}

/// Set the maximum collection size after validating bounds.
///
/// Only callable by the configuration administrator.
///
/// # Errors
/// Returns [`Error::InvalidConfig`] if `size` is outside 1..=100_000.
/// Returns [`Error::Unauthorized`] if the caller is not the configuration administrator.
pub fn set_max_collection_size(env: &Env, size: u32) -> Result<(), Error> {
    require_config_admin(env)?;
    if size < MIN_COLLECTION_SIZE_LIMIT || size > MAX_COLLECTION_SIZE_LIMIT {
        return Err(Error::InvalidConfig);
    }
    env.storage()
        .instance()
        .set(&ConfigKey::MaxCollectionSize, &size);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::Address;

    fn setup_env() -> (Env, Address) {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        super::super::admin::set_config_admin(&env, &admin);
        (env, admin)
    }

    #[test]
    fn test_get_default_max_collection_size() {
        let env = Env::default();
        assert_eq!(get_max_collection_size(&env), DEFAULT_MAX_COLLECTION_SIZE);
    }

    #[test]
    fn test_set_max_collection_size_min_boundary() {
        let (env, _admin) = setup_env();
        assert!(set_max_collection_size(&env, MIN_COLLECTION_SIZE_LIMIT).is_ok());
        assert_eq!(get_max_collection_size(&env), MIN_COLLECTION_SIZE_LIMIT);
    }

    #[test]
    fn test_set_max_collection_size_max_boundary() {
        let (env, _admin) = setup_env();
        assert!(set_max_collection_size(&env, MAX_COLLECTION_SIZE_LIMIT).is_ok());
        assert_eq!(get_max_collection_size(&env), MAX_COLLECTION_SIZE_LIMIT);
    }

    #[test]
    fn test_set_max_collection_size_zero_rejected() {
        let (env, _admin) = setup_env();
        assert_eq!(set_max_collection_size(&env, 0), Err(Error::InvalidConfig));
        assert_eq!(get_max_collection_size(&env), DEFAULT_MAX_COLLECTION_SIZE);
    }

    #[test]
    fn test_set_max_collection_size_above_max_rejected() {
        let (env, _admin) = setup_env();
        assert_eq!(
            set_max_collection_size(&env, MAX_COLLECTION_SIZE_LIMIT + 1),
            Err(Error::InvalidConfig)
        );
        assert_eq!(get_max_collection_size(&env), DEFAULT_MAX_COLLECTION_SIZE);
    }

    #[test]
    fn test_set_max_collection_size_requires_admin() {
        let env = Env::default();
        let admin = Address::generate(&env);
        super::super::admin::set_config_admin(&env, &admin);
        // Without mocked auth, the admin guard should reject the call.
        assert!(set_max_collection_size(&env, 500).is_err());
    }
}