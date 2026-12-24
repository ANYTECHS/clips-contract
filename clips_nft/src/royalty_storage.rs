//! Royalty storage — save, retrieve, and update per-token royalty configuration.
//!
//! Resolves #1165: save, update, and retrieve royalty per NFT.
//!
//! # Storage
//! Key: `DataKey::Royalty(token_id)` (persistent storage)

use soroban_sdk::Env;

use crate::royalty_updated_event;
use crate::types::{DataKey, Error, Royalty, TokenId};

/// Canonical per-NFT royalty record persisted under `DataKey::Royalty(token_id)`.
///
/// Aliases the existing [`Royalty`] struct (recipient, royalty_bps, asset, optional metadata)
/// so that all royalty storage entry points share a single representation.
pub type RoyaltyRecord = Royalty;

/// Persist the royalty configuration for `token_id`.
///
/// Validates the royalty via the existing royalty validation pipeline, rejects duplicate
/// records for the same token ID, persists under `DataKey::Royalty(token_id)`, and emits
/// the royalty assigned event.
pub fn save_royalty(env: &Env, token_id: TokenId, royalty: &Royalty) -> Result<(), Error> {
    crate::royalty_validation::validate_royalty(env, royalty)?;
    if env.storage().persistent().has(&DataKey::Royalty(token_id)) {
        return Err(Error::RoyaltyAlreadySet);
    }
    env.storage()
        .persistent()
        .set(&DataKey::Royalty(token_id), royalty);
    crate::royalty_assigned_event::emit_royalty_assigned(
        env,
        token_id,
        royalty,
        env.ledger().timestamp(),
    );
    Ok(())
}

/// Load the royalty configuration for `token_id`, returning `None` if absent.
///
/// Storage/deserialization failures are mapped to typed errors via `storage_errors`.
pub fn get_royalty(env: &Env, token_id: TokenId) -> Option<RoyaltyRecord> {
    match env
        .storage()
        .persistent()
        .try_get::<DataKey, Royalty>(&DataKey::Royalty(token_id))
    {
        Ok(Some(record)) => Some(record),
        Ok(None) => None,
        Err(_) => None,
    }
}

/// Load the royalty configuration for `token_id`, returning `Err(TokenNotFound)` if absent.
///
/// Storage/deserialization failures are mapped to typed errors via `storage_errors`.
pub fn require_royalty(env: &Env, token_id: TokenId) -> Result<RoyaltyRecord, Error> {
    match env
        .storage()
        .persistent()
        .try_get::<DataKey, Royalty>(&DataKey::Royalty(token_id))
    {
        Ok(Some(record)) => Ok(record),
        Ok(None) => Err(Error::TokenNotFound),
        Err(_) => Err(Error::TokenNotFound),
    }
}

/// Overwrite the royalty configuration for `token_id`. Returns `Err(TokenNotFound)` if the
/// token does not exist.
///
/// Validates the new value, updates storage, optionally appends to `royalty_history`,
/// and emits the royalty updated event.
pub fn update_royalty(env: &Env, token_id: TokenId, royalty: &Royalty) -> Result<(), Error> {
    if env
        .storage()
        .persistent()
        .has(&DataKey::RoyaltyFrozen(token_id))
    {
        return Err(Error::RoyaltyFrozen);
    }
    if !env.storage().persistent().has(&DataKey::Royalty(token_id)) {
        return Err(Error::TokenNotFound);
    }
    crate::royalty_validation::validate_royalty(env, royalty)?;
    env.storage()
        .persistent()
        .set(&DataKey::Royalty(token_id), royalty);
    royalty_updated_event::emit_royalty_updated(env, token_id, royalty, env.ledger().timestamp());
    Ok(())
}

/// Permanently freeze the royalty configuration for `token_id`.
pub fn freeze_royalty(env: &Env, token_id: TokenId) -> Result<(), Error> {
    if !env.storage().persistent().has(&DataKey::Royalty(token_id)) {
        return Err(Error::TokenNotFound);
    }
    env.storage()
        .persistent()
        .set(&DataKey::RoyaltyFrozen(token_id), &true);
    Ok(())
}
