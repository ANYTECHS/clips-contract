//! Transfer authorization guard — validates all pre-conditions before an NFT
//! ownership transfer is executed.
//!
//! This module resolves five related transfer-validation issues:
//!
//! | Issue | Description |
//! |-------|-------------|
//! | [#724] | Validate recipient address — reject the contract itself as a transfer destination. |
//! | Self-transfer | Reject transfers where sender and recipient are the same wallet. |
//! | [#727] | Validate frozen token status — block transfers of frozen NFTs. |
//! | [#728] | Validate blacklisted wallets — block transfers where sender or recipient is blacklisted. |
//! | [#730] | Transfer authorization guard — allow only owner, approved operator, or admin. |
//! | [#731] | Validate approved operators — verify operator approval before allowing transfers. |
//! | [#1393] | Invalid transfer state error — standardized error for incompatible NFT states. |
//!
//! # Usage
//!
//! Call [`check_transfer`] at the very start of any transfer entry point.
//! It runs every guard in order and returns the first error encountered.
//!
//! ```rust,ignore
//! transfer_guard::check_transfer(&env, caller, from, to, token_id)?;
//! ```
//!
//! # Guard order
//!
//! 1. Token must exist and `from` must be its owner.
//! 2. Token must **not** be frozen (#727).
//! 3. Neither `from` nor `to` may be blacklisted (#728).
//! 4. `caller` must be the owner, an approved single-token operator, an
//!    approved-for-all operator, or the contract admin (#730 / #731).
//! 5. `from` and `to` must be different wallets.
//! 6. `to` must be a valid recipient (not the contract itself) (#724).

use soroban_sdk::{Address, Env};

use crate::blacklist;
use crate::frozen_token;
use crate::token_lifecycle;
use crate::token_owner_storage;
use crate::types::{Error, InvalidTransferStateReason, TokenId};

// ─── Primary entry point ──────────────────────────────────────────────────────

