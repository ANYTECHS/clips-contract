//! Reusable `RoyaltyInfo` struct (issue #1462).
//!
//! Stores royalty recipient information and the royalty percentage, in basis
//! points, applied to secondary sales of a ClipCash NFT.
//!
//! # Fields
//! - `recipient`   — wallet address that receives the royalty.
//! - `royalty_bps` — royalty percentage in basis points
//!                   (100 bps = 1 %, maximum 10 000 bps = 100 %).
//!
//! # Validation
//! [`validate_royalty_info`] checks that:
//! - `royalty_bps` is within `0..=MAX_ROYALTY_BPS`.
//! - `recipient` is not the contract's own address.
//!
//! # Example
//! ```ignore
//! use clips_nft::royalty_info_struct::{new_royalty_info, RoyaltyInfo};
//!
//! let info = new_royalty_info(&env, creator_address, 500)?;
//! assert_eq!(info.royalty_bps, 500);
//! ```

use soroban_sdk::{contracttype, Address, Env};

use crate::maximum_royalty::get_max_royalty_bps;
use crate::recipient_validator::validate_recipient;
use crate::storage_constants::MAX_ROYALTY_BPS;
use crate::types::Error;

/// Reusable royalty configuration: recipient wallet plus royalty percentage.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoyaltyInfo {
    /// Wallet address that receives the royalty.
    pub recipient: Address,
    /// Royalty percentage in basis points (0–10 000).
    pub royalty_bps: u32,
}

/// Validate a [`RoyaltyInfo`] value.
///
/// # Errors
/// - [`Error::InvalidBasisPoints`] — `royalty_bps` exceeds [`MAX_ROYALTY_BPS`].
/// - [`Error::RoyaltyTooHigh`] — `royalty_bps` exceeds the configured maximum.
/// - [`Error::InvalidRecipient`] — `recipient` is the contract itself.
pub fn validate_royalty_info(env: &Env, info: &RoyaltyInfo) -> Result<(), Error> {
    if info.royalty_bps > MAX_ROYALTY_BPS {
        return Err(Error::InvalidBasisPoints);
    }
    if info.royalty_bps > get_max_royalty_bps(env) {
        return Err(Error::RoyaltyTooHigh);
    }
    validate_recipient(env, &info.recipient)?;
    Ok(())
}

/// Convenience constructor that validates on creation.
pub fn new_royalty_info(
    env: &Env,
    recipient: Address,
    royalty_bps: u32,
) -> Result<RoyaltyInfo, Error> {
    let info = RoyaltyInfo {
        recipient,
        royalty_bps,
    };
    validate_royalty_info(env, &info)?;
    Ok(info)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maximum_royalty::set_max_royalty_bps;
    use crate::AtomicMintContract;
    use soroban_sdk::{testutils::Address as _, Address, Env};

    fn with_contract<F: FnOnce(&Env)>(f: F) {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(AtomicMintContract, ());
        env.as_contract(&contract_id, || f(&env));
    }

    #[test]
    fn accepts_valid_royalty_info() {
        with_contract(|env| {
            let info = RoyaltyInfo {
                recipient: Address::generate(env),
                royalty_bps: 500,
            };
            assert!(validate_royalty_info(env, &info).is_ok());
        });
    }

    #[test]
    fn rejects_bps_above_hard_limit() {
        with_contract(|env| {
            let info = RoyaltyInfo {
                recipient: Address::generate(env),
                royalty_bps: MAX_ROYALTY_BPS + 1,
            };
            assert_eq!(
                validate_royalty_info(env, &info),
                Err(Error::InvalidBasisPoints)
            );
        });
    }

    #[test]
    fn rejects_bps_above_configured_maximum() {
        with_contract(|env| {
            set_max_royalty_bps(env, 100).unwrap();
            let info = RoyaltyInfo {
                recipient: Address::generate(env),
                royalty_bps: 101,
            };
            assert_eq!(validate_royalty_info(env, &info), Err(Error::RoyaltyTooHigh));
        });
    }

    #[test]
    fn rejects_contract_self_as_recipient() {
        with_contract(|env| {
            let info = RoyaltyInfo {
                recipient: env.current_contract_address(),
                royalty_bps: 500,
            };
            assert_eq!(
                validate_royalty_info(env, &info),
                Err(Error::InvalidRecipient)
            );
        });
    }

    #[test]
    fn constructor_returns_struct_on_valid_input() {
        with_contract(|env| {
            let addr = Address::generate(env);
            let info = new_royalty_info(env, addr.clone(), 750).unwrap();
            assert_eq!(info.recipient, addr);
            assert_eq!(info.royalty_bps, 750);
        });
    }
}
