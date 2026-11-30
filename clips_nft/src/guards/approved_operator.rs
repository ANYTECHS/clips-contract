//! Approved operator guard (issue #1413).
//!
//! Reusable guard for validating whether an account has been approved to
//! operate on behalf of an NFT owner. Delegates to the authoritative
//! [`crate::operator_approval_guard`] implementation so single-token approvals
//! and operator-for-all approvals are evaluated consistently.
//!
//! # Acceptance criteria
//! - Retrieve approval information: [`approval_info`] / [`get_operator_approval`]
//! - Validate operator authorization: [`check_approved_operator`] / [`check_operator_approved`]
//! - Reject unauthorized operators: [`require_approved_operator`] / [`require_operator_approval`]
//! - Add operator guard tests: see `tests` module.

use soroban_sdk::{Address, Env};

use crate::operator_approval_guard::ApprovalType;
use crate::types::{Error, TokenId};

pub use crate::operator_approval_guard::{
    check_operator_approved, get_operator_approval, require_operator_approval,
    ApprovalType as OperatorApprovalType,
};

/// Retrieve approval information for `caller` acting for `owner` on `token_id`.
pub fn approval_info(
    env: &Env,
    caller: &Address,
    owner: &Address,
    token_id: TokenId,
) -> Option<ApprovalType> {
    crate::operator_approval_guard::get_operator_approval(env, caller, owner, token_id)
}

/// Read-only probe: return `true` when `caller` is an approved operator.
pub fn check_approved_operator(
    env: &Env,
    caller: &Address,
    owner: &Address,
    token_id: TokenId,
) -> bool {
    crate::operator_approval_guard::check_operator_approved(env, caller, owner, token_id)
}

/// Full guard: require `caller` to be an approved operator and require auth.
pub fn require_approved_operator(
    env: &Env,
    caller: &Address,
    owner: &Address,
    token_id: TokenId,
) -> Result<(), Error> {
    crate::operator_approval_guard::require_operator_approval(env, caller, owner, token_id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{operator_approval, token_approval, token_owner_storage, AtomicMintContract};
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
    fn approved_single_token_operator_passes() {
        with_contract(|env| {
            let owner = Address::generate(env);
            let operator = Address::generate(env);
            setup_token(env, 1, &owner);
            token_approval::save_approval(env, 1, &operator);

            assert!(check_approved_operator(env, &operator, &owner, 1));
            assert!(require_approved_operator(env, &operator, &owner, 1).is_ok());
            assert_eq!(
                approval_info(env, &operator, &owner, 1),
                Some(ApprovalType::SingleToken)
            );
        });
    }

    #[test]
    fn approved_for_all_operator_passes() {
        with_contract(|env| {
            let owner = Address::generate(env);
            let operator = Address::generate(env);
            setup_token(env, 1, &owner);
            operator_approval::save_operator(env, &owner, &operator);

            assert!(check_approved_operator(env, &operator, &owner, 1));
            assert_eq!(
                approval_info(env, &operator, &owner, 1),
                Some(ApprovalType::OperatorForAll)
            );
        });
    }

    #[test]
    fn unauthorized_operator_is_rejected() {
        with_contract(|env| {
            let owner = Address::generate(env);
            let other = Address::generate(env);
            setup_token(env, 1, &owner);

            assert!(!check_approved_operator(env, &other, &owner, 1));
            assert_eq!(approval_info(env, &other, &owner, 1), None);
            assert_eq!(
                require_approved_operator(env, &other, &owner, 1),
                Err(Error::Unauthorized)
            );
        });
    }
}
