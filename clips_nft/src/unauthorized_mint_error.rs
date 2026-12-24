//! Reusable `UnauthorizedMint` error (issue #1466).
//!
//! Returned whenever the caller is not allowed to mint. The error carries a
//! unique code (`312`) and is intended to be reused across every minting
//! entry point that enforces caller authorization.

use soroban_sdk::{contracterror, Env, Address};

use crate::types::DataKey;

/// Error returned when the caller is not allowed to mint.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum UnauthorizedMintError {
    /// The caller is not allowed to mint.
    UnauthorizedMint = 312,
}

impl UnauthorizedMintError {
    /// Unique numeric code assigned in the centralized error registry.
    pub const CODE: u32 = 312;

    /// Machine-readable error name.
    pub const NAME: &'static str = "UnauthorizedMint";

    /// Module that owns this error in the centralized error registry.
    pub const MODULE: &'static str = "minting";

    /// Return the unique numeric code for this error.
    pub const fn code(self) -> u32 {
        Self::CODE
    }

    /// Return the machine-readable name for this error.
    pub const fn name(self) -> &'static str {
        Self::NAME
    }
}

/// Pure guard: return `Ok(())` when `authorized` is `true`, otherwise
/// [`UnauthorizedMintError`]. Useful for callers that already resolved mint
/// authorization.
pub fn ensure_authorized_mint(authorized: bool) -> Result<(), UnauthorizedMintError> {
    if authorized {
        Ok(())
    } else {
        Err(UnauthorizedMintError::UnauthorizedMint)
    }
}

/// Ensure that `caller` is allowed to mint.
///
/// Returns [`UnauthorizedMintError`] when the caller is neither the contract
/// owner nor an approved minter. This is the reusable check used across
/// minting entry points.
pub fn require_authorized_mint(env: &Env, caller: &Address) -> Result<(), UnauthorizedMintError> {
    ensure_authorized_mint(is_mint_authorized(env, caller))
}

/// Return `true` when `caller` is allowed to mint.
fn is_mint_authorized(env: &Env, caller: &Address) -> bool {
    let is_owner = env
        .storage()
        .instance()
        .get::<DataKey, Address>(&DataKey::Admin)
        .map(|admin| admin == *caller)
        .unwrap_or(false);
    if is_owner {
        return true;
    }
    env.storage()
        .persistent()
        .get::<DataKey, Address>(&DataKey::ApprovedMinter(caller.clone()))
        .map(|approved| approved == *caller)
        .unwrap_or(false)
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
    fn code_and_name_match_registry() {
        assert_eq!(UnauthorizedMintError::CODE, 312);
        assert_eq!(UnauthorizedMintError::UnauthorizedMint.code(), 312);
        assert_eq!(UnauthorizedMintError::UnauthorizedMint.name(), "UnauthorizedMint");
        assert_eq!(UnauthorizedMintError::MODULE, "minting");
    }

    #[test]
    fn error_is_copy() {
        let a = UnauthorizedMintError::UnauthorizedMint;
        let b = a;
        assert_eq!(a, b);
    }

    #[test]
    fn ensure_authorized_mint_rejects_unauthorized_caller() {
        assert!(ensure_authorized_mint(true).is_ok());
        assert_eq!(
            ensure_authorized_mint(false),
            Err(UnauthorizedMintError::UnauthorizedMint)
        );
    }

    #[test]
    fn require_authorized_mint_rejects_non_minter() {
        with_contract(|env| {
            let stranger = Address::generate(env);
            assert_eq!(
                require_authorized_mint(env, &stranger),
                Err(UnauthorizedMintError::UnauthorizedMint)
            );
        });
    }
}
