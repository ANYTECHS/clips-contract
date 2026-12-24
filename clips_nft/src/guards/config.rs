//! Configuration update guard — restrict configuration updates to authorized
//! owners and administrators (issue #1146, #1521).
//!
//! This guard module re-exports [`crate::config_guard`] as part of the
//! centralized [`crate::guards`] framework.
//!
//! Configuration setters should use these helpers to enforce that only the
//! contract owner or an authorized administrator may modify configuration
//! values. Unauthorized callers receive an unauthorized error.

pub use crate::config_guard::{
    guard_config_update, is_config_authorized, require_config_admin, require_config_owner,
    validate_config,
};

/// Convenience wrapper that validates the configuration payload and then
/// enforces owner/admin authorization before allowing an update.
///
/// Returns an unauthorized error if the caller is neither the owner nor an
/// authorized administrator, or a validation error if the configuration is
/// invalid.
pub fn guard_config_update_with_validation(
    env: &soroban_sdk::Env,
    caller: &soroban_sdk::Address,
    config: &crate::config_guard::ConfigUpdate,
) -> Result<(), crate::config_guard::ConfigGuardError> {
    validate_config(config)?;
    guard_config_update(env, caller)
}