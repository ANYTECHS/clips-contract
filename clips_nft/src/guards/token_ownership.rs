//! Token ownership guard (issue #1415).
//!
//! Reusable guard that validates the current owner of an NFT. Delegates to the
//! authoritative [`crate::ownership_guard`] / [`crate::token_owner_storage`]
//! implementation.
//!
//! # Acceptance criteria
//! - Retrieve current NFT owner: [`token_owner`] / [`get_owner_for_token`]
//! - Compare against the expected owner: [`check_token_owner`] / [`check_caller_is_owner`]
//! - Reject mismatched ownership: [`require_token_owner`] / [`require_owner`]
//! - Add ownership tests: see `tests` module.

use soroban_sdk::{Address, Env};

use crate::types::{Error, TokenId};

pub use crate::ownership_guard::{check_caller_is_owner, get_owner_for_token, require_owner};

/// Retrieve current owner for `token_id`.
pub fn token_owner(env: &Env, token_id: TokenId) -> Result<Address, Error> {
    crate::ownership_guard::get_owner_for_token(env, token_id)
}

/// Return `true` when `expected_owner` is the current owner of `token_id`.
pub fn check_token_owner(env: &Env, token_id: TokenId, expected_owner: &Address) -> bool {
    crate::ownership_guard::check_caller_is_owner(env, expected_owner, token_id)
}

/// Full guard: retrieve current owner and reject mismatched ownership.
///
/// `expected_owner` must match the stored owner. Also demands an authorization
/// envelope from `expected_owner` via `Address::require_auth`.
pub fn require_token_owner(
    env: &Env,
    token_id: TokenId,
    expected_owner: &Address,
) -> Result<(), Error> {
    crate::ownership_guard::require_owner(env, expected_owner, token_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{token_owner_storage, AtomicMintContract};
    use soroban_sdk::{testutils::Address as _, Env};

    fn with_contract<F, R>(f: F) -> R
    where
        F: FnOnce(&Env) -> R,
    {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(AtomicMintContract, ());
        env.as_contract(&contract_id, || f(&env))
    }

    fn setup_token(env: &Env, token_id: TokenId, owner: &Address) {
        token_owner_storage::assign_owner(env, token_id, owner, token_id).unwrap();
    }

    #[test]
    fn retrieves_current_owner() {
        with_contract(|env| {
            let owner = Address::generate(env);
            setup_token(env, 1, &owner);

            assert_eq!(token_owner(env, 1), Ok(owner.clone()));
            assert_eq!(get_owner_for_token(env, 1), Ok(owner));
        });
    }

    #[test]
    fn accepts_expected_owner() {
        with_contract(|env| {
            let owner = Address::generate(env);
            setup_token(env, 1, &owner);

            assert!(check_token_owner(env, 1, &owner));
            assert!(require_token_owner(env, 1, &owner).is_ok());
        });
    }

    #[test]
    fn rejects_mismatched_ownership() {
        with_contract(|env| {
            let owner = Address::generate(env);
            let other = Address::generate(env);
            setup_token(env, 1, &owner);

            assert!(!check_token_owner(env, 1, &other));
            assert_eq!(
                require_token_owner(env, 1, &other),
                Err(Error::Unauthorized)
            );
        });
    }

    #[test]
    fn rejects_missing_token() {
        with_contract(|env| {
            let caller = Address::generate(env);

            assert_eq!(token_owner(env, 999), Err(Error::TokenNotFound));
            assert_eq!(
                require_token_owner(env, 999, &caller),
                Err(Error::TokenNotFound)
            );
        });
    }
}
