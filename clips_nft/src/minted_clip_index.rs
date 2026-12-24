//! Minted clip index — tracks which ClipCash clip IDs have been minted as NFTs.
//!
//! Provides an existence check and enforces that the same clip ID cannot be minted twice.
//!
//! # Storage
//! Key: `DataKey::ClipMinted(clip_id)` → bool (persistent)
//!
//! # Relationship with `clip_id_storage`
//! The authoritative bidirectional token ↔ clip mapping lives in `clip_id_storage`
//! (`DataKey::TokenClipId` and `DataKey::ClipIdMinted`). This index is a lightweight
//! existence guard used to reject duplicate clip IDs; it must be kept consistent with
//! `clip_id_storage::save_clip_id` so the index and the mapping cannot diverge.

use soroban_sdk::Env;

use crate::types::{DataKey, Error};

/// Register `clip_id` in the minted-clip index.
///
/// Returns `Err(ClipAlreadyMinted)` if `clip_id` is already present.
pub fn add_clip(env: &Env, clip_id: u32) -> Result<(), Error> {
    if env
        .storage()
        .persistent()
        .has(&DataKey::ClipMinted(clip_id))
    {
        return Err(Error::ClipAlreadyMinted);
    }
    env.storage()
        .persistent()
        .set(&DataKey::ClipMinted(clip_id), &true);
    Ok(())
}

/// Return `true` if `clip_id` has been added to the minted-clip index.
pub fn clip_exists(env: &Env, clip_id: u32) -> bool {
    env.storage()
        .persistent()
        .has(&DataKey::ClipMinted(clip_id))
}

/// Alias for [`clip_exists`], expressing whether `clip_id` has been minted.
pub fn is_minted(env: &Env, clip_id: u32) -> bool {
    clip_exists(env, clip_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AtomicMintContract;
    use soroban_sdk::{testutils::Address as _, Env};

    fn with_contract<F, R>(f: F) -> R
    where
        F: FnOnce(&Env) -> R,
    {
        let env = Env::default();
        let contract_id = env.register(AtomicMintContract, ());
        env.as_contract(&contract_id, || f(&env))
    }

    #[test]
    fn add_and_check_clip_exists() {
        with_contract(|env| {
            assert!(!clip_exists(env, 42));
            add_clip(env, 42).unwrap();
            assert!(clip_exists(env, 42));
        });
    }

    #[test]
    fn add_duplicate_clip_fails() {
        with_contract(|env| {
            add_clip(env, 7).unwrap();
            assert_eq!(add_clip(env, 7), Err(Error::ClipAlreadyMinted));
        });
    }

    #[test]
    fn is_minted_matches_clip_exists() {
        with_contract(|env| {
            assert!(!is_minted(env, 99));
            add_clip(env, 99).unwrap();
            assert!(is_minted(env, 99));
            assert!(clip_exists(env, 99));
        });
    }

    #[test]
    fn duplicate_mint_does_not_overwrite_or_clear_entry() {
        with_contract(|env| {
            add_clip(env, 123).unwrap();
            assert_eq!(add_clip(env, 123), Err(Error::ClipAlreadyMinted));
            assert!(clip_exists(env, 123));
        });
    }

    #[test]
    fn distinct_clips_are_tracked_independently() {
        with_contract(|env| {
            add_clip(env, 1).unwrap();
            add_clip(env, 2).unwrap();
            assert!(clip_exists(env, 1));
            assert!(clip_exists(env, 2));
            assert!(!clip_exists(env, 3));
    fn save_clip_id_keeps_index_and_mapping_consistent() {
        with_contract(|env| {
            let token_id = 1u32;
            let clip_id = 99u32;
            crate::clip_id_storage::save_clip_id(env, token_id, clip_id).unwrap();
            assert!(crate::clip_id_storage::is_clip_mapped(env, clip_id));
            assert!(clip_exists(env, clip_id));
        });
    }
}