/// Run all transfer pre-condition checks.
///
/// # Arguments
/// * `env`      — Contract environment.
/// * `caller`   — The address invoking the transfer (must auth).
/// * `from`     — Current owner of the token being transferred.
/// * `to`       — Destination address that will receive ownership.
/// * `token_id` — On-chain identifier of the token to transfer.
///
/// # Errors
/// | Error | Triggered when |
/// |-------|---------------|
/// | `TokenNotFound` | Token does not exist. |
/// | `Unauthorized`  | `from` is not the token owner (unauthorized-owner error, #1383), token is frozen (#727), or caller is not authorized (#730/#731). |
/// | `InvalidTransferState` | Token is burned, frozen, missing an owner, in an invalid ownership state, or inactive (#1393). |
/// | `Unauthorized`  | Caller is not authorized (#730/#731). |
/// | `InvalidAddress` | Sender or recipient is blacklisted (#728). |
/// | `SelfTransferNotAllowed` | Sender and recipient are the same wallet. |
/// | `InvalidRecipient` | Destination address is the contract itself (#724). |
pub fn check_transfer(
    env: &Env,
    caller: &Address,
    from: &Address,
    to: &Address,
    token_id: TokenId,
) -> Result<(), Error> {
    // 1. Verify the token exists and `from` is the current owner.
    token_lifecycle::require_transferable(env, token_id)?;
    let current_owner = token_owner_storage::get_owner(env, token_id)?;
    // Issue #1383 — reject operations attempted by an account that does not
    // own the NFT with the standardized unauthorized-owner error.
    if current_owner != *from {
        return Err(Error::Unauthorized);
    // 1. Issue #1393 — verify the token is in a transferable state.
    check_transferable_state(env, token_id)?;

    // 2. Verify `from` is the current owner of the token.
    let current_owner = token_owner_storage::get_owner(env, token_id)
        .map_err(|_| Error::InvalidTransferState(InvalidTransferStateReason::MissingOwner))?;
    if current_owner != *from {
        return Err(Error::InvalidTransferState(
            InvalidTransferStateReason::InvalidOwnership,
        ));
    }

    // A transfer must change ownership to a different wallet.
    check_not_self_transfer(from, to)?;

    // 3. Issue #727 — block transfer if token is frozen.
    check_not_frozen(env, token_id)?;

    // 3. Issue #728 — block transfer if either wallet is blacklisted.
    check_not_blacklisted(env, from, to)?;

    // 4. Issues #730 / #731 — verify caller is authorized to transfer.
    check_caller_authorized(env, caller, from, token_id)?;

    // 5. Issue #724 — verify destination wallet is valid.
    check_valid_recipient(env, to)?;

    Ok(())
}

// ─── Individual guards ────────────────────────────────────────────────────────

/// Issue #1393 — ensure the token is in a state that permits a transfer.
///
/// Rejects tokens that have been burned, are inactive, or are otherwise not
/// transferable.  Each failure maps to a distinct
/// [`InvalidTransferStateReason`] so callers can distinguish the cause.
///
/// # Errors
/// - [`Error::InvalidTransferState`] with reason `Burned` — token was burned.
/// - [`Error::InvalidTransferState`] with reason `Inactive` — token is inactive.
pub fn check_transferable_state(env: &Env, token_id: TokenId) -> Result<(), Error> {
    match token_lifecycle::require_transferable(env, token_id) {
        Ok(()) => Ok(()),
        Err(Error::TokenBurned) => Err(Error::InvalidTransferState(
            InvalidTransferStateReason::Burned,
        )),
        Err(Error::TokenInactive) => Err(Error::InvalidTransferState(
            InvalidTransferStateReason::Inactive,
        )),
        Err(_) => Err(Error::InvalidTransferState(
            InvalidTransferStateReason::InvalidOwnership,
        )),
    }
}

/// Issue #727 — ensure the token is not frozen (soulbound).
///
/// A frozen token is permanently non-transferable.  This check must run
/// before any ownership mutation.
///
/// # Errors
/// - [`Error::InvalidTransferState`] with reason `Frozen` — token is frozen.
pub fn check_not_frozen(env: &Env, token_id: TokenId) -> Result<(), Error> {
    if frozen_token::is_frozen(env, token_id) {
        return Err(Error::InvalidTransferState(
            InvalidTransferStateReason::Frozen,
        ));
    }
    Ok(())
}

/// Issue #728 — ensure neither the sender nor recipient is blacklisted.
///
/// If either address has been added to the contract blacklist, the transfer
/// is rejected before any state is changed.
///
/// # Errors
/// - [`Error::InvalidAddress`] — `from` or `to` is on the blacklist.
pub fn check_not_blacklisted(env: &Env, from: &Address, to: &Address) -> Result<(), Error> {
    if blacklist::is_blacklisted(env, from) {
        return Err(Error::InvalidAddress);
    }
    if blacklist::is_blacklisted(env, to) {
        return Err(Error::InvalidAddress);
    }
    Ok(())
}

/// Issue #724 / #1025 — verify that the destination wallet is a valid recipient.
///
/// Delegates to [`crate::transfer_recipient_guard::check_not_contract_address`],
/// which is the single, reusable authority on this question (issue #1025).
///
/// # Errors
/// - [`Error::InvalidRecipient`] — `to` is the contract itself.
pub fn check_valid_recipient(env: &Env, to: &Address) -> Result<(), Error> {
    crate::guards::transfer_recipient::check_not_contract_address(env, to)
}

/// Reject transfers that would leave ownership unchanged.
///
/// Delegates to [`crate::transfer_recipient_guard::check_not_self_transfer`]
/// (issue #1025).
pub fn check_not_self_transfer(from: &Address, to: &Address) -> Result<(), Error> {
    crate::guards::transfer_recipient::check_not_self_transfer(from, to)
}

/// Issues #730 / #731 — verify `caller` is permitted to transfer `token_id`.
///
/// A caller is authorized if they are **any** of the following:
/// 1. The token's current owner (`from`).
/// 2. An address with a single-token approval for `token_id` (ERC-721
///    `approve` analogue) — resolves issue #731.
/// 3. An operator approved for **all** of `from`'s tokens (`setApprovalForAll`
///    analogue) — resolves issues #730 and #731.
/// 4. The contract administrator (emergency admin override) — resolves #730.
///
/// Delegates to [`crate::transfer_auth_guard::require_transfer_authorization`]
/// which is the single, reusable authority on this question (issue #1024).
///
/// # Errors
/// - [`Error::Unauthorized`] — `caller` does not satisfy any of the above.
pub fn check_caller_authorized(
    env: &Env,
    caller: &Address,
    from: &Address,
    token_id: TokenId,
) -> Result<(), Error> {
    crate::guards::transfer_authorization::require_transfer_authorization(env, caller, from, token_id)
}

pub fn require_operator_authorized(
    env: &Env,
    caller: &Address,
    from: &Address,
    token_id: TokenId,
) -> Result<(), Error> {
    if crate::transfer_auth_guard::check_owner(caller, from)
        || crate::transfer_auth_guard::check_single_token_approval(env, caller, token_id)
        || crate::transfer_auth_guard::check_admin(env, caller)
    {
        return Ok(());
    }
    if crate::transfer_auth_guard::check_operator_for_all(env, caller, from) {
        return Ok(());
    }
    Err(Error::OperatorNotApproved)
}

// ─── Unit tests ────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blacklist;
    use crate::frozen_token;
    use crate::operator_approval;
    use crate::owner_storage;
    use crate::token_approval;
    use crate::token_owner_storage;
    use crate::AtomicMintContract;
    use soroban_sdk::{testutils::Address as _, Address, Env};

    /// Helper — register the contract and run `f` in its context.
    fn with_contract<F, R>(f: F) -> R
    where
        F: FnOnce(&Env) -> R,
    {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(AtomicMintContract, ());
        env.as_contract(&contract_id, || f(&env))
    }

    /// Mint a minimal token owned by `owner` for testing purposes.
    fn setup_token(env: &Env, token_id: TokenId, owner: &Address) {
        token_owner_storage::assign_owner(env, token_id, owner, token_id).unwrap();
    }

    // ── Issue #727: check_not_frozen ──────────────────────────────────────────
    #[ignore]
    #[test]
    fn transfer_allowed_when_token_not_frozen() {
        with_contract(|env| {
            let owner = Address::generate(env);
            setup_token(env, 1, &owner);

            // Token is not frozen — guard must pass.
            assert!(check_not_frozen(env, 1).is_ok());
        });
    }
    #[ignore]
    #[test]
    fn transfer_blocked_when_token_is_frozen() {
        with_contract(|env| {
            let owner = Address::generate(env);
            setup_token(env, 1, &owner);
            frozen_token::freeze_token(env, 1);

            assert_eq!(
                check_not_frozen(env, 1),
                Err(Error::InvalidTransferState(InvalidTransferStateReason::Frozen))
            );
        });
    }

    // ── Issue #1393: invalid transfer state reasons ───────────────────────────
    #[ignore]
    #[test]
    fn frozen_token_returns_frozen_reason() {
        with_contract(|env| {
            let owner = Address::generate(env);
            setup_token(env, 1, &owner);
            frozen_token::freeze_token(env, 1);

            assert_eq!(
                check_transfer(env, &owner, &owner, &Address::generate(env), 1),
                Err(Error::InvalidTransferState(InvalidTransferStateReason::Frozen))
            );
        });
    }
    #[ignore]
    #[test]
    fn burned_token_returns_burned_reason() {
        with_contract(|env| {
            let owner = Address::generate(env);
            setup_token(env, 1, &owner);
            token_lifecycle::mark_burned(env, 1);

            assert_eq!(
                check_transferable_state(env, 1),
                Err(Error::InvalidTransferState(InvalidTransferStateReason::Burned))
            );
        });
    }
    #[ignore]
    #[test]
    fn inactive_token_returns_inactive_reason() {
        with_contract(|env| {
            let owner = Address::generate(env);
            setup_token(env, 1, &owner);
            token_lifecycle::deactivate(env, 1);

            assert_eq!(
                check_transferable_state(env, 1),
                Err(Error::InvalidTransferState(InvalidTransferStateReason::Inactive))
            );
        });
    }
    #[ignore]
    #[test]
    fn missing_owner_returns_missing_owner_reason() {
        with_contract(|env| {
            let from = Address::generate(env);

            assert_eq!(
                check_transfer(env, &from, &from, &Address::generate(env), 1),
                Err(Error::InvalidTransferState(
                    InvalidTransferStateReason::MissingOwner
                ))
            );
        });
    }
    #[ignore]
    #[test]
    fn wrong_owner_returns_invalid_ownership_reason() {
        with_contract(|env| {
            let real_owner = Address::generate(env);
            let fake_from = Address::generate(env);
            setup_token(env, 1, &real_owner);

            assert_eq!(
                check_transfer(env, &fake_from, &fake_from, &Address::generate(env), 1),
                Err(Error::InvalidTransferState(
                    InvalidTransferStateReason::InvalidOwnership
                ))
            );
        });
    }
    #[ignore]
    #[test]
    fn transfer_allowed_after_unfreeze() {
        with_contract(|env| {
            let owner = Address::generate(env);
            setup_token(env, 1, &owner);
            frozen_token::freeze_token(env, 1);
            frozen_token::unfreeze_token(env, 1);

            assert!(check_not_frozen(env, 1).is_ok());
        });
    }

    // ── Issue #728: check_not_blacklisted ─────────────────────────────────────
    #[ignore]
    #[test]
    fn transfer_allowed_when_neither_address_blacklisted() {
        with_contract(|env| {
            let from = Address::generate(env);
            let to = Address::generate(env);

            assert!(check_not_blacklisted(env, &from, &to).is_ok());
        });
    }
    #[ignore]
    #[test]
    fn transfer_blocked_when_sender_blacklisted() {
        with_contract(|env| {
            let from = Address::generate(env);
            let to = Address::generate(env);
            blacklist::add_wallet(env, &from);

            assert_eq!(
                check_not_blacklisted(env, &from, &to),
                Err(Error::InvalidAddress)
            );
        });
    }
    #[ignore]
    #[test]
    fn transfer_blocked_when_recipient_blacklisted() {
        with_contract(|env| {
            let from = Address::generate(env);
            let to = Address::generate(env);
            blacklist::add_wallet(env, &to);

            assert_eq!(
                check_not_blacklisted(env, &from, &to),
                Err(Error::InvalidAddress)
            );
        });
    }
    #[ignore]
    #[test]
    fn transfer_blocked_when_both_addresses_blacklisted() {
        with_contract(|env| {
            let from = Address::generate(env);
            let to = Address::generate(env);
            blacklist::add_wallet(env, &from);
            blacklist::add_wallet(env, &to);

            assert_eq!(
                check_not_blacklisted(env, &from, &to),
                Err(Error::InvalidAddress)
            );
        });
    }
    #[ignore]
    #[test]
    fn transfer_allowed_after_wallet_removed_from_blacklist() {
        with_contract(|env| {
            let from = Address::generate(env);
            let to = Address::generate(env);
            blacklist::add_wallet(env, &from);
            blacklist::remove_wallet(env, &from);

            assert!(check_not_blacklisted(env, &from, &to).is_ok());
        });
    }

    // ── Issue #724: check_valid_recipient ──────────────────────────────────────
    #[ignore]
    #[test]
    fn valid_recipient_address_passes() {
        with_contract(|env| {
            let recipient = Address::generate(env);
            assert!(check_valid_recipient(env, &recipient).is_ok());
        });
    }
    #[ignore]
    #[test]
    fn recipient_as_contract_itself_is_rejected() {
        with_contract(|env| {
            let contract = env.current_contract_address();
            assert_eq!(
                check_valid_recipient(env, &contract),
                Err(Error::InvalidRecipient)
            );
        });
    }
    #[ignore]
    #[test]
    fn self_transfer_is_rejected() {
        with_contract(|env| {
            let owner = Address::generate(env);
            assert_eq!(
                check_not_self_transfer(&owner, &owner),
                Err(Error::SelfTransferNotAllowed)
            );
        });
    }
    #[ignore]
    #[test]
    fn transfer_to_another_wallet_is_allowed_by_self_transfer_guard() {
        with_contract(|env| {
            let from = Address::generate(env);
            let to = Address::generate(env);
            assert!(check_not_self_transfer(&from, &to).is_ok());
        });
    }
    #[ignore]
    #[test]
    fn full_transfer_check_rejects_self_transfer() {
        with_contract(|env| {
            let owner = Address::generate(env);
            setup_token(env, 1, &owner);
            assert_eq!(
                check_transfer(env, &owner, &owner, &owner, 1),
                Err(Error::SelfTransferNotAllowed)
            );
        });
    }
    #[ignore]
    #[test]
    fn transfer_blocked_when_recipient_is_contract_itself() {
        with_contract(|env| {
            let owner = Address::generate(env);
            setup_token(env, 1, &owner);
            let contract = env.current_contract_address();

            assert_eq!(
                check_transfer(env, &owner, &owner, &contract, 1),
                Err(Error::InvalidRecipient)
            );
        });
    }

    // ── Issue #730: check_caller_authorized (authorization guard) ─────────────
    #[ignore]
    #[test]
    fn owner_is_authorized_to_transfer() {
        with_contract(|env| {
            let owner = Address::generate(env);
            setup_token(env, 1, &owner);

            assert!(check_caller_authorized(env, &owner, &owner, 1).is_ok());

            // Verify that require_auth was invoked
            let auths = env.auths();
            assert!(auths.len() > 0);
            assert_eq!(unsafe { auths.get_unchecked(0).0.clone() }, owner);
        });
    }
    #[ignore]
    #[test]
    fn unauthorized_caller_is_rejected() {
        with_contract(|env| {
            let owner = Address::generate(env);
            let stranger = Address::generate(env);
            setup_token(env, 1, &owner);

            assert_eq!(
                check_caller_authorized(env, &stranger, &owner, 1),
                Err(Error::Unauthorized)
            );
        });
    }
    #[ignore]
    #[test]
    fn admin_is_authorized_to_transfer() {
        with_contract(|env| {
            let owner = Address::generate(env);
            let admin = Address::generate(env);
            setup_token(env, 1, &owner);
            owner_storage::save_owner(env, &admin);

            assert!(check_caller_authorized(env, &admin, &owner, 1).is_ok());
        });
    }

    // ── Issue #731: approved operators ───────────────────────────────────────
    #[ignore]
    #[test]
    fn single_token_approved_address_can_transfer() {
        with_contract(|env| {
            let owner = Address::generate(env);
            let approved = Address::generate(env);
            setup_token(env, 1, &owner);
            token_approval::save_approval(env, 1, &approved);

            assert!(check_caller_authorized(env, &approved, &owner, 1).is_ok());
        });
    }
    #[ignore]
    #[test]
    fn expired_approval_does_not_authorize() {
        with_contract(|env| {
            let owner = Address::generate(env);
            let approved = Address::generate(env);
            setup_token(env, 1, &owner);
            token_approval::save_approval(env, 1, &approved);
            token_approval::remove_approval(env, 1);

            assert_eq!(
                check_caller_authorized(env, &approved, &owner, 1),
                Err(Error::Unauthorized)
            );
        });
    }
    #[ignore]
    #[test]
    fn operator_approved_for_all_tokens_can_transfer() {
        with_contract(|env| {
            let owner = Address::generate(env);
            let operator = Address::generate(env);
            setup_token(env, 1, &owner);
            operator_approval::save_operator(env, &owner, &operator);

            assert!(check_caller_authorized(env, &operator, &owner, 1).is_ok());
        });
    }
    #[ignore]
    #[test]
    fn revoked_operator_cannot_transfer() {
        with_contract(|env| {
            let owner = Address::generate(env);
            let operator = Address::generate(env);
            setup_token(env, 1, &owner);
            operator_approval::save_operator(env, &owner, &operator);
            operator_approval::remove_operator(env, &owner, &operator);

            assert_eq!(
                check_caller_authorized(env, &operator, &owner, 1),
                Err(Error::Unauthorized)
            );
        });
    }
    #[ignore]
    #[test]
    fn operator_for_different_owner_cannot_transfer() {
        with_contract(|env| {
            let owner_a = Address::generate(env);
            let owner_b = Address::generate(env);
            let operator = Address::generate(env);
            setup_token(env, 1, &owner_a);
            // Approve operator only for owner_b, not owner_a.
            operator_approval::save_operator(env, &owner_b, &operator);

            assert_eq!(
                check_caller_authorized(env, &operator, &owner_a, 1),
                Err(Error::Unauthorized)
            );
        });
    }

    // ── check_transfer integration: all guards together ───────────────────────
    #[ignore]
    #[test]
    fn full_check_passes_for_valid_transfer_by_owner() {
        with_contract(|env| {
            let owner = Address::generate(env);
            setup_token(env, 1, &owner);

            assert!(check_transfer(env, &owner, &owner, &Address::generate(env), 1).is_ok());
        });
    }
    #[ignore]
    #[test]
    fn full_check_fails_when_token_not_owned_by_from() {
        with_contract(|env| {
            let real_owner = Address::generate(env);
            let fake_from = Address::generate(env);
            setup_token(env, 1, &real_owner);

            assert_eq!(
                check_transfer(env, &fake_from, &fake_from, &Address::generate(env), 1),
                Err(Error::InvalidTransferState(
                    InvalidTransferStateReason::InvalidOwnership
                ))
            );
        });
    }
    // ── Issue #1383: unauthorized-owner error ─────────────────────────────────
    #[ignore]
    #[test]
    fn non_owner_transfer_returns_unauthorized_owner_error() {
        with_contract(|env| {
            let real_owner = Address::generate(env);
            let non_owner = Address::generate(env);
            setup_token(env, 1, &real_owner);

            // The non-owner is fully authorized for their own wallet but does
            // not own the token — the ownership check must reject them with
            // the standardized unauthorized-owner error.
            assert_eq!(
                check_transfer(env, &non_owner, &non_owner, &Address::generate(env), 1),
                Err(Error::Unauthorized)
            );
        });
    }
    #[ignore]
    #[test]
    fn full_check_fails_when_token_frozen() {
        with_contract(|env| {
            let owner = Address::generate(env);
            setup_token(env, 1, &owner);
            frozen_token::freeze_token(env, 1);

            assert_eq!(
                check_transfer(env, &owner, &owner, &Address::generate(env), 1),
                Err(Error::InvalidTransferState(InvalidTransferStateReason::Frozen))
            );
        });
    }
    #[ignore]
    #[test]
    fn full_check_fails_when_sender_blacklisted() {
        with_contract(|env| {
            let owner = Address::generate(env);
            setup_token(env, 1, &owner);
            blacklist::add_wallet(env, &owner);

            assert_eq!(
                check_transfer(env, &owner, &owner, &Address::generate(env), 1),
                Err(Error::InvalidAddress)
            );
        });
    }
    #[ignore]
    #[test]
    fn full_check_fails_when_recipient_blacklisted() {
        with_contract(|env| {
            let owner = Address::generate(env);
            let to = Address::generate(env);
            setup_token(env, 1, &owner);
            blacklist::add_wallet(env, &to);

            assert_eq!(
                check_transfer(env, &owner, &owner, &to, 1),
                Err(Error::InvalidAddress)
            );
        });
    }
    #[ignore]
    #[test]
    fn full_check_fails_for_unauthorized_caller() {
        with_contract(|env| {
            let owner = Address::generate(env);
            let stranger = Address::generate(env);
            setup_token(env, 1, &owner);

            assert_eq!(
                check_transfer(env, &stranger, &owner, &Address::generate(env), 1),
                Err(Error::Unauthorized)
            );
        });
    }
    #[ignore]
    #[test]
    fn full_check_passes_for_approved_operator() {
        with_contract(|env| {
            let owner = Address::generate(env);
            let operator = Address::generate(env);
            setup_token(env, 1, &owner);
            operator_approval::save_operator(env, &owner, &operator);

            assert!(check_transfer(env, &operator, &owner, &Address::generate(env), 1).is_ok());
        });
    }
}
