//! Reusable `InvalidRoyalty` error (issue #1465).
//!
//! Returned whenever a royalty value exceeds the configured maximum. The
//! error carries a unique code (`311`) and is intended to be reused across
//! royalty configuration, minting and marketplace settlement flows.

use soroban_sdk::{contracterror, Env};

use crate::maximum_royalty;

/// Error returned when a royalty value exceeds the configured maximum.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum InvalidRoyaltyError {
    /// The royalty exceeds the configured maximum.
    InvalidRoyalty = 311,
}

impl InvalidRoyaltyError {
    /// Unique numeric code assigned in the centralized error registry.
    pub const CODE: u32 = 311;

    /// Machine-readable error name.
    pub const NAME: &'static str = "InvalidRoyalty";

    /// Module that owns this error in the centralized error registry.
    pub const MODULE: &'static str = "royalty_validation";

    /// Return the unique numeric code for this error.
    pub const fn code(self) -> u32 {
        Self::CODE
    }

    /// Return the machine-readable name for this error.
    pub const fn name(self) -> &'static str {
        Self::NAME
    }
}

/// Pure guard: return `Ok(())` when `within_max` is `true`, otherwise
/// [`InvalidRoyaltyError`]. Useful for callers that already validated the
/// royalty bound.
pub fn ensure_valid_royalty(within_max: bool) -> Result<(), InvalidRoyaltyError> {
    if within_max {
        Ok(())
    } else {
        Err(InvalidRoyaltyError::InvalidRoyalty)
    }
}

/// Ensure that `bps` does not exceed the configured maximum royalty.
///
/// Returns [`InvalidRoyaltyError`] when `bps` is above the maximum royalty
/// limit stored in contract configuration.
pub fn require_valid_royalty(env: &Env, bps: u32) -> Result<(), InvalidRoyaltyError> {
    ensure_valid_royalty(maximum_royalty::allowed_royalty_bps(env, bps))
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
    fn code_and_name_match_registry() {
        assert_eq!(InvalidRoyaltyError::CODE, 311);
        assert_eq!(InvalidRoyaltyError::InvalidRoyalty.code(), 311);
        assert_eq!(InvalidRoyaltyError::InvalidRoyalty.name(), "InvalidRoyalty");
        assert_eq!(InvalidRoyaltyError::MODULE, "royalty_validation");
    }

    #[test]
    fn error_is_copy() {
        let a = InvalidRoyaltyError::InvalidRoyalty;
        let b = a;
        assert_eq!(a, b);
    }

    #[test]
    fn ensure_valid_royalty_rejects_out_of_range() {
        assert!(ensure_valid_royalty(true).is_ok());
        assert_eq!(
            ensure_valid_royalty(false),
            Err(InvalidRoyaltyError::InvalidRoyalty)
        );
    }

    #[test]
    fn require_valid_royalty_uses_configured_maximum() {
        with_contract(|env| {
            crate::maximum_royalty::set_max_royalty_bps(env, 2_000).unwrap();

            assert!(require_valid_royalty(env, 2_000).is_ok());
            assert_eq!(
                require_valid_royalty(env, 2_001),
                Err(InvalidRoyaltyError::InvalidRoyalty)
            );
        });
    }
}
