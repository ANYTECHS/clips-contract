//! Blacklisted clip storage — tracks clip IDs that are blocked.
//!
//! # Storage
//! Key: `DataKey::BlacklistedClip(clip_id)` (persistent storage)

use soroban_sdk::Env;

use crate::types::DataKey;

/// Add `clip_id` to the blacklist.
pub fn add_clip(env: &Env, clip_id: u32) {
    env.storage()
        .persistent()
        .set(&DataKey::BlacklistedClip(clip_id), &true);
}

/// Remove `clip_id` from the blacklist.
pub fn remove_clip(env: &Env, clip_id: u32) {
    env.storage()
        .persistent()
        .remove(&DataKey::BlacklistedClip(clip_id));
}

/// Return `true` if `clip_id` is blacklisted.
pub fn is_clip_blacklisted(env: &Env, clip_id: u32) -> bool {
    env.storage()
        .persistent()
        .get(&DataKey::BlacklistedClip(clip_id))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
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
    fn add_check_and_remove_clip() {
        with_contract(|env| {
            assert!(!is_clip_blacklisted(env, 42));

            add_clip(env, 42);
            assert!(is_clip_blacklisted(env, 42));
            assert!(!is_clip_blacklisted(env, 43));

            remove_clip(env, 42);
            assert!(!is_clip_blacklisted(env, 42));
        });
    }
}
