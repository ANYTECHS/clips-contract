//! Contract version storage — persists migration version and upgrade timestamp.
//!
//! # Storage
//! Key: `DataKey::ContractVersion` (instance storage)
//!
//! The stored [`ContractVersionRecord`] tracks which migration steps have been
//! applied and when the contract was last upgraded.

use soroban_sdk::{contracttype, Env, String};

use crate::storage_constants::{DEFAULT_UPGRADE_TIMESTAMP, INITIAL_MIGRATION_VERSION};
use crate::types::DataKey;

/// Metadata persisted across contract upgrades.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractVersionRecord {
    /// Highest migration step that has been successfully applied.
    pub migration_version: u32,
    /// Ledger timestamp of the most recent upgrade / migration.
    pub upgrade_timestamp: u64,
}

impl ContractVersionRecord {
    /// Default record for freshly deployed contracts (pre-migration).
    pub fn initial() -> Self {
        Self {
            migration_version: INITIAL_MIGRATION_VERSION,
            upgrade_timestamp: DEFAULT_UPGRADE_TIMESTAMP,
        }
    }
}

/// Load the stored version record, falling back to [`ContractVersionRecord::initial`].
pub fn get_version_record(env: &Env) -> ContractVersionRecord {
    env.storage()
        .instance()
        .get(&DataKey::ContractVersion)
        .unwrap_or_else(ContractVersionRecord::initial)
}

/// Return the stored migration version (0 before any migration runs).
pub fn get_migration_version(env: &Env) -> u32 {
    get_version_record(env).migration_version
}

/// Return the ledger timestamp recorded at the last upgrade.
pub fn get_upgrade_timestamp(env: &Env) -> u64 {
    get_version_record(env).upgrade_timestamp
}

/// Persist a full version record.
pub fn set_version_record(env: &Env, record: &ContractVersionRecord) {
    env.storage()
        .instance()
        .set(&DataKey::ContractVersion, record);
}

/// Record a successful migration step with the current ledger timestamp.
pub fn record_upgrade(env: &Env, migration_version: u32, timestamp: u64) {
    set_version_record(
        env,
        &ContractVersionRecord {
            migration_version,
            upgrade_timestamp: timestamp,
        },
    );
}

/// Store the migration version, preserving the recorded upgrade timestamp.
pub fn store_migration_version(env: &Env, migration_version: u32) {
    let mut record = get_version_record(env);
    record.migration_version = migration_version;
    set_version_record(env, &record);
}

/// Store the upgrade timestamp, preserving the recorded migration version.
pub fn store_upgrade_timestamp(env: &Env, timestamp: u64) {
    let mut record = get_version_record(env);
    record.upgrade_timestamp = timestamp;
    set_version_record(env, &record);
}

/// Save the deployed contract version (stored as the migration version).
pub fn save_version(env: &Env, version: u32) {
    store_migration_version(env, version);
}

/// Read the deployed contract version.
pub fn read_version(env: &Env) -> u32 {
    get_migration_version(env)
}

/// Save the deployed contract's semantic version string.
pub fn save_semantic_version(env: &Env, version: &String) {
    env.storage()
        .instance()
        .set(&DataKey::ContractSemanticVersion, version);
}

/// Return the deployed contract's semantic version string.
///
/// Newly initialized contracts store [`crate::storage_constants::CONTRACT_SEMANTIC_VERSION`].
/// The fallback preserves compatibility for contracts initialized before semantic
/// version storage was introduced.
pub fn get_contract_version(env: &Env) -> String {
    env.storage()
        .instance()
        .get(&DataKey::ContractSemanticVersion)
        .unwrap_or_else(|| {
            String::from_str(
                env,
                crate::storage_constants::CONTRACT_SEMANTIC_VERSION,
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::Env;

    #[test]
    fn saves_and_reads_contract_version() {
        let env = Env::default();
        save_version(&env, 1);
        assert_eq!(read_version(&env), 1);
    }

    #[test]
    fn saves_and_reads_semantic_version() {
        let env = Env::default();
        let version = String::from_str(&env, "1.2.3");
        save_semantic_version(&env, &version);
        assert_eq!(get_contract_version(&env), version);
    }

    #[test]
    fn semantic_version_falls_back_before_storage() {
        let env = Env::default();
        assert_eq!(
            get_contract_version(&env),
            String::from_str(
                &env,
                crate::storage_constants::CONTRACT_SEMANTIC_VERSION,
            )
        );
    }
}

#[cfg(test)]
mod version_record_tests {
    use super::*;

    fn with_contract(test: impl FnOnce(&Env)) {
        let env = Env::default();
        let contract_id = env.register_contract(None, crate::ClipCashNFT);
        env.as_contract(&contract_id, || test(&env));
    }

    #[test]
    fn version_record_defaults_before_first_upgrade() {
        with_contract(|env| {
            assert_eq!(get_migration_version(env), INITIAL_MIGRATION_VERSION);
            assert_eq!(get_upgrade_timestamp(env), DEFAULT_UPGRADE_TIMESTAMP);
        });
    }

    #[test]
    fn upgrade_metadata_is_persisted_and_independently_updated() {
        with_contract(|env| {
            record_upgrade(env, 3, 1_700_000_123);
            assert_eq!(
                get_version_record(env),
                ContractVersionRecord {
                    migration_version: 3,
                    upgrade_timestamp: 1_700_000_123,
                }
            );

            store_migration_version(env, 4);
            assert_eq!(get_migration_version(env), 4);
            assert_eq!(get_upgrade_timestamp(env), 1_700_000_123);

            store_upgrade_timestamp(env, 1_700_000_456);
            assert_eq!(get_migration_version(env), 4);
            assert_eq!(get_upgrade_timestamp(env), 1_700_000_456);
        });
    }
}
