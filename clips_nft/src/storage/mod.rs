//! Contract storage module — issue #1526 (base module, originally #1151).
//!
//! This module is the single facade responsible for managing all persistent
//! contract data. Entry points should never touch raw storage keys directly;
//! instead they go through the helpers re-exported here.
//!
//! # Storage architecture
//!
//! Soroban exposes two storage namespaces, and this module keeps the split
//! explicit:
//!
//! * **Instance storage** — small, frequently-read contract state that lives
//!   alongside the contract instance (configuration, owner, administrators).
//!   It is accessed through the generic helpers [`get`], [`set`], [`remove`]
//!   and [`has`], which all operate on a [`StorageKey`].
//! * **Persistent storage** — long-lived, per-record data (e.g. NFT records)
//!   that must survive independently of the instance. Feature modules own
//!   these keys and expose typed accessors.
//!
//! # Key enum
//!
//! Every on-chain key is a variant of [`StorageKey`] (see [`keys`]). Using a
//! compact enum instead of raw `Symbol`/`Bytes` values keeps key construction
//! in one place, prevents accidental collisions between features, and makes
//! the full storage layout auditable from a single file.
//!
//! # Feature-organised sub-modules
//!
//! | Module            | Issue  | Responsibility                                    |
//! |-------------------|--------|---------------------------------------------------|
//! | [`keys`]          | #1151  | Compact enum of every storage key used on-chain   |
//! | [`config`]        | #1153  | [`Config`] getter / setter / validator            |
//! | [`owner`]         | #1154  | Contract owner address (save / read / update)     |
//! | [`administrator`] | #1155  | Multi-admin set (add / remove / check)            |
//! | [`errors`]        | #1560  | Storage-layer error definitions                   |
//!
//! # Error mapping
//!
//! All storage helpers return `Result<_, StorageError>`. Missing entries are
//! mapped to [`StorageError::StorageNotFound`] rather than panicking, and
//! malformed or conflicting writes surface as the dedicated constructors in
//! [`errors`] (e.g. [`invalid_storage_key`], [`storage_conflict`],
//! [`duplicate_record`]). Callers can therefore propagate storage failures
//! with `?` and translate them at the contract boundary.
//!
//! # Usage conventions
//!
//! * Read with [`get`] / [`has`], write with [`set`], delete with [`remove`].
//! * Prefer the feature helpers ([`get_config`], [`get_owner`], [`is_admin`],
//!   …) over the generic helpers whenever a typed accessor exists.
//! * Never construct storage keys outside of [`keys`].
//!
//! # Re-exports
//!
//! The most commonly used helpers are re-exported from the root of this
//! module so callers can write `storage::get_config(env)` without importing
//! the nested path.

use soroban_sdk::{Env, IntoVal, TryFromVal, Val};

pub mod administrator;
pub mod config;
pub mod errors;
pub mod keys;
pub mod owner;

// ── Generic typed helpers (instance storage) ──────────────────────────────────

/// Read a value of type `T` from instance storage under `key`.
///
/// Returns [`StorageError::StorageNotFound`] when no entry exists for `key`.
pub fn get<T>(env: &Env, key: &StorageKey) -> Result<T, StorageError>
where
    T: TryFromVal<Env, Val>,
{
    let raw: Val = env
        .storage()
        .instance()
        .get(key)
        .ok_or(StorageError::StorageNotFound)?;
    T::try_from_val(env, &raw).map_err(|_| invalid_storage_key())
}

/// Write a value of type `T` into instance storage under `key`.
pub fn set<T>(env: &Env, key: &StorageKey, value: &T) -> Result<(), StorageError>
where
    T: IntoVal<Env, Val>,
{
    env.storage().instance().set(key, value);
    Ok(())
}

/// Remove the entry stored under `key` from instance storage.
///
/// Removing a key that is not present is a no-op and succeeds.
pub fn remove(env: &Env, key: &StorageKey) -> Result<(), StorageError> {
    env.storage().instance().remove(key);
    Ok(())
}

/// Return `true` when an entry exists in instance storage under `key`.
pub fn has(env: &Env, key: &StorageKey) -> Result<bool, StorageError> {
    Ok(env.storage().instance().has(key))
}

// ── Convenience re-exports ────────────────────────────────────────────────────

// Config helpers (issue #1153)
pub use config::{get_config, set_config, validate_config};

// Owner helpers (issue #1154)
pub use owner::{get_owner, save_owner, update_owner};

// Administrator helpers (issue #1155)
pub use administrator::{add_admin, is_admin, remove_admin};

// Storage-layer error type and helper constructors (issue #1560)
pub use errors::{
    duplicate_record, invalid_storage_key, storage_conflict, storage_not_found, StorageError,
};

// Storage key enum
pub use keys::StorageKey;
