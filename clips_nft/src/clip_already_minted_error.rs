//! Reusable `ClipAlreadyMinted` error (issue #1464).
//!
//! Returned whenever an existing Clip is minted again. The error carries a
//! unique code (`310`) and is intended to be reused across every minting
//! module: single mint, batch mint and any clip-ID indexed flow.

use soroban_sdk::{contracterror, Env};

use crate::clip_id_storage;

/// Error returned when an existing Clip is minted again.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ClipAlreadyMintedError {
    /// The clip has already been minted.
    ClipAlreadyMinted = 310,
}

impl ClipAlreadyMintedError {
    /// Unique numeric code assigned in the centralized error registry.
    pub const CODE: u32 = 310;

    /// Machine-readable error name.
    pub const NAME: &'static str = "ClipAlreadyMinted";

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

/// Pure guard: return `Ok(())` when `already_minted` is `false`, otherwise
/// [`ClipAlreadyMintedError`]. Useful for callers that already know the
/// mint state.
pub fn ensure_clip_not_minted(already_minted: bool) -> Result<(), ClipAlreadyMintedError> {
    if already_minted {
        Err(ClipAlreadyMintedError::ClipAlreadyMinted)
    } else {
        Ok(())
    }
}

/// Ensure that `clip_id` has not been minted yet.
///
/// Returns [`ClipAlreadyMintedError`] when the clip-ID index already maps
/// `clip_id` to a token. This is the reusable check used across minting
/// modules before any write.
pub fn require_clip_not_minted(env: &Env, clip_id: u32) -> Result<(), ClipAlreadyMintedError> {
    ensure_clip_not_minted(clip_id_storage::is_clip_mapped(env, clip_id))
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
        assert_eq!(ClipAlreadyMintedError::CODE, 310);
        assert_eq!(ClipAlreadyMintedError::ClipAlreadyMinted.code(), 310);
        assert_eq!(
            ClipAlreadyMintedError::ClipAlreadyMinted.name(),
            "ClipAlreadyMinted"
        );
        assert_eq!(ClipAlreadyMintedError::MODULE, "minting");
    }

    #[test]
    fn error_is_copy() {
        let a = ClipAlreadyMintedError::ClipAlreadyMinted;
        let b = a;
        assert_eq!(a, b);
    }

    #[test]
    fn ensure_clip_not_minted_rejects_existing_clips() {
        assert_eq!(
            ensure_clip_not_minted(true),
            Err(ClipAlreadyMintedError::ClipAlreadyMinted)
        );
        assert!(ensure_clip_not_minted(false).is_ok());
    }

    #[test]
    fn require_clip_not_minted_uses_clip_id_index() {
        with_contract(|env| {
            // Unmapped clip -> reusable guard reports OK.
            assert!(require_clip_not_minted(env, 7).is_ok());

            clip_id_storage::save_clip_id(env, 1, 7).unwrap();

            // Minting the same clip again -> ClipAlreadyMinted.
            assert_eq!(
                require_clip_not_minted(env, 7),
                Err(ClipAlreadyMintedError::ClipAlreadyMinted)
            );
        });
    }
}
