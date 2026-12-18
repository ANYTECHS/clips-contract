//! Global configuration storage module — resolves issue #1124.
//!
//! Serves as the central source of truth for configurable contract settings.
//!
//! # Storage layout
//!
//! | Scope | Key | Value |
//! |---|---|---|
//! | Persistent | [`ConfigKey::GlobalConfig`] | [`GlobalConfiguration`] |
//!
//! The configuration is stored as one record so callers can read or replace
//! every global setting atomically.

use soroban_sdk::{contracttype, Address, Env};

use crate::types::Error;
use super::keys::ConfigKey;

/// Global configuration settings layout.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GlobalConfiguration {
    /// Contract owner / administrator address.
    pub admin: Address,
    /// Platform fee in basis points (0–1_000).
    pub platform_fee_bps: u32,
    /// Marketplace fee in basis points (0–1_000).
    pub marketplace_fee_bps: u32,
    /// Maximum NFTs mintable per batch call (1–100).
    pub max_batch_mint_size: u32,
    /// Maximum total size of the collection (1–100_000).
    pub max_collection_size: u32,
    /// Contract pause status.
    pub paused: bool,
}

/// Retrieve the global configuration from persistent storage.
pub fn get_global_configuration(env: &Env) -> Option<GlobalConfiguration> {
    env.storage().persistent().get(&ConfigKey::GlobalConfig)
}

/// Persist the global configuration in persistent storage.
pub fn set_global_configuration(env: &Env, config: &GlobalConfiguration) -> Result<(), Error> {
    if config.platform_fee_bps > crate::chain_config::platform_fee::MAX_PLATFORM_FEE_BPS {
        return Err(Error::InvalidConfig);
    }
    if config.marketplace_fee_bps
        > crate::chain_config::marketplace_fee::MAX_MARKETPLACE_FEE_BPS
    {
        return Err(Error::InvalidConfig);
    }
    if config.max_batch_mint_size < 1 || config.max_batch_mint_size > 100 {
        return Err(Error::InvalidConfig);
    }
    if config.max_collection_size < 1 || config.max_collection_size > 100_000 {
        return Err(Error::InvalidConfig);
    }
    env.storage()
        .persistent()
        .set(&ConfigKey::GlobalConfig, config);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Address};

    fn valid_configuration(env: &Env) -> GlobalConfiguration {
        GlobalConfiguration {
            admin: Address::generate(env),
            platform_fee_bps: 100,
            marketplace_fee_bps: 250,
            max_batch_mint_size: 50,
            max_collection_size: 10_000,
            paused: false,
        }
    }

    #[test]
    fn global_configuration_roundtrips_in_persistent_storage() {
        let env = Env::default();
        assert_eq!(get_global_configuration(&env), None);

        let config = valid_configuration(&env);
        set_global_configuration(&env, &config).unwrap();

        assert!(env
            .storage()
            .persistent()
            .has(&ConfigKey::GlobalConfig));
        assert!(!env.storage().instance().has(&ConfigKey::GlobalConfig));
        assert_eq!(get_global_configuration(&env), Some(config));
    }

    #[test]
    fn global_configuration_rejects_invalid_limits() {
        let env = Env::default();
        let mut config = valid_configuration(&env);

        config.platform_fee_bps = 1_001;
        assert_eq!(
            set_global_configuration(&env, &config),
            Err(Error::InvalidConfig)
        );

        config = valid_configuration(&env);
        config.marketplace_fee_bps = 1_001;
        assert_eq!(
            set_global_configuration(&env, &config),
            Err(Error::InvalidConfig)
        );

        config = valid_configuration(&env);
        config.max_batch_mint_size = 0;
        assert_eq!(
            set_global_configuration(&env, &config),
            Err(Error::InvalidConfig)
        );

        config = valid_configuration(&env);
        config.max_collection_size = 100_001;
        assert_eq!(
            set_global_configuration(&env, &config),
            Err(Error::InvalidConfig)
        );
    }
}
