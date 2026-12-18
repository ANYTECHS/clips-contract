//! Transfer authorization guard (issue #1419).
//!
//! Reusable guard that validates whether a caller can transfer a specific NFT.
//! Delegates to the authoritative [`crate::transfer_auth_guard`] implementation
//! and is the integration point used by [`crate::transfer_guard`].
//!
//! # Acceptance criteria
//! - Support owner transfers: [`check_owner`]
//! - Support approved operators: [`check_single_token_approval`] / [`check_operator_for_all`]
//! - Reject unauthorized callers: [`require_transfer_authorization`]
//! - Integrate with transfer logic: [`crate::transfer_guard::check_caller_authorized`]
//!   delegates to [`require_transfer_authorization`]

use soroban_sdk::{Address, Env};

use crate::types::{Error, TokenId};

pub use crate::transfer_auth_guard::{
    check_admin, check_operator_for_all, check_owner, check_single_token_approval,
    require_transfer_authorization,
};

/// Full reusable guard for transfer authorization.
///
/// A caller is authorized when they are the current owner, hold a single-token
/// approval, are operator-for-all for the owner, or are contract admin.
pub fn require_transfer_authorized(
    env: &Env,
    caller: &Address,
    from: &Address,
    token_id: TokenId,
) -> Result<(), Error> {
    crate::transfer_auth_guard::require_transfer_authorization(env, caller, from, token_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        operator_approval, owner_storage, token_approval, token_owner_storage, AtomicMintContract,
    };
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
    fn supports_owner_transfers() {
        with_contract(|env| {
            let owner = Address::generate(env);
            setup_token(env, 1, &owner);

            assert!(check_owner(&owner, &owner));
            assert!(require_transfer_authorized(env, &owner, &owner, 1).is_ok());
        });
    }

    #[test]
    fn supports_single_token_approved_operator() {
        with_contract(|env| {
            let owner = Address::generate(env);
            let operator = Address::generate(env);
            setup_token(env, 1, &owner);
            token_approval::save_approval(env, 1, &operator);

            assert!(check_single_token_approval(env, &operator, 1));
            assert!(require_transfer_authorized(env, &operator, &owner, 1).is_ok());
        });
    }

    #[test]
    fn supports_operator_for_all() {
        with_contract(|env| {
            let owner = Address::generate(env);
            let operator = Address::generate(env);
            setup_token(env, 1, &owner);
            operator_approval::save_operator(env, &owner, &operator);

            assert!(check_operator_for_all(env, &operator, &owner));
            assert!(require_transfer_authorized(env, &operator, &owner, 1).is_ok());
        });
    }

    #[test]
    fn supports_admin_override() {
        with_contract(|env| {
            let owner = Address::generate(env);
            let admin = Address::generate(env);
            setup_token(env, 1, &owner);
            owner_storage::save_owner(env, &admin);

            assert!(check_admin(env, &admin));
            assert!(require_transfer_authorized(env, &admin, &owner, 1).is_ok());
        });
    }

    #[test]
    fn rejects_unauthorized_callers() {
        with_contract(|env| {
            let owner = Address::generate(env);
            let stranger = Address::generate(env);
            setup_token(env, 1, &owner);

            assert_eq!(
                require_transfer_authorized(env, &stranger, &owner, 1),
                Err(Error::UnauthorizedTransfer)
            );
        });
    }
}
