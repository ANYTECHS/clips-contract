//! Transfer recipient guard (issue #1420).
//!
//! Reusable guard that validates the recipient before an NFT transfer is
//! executed. Delegates to the authoritative [`crate::transfer_recipient_guard`]
//! implementation and integrates with existing recipient validation in
//! [`crate::transfer_guard`].
//!
//! # Acceptance criteria
//! - Reject invalid recipient addresses: [`check_not_contract_address`]
//! - Prevent transfers to prohibited recipients: [`check_not_blacklisted`]
//! - Prevent self-transfers: [`check_not_self_transfer`]
//! - Integrate with existing recipient validation: [`check_recipient`]
//! - Add unit tests: see `tests` module.

use soroban_sdk::{Address, Env};

use crate::types::Error;

pub use crate::transfer_recipient_guard::{
    check_not_blacklisted, check_not_contract_address, check_not_self_transfer, check_recipient,
};

/// Full recipient validation before an NFT transfer executes.
pub fn require_valid_recipient(env: &Env, from: &Address, to: &Address) -> Result<(), Error> {
    crate::transfer_recipient_guard::check_recipient(env, from, to)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{blacklist, AtomicMintContract};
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

    #[test]
    fn valid_recipient_passes() {
        with_contract(|env| {
            let from = Address::generate(env);
            let to = Address::generate(env);

            assert!(require_valid_recipient(env, &from, &to).is_ok());
        });
    }

    #[test]
    fn rejects_invalid_recipient_address() {
        with_contract(|env| {
            let from = Address::generate(env);
            let contract = env.current_contract_address();

            assert_eq!(
                check_not_contract_address(env, &contract),
                Err(Error::InvalidRecipient)
            );
            assert_eq!(
                require_valid_recipient(env, &from, &contract),
                Err(Error::InvalidRecipient)
            );
        });
    }

    #[test]
    fn prevents_transfers_to_prohibited_recipients() {
        with_contract(|env| {
            let from = Address::generate(env);
            let to = Address::generate(env);
            blacklist::add_wallet(env, &to);

            assert_eq!(check_not_blacklisted(env, &to), Err(Error::InvalidAddress));
            assert_eq!(
                require_valid_recipient(env, &from, &to),
                Err(Error::InvalidAddress)
            );
        });
    }

    #[test]
    fn prevents_self_transfers() {
        with_contract(|env| {
            let from = Address::generate(env);

            assert_eq!(
                check_not_self_transfer(&from, &from),
                Err(Error::SelfTransferNotAllowed)
            );
            assert_eq!(
                require_valid_recipient(env, &from, &from),
                Err(Error::SelfTransferNotAllowed)
            );
        });
    }
}
