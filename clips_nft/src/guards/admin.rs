//! Reusable administrator authorization guard (issues #1091, #1410, #1471).
//!
//! AdminGuard is a read-only adapter for guard composition. Use
//! require_admin_for_context at protected entry points when a signed
//! authorization check is required.

use crate::guard_interface::{Guard, GuardContext};
use crate::guard_result::GuardResult;
use crate::types::Error;

pub use crate::admin_access_control_guard::{
    check_caller_is_admin, get_configured_admin, require_admin,
};

/// Read-only guard that accepts the configured administrator or a registered
/// multi-administrator.
#[derive(Clone, Copy, Debug, Default)]
pub struct AdminGuard;

impl Guard for AdminGuard {
    fn execute(&self, ctx: &GuardContext) -> GuardResult {
        match get_configured_admin(&ctx.env) {
            Err(_) => GuardResult::Fail(Error::NotInitialized),
            Ok(_) if check_caller_is_admin(&ctx.env, &ctx.caller) => GuardResult::Pass,
            Ok(_) => GuardResult::Fail(Error::Unauthorized),
        }
    }

    fn name(&self) -> &'static str {
        "admin_guard"
    }
}

/// Require an authenticated administrator for the operation represented by
/// ctx. Unlike AdminGuard::execute, this helper also calls require_auth.
pub fn require_admin_for_context(ctx: &GuardContext) -> Result<(), Error> {
    require_admin(&ctx.env, &ctx.caller)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::administrator_storage;
    use crate::guard_interface::GuardContext;
    use crate::types::DataKey;
    use crate::AtomicMintContract;
    use soroban_sdk::{testutils::Address as _, Address, Env};

    fn with_contract<F: FnOnce(&Env)>(f: F) {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(AtomicMintContract, ());
        env.as_contract(&contract_id, || f(&env));
    }

    #[test]
    fn allows_primary_admin() {
        with_contract(|env| {
            let admin = Address::generate(env);
            env.storage().instance().set(&DataKey::Admin, &admin);
            let ctx = GuardContext::new(env.clone(), admin);
            assert_eq!(AdminGuard.execute(&ctx), GuardResult::Pass);
            assert_eq!(require_admin_for_context(&ctx), Ok(()));
        });
    }

    #[test]
    fn allows_registered_multi_admin() {
        with_contract(|env| {
            let primary = Address::generate(env);
            let additional = Address::generate(env);
            env.storage().instance().set(&DataKey::Admin, &primary);
            administrator_storage::add_admin(env, &additional);
            let ctx = GuardContext::new(env.clone(), additional);
            assert_eq!(AdminGuard.execute(&ctx), GuardResult::Pass);
            assert_eq!(require_admin_for_context(&ctx), Ok(()));
        });
    }

    #[test]
    fn rejects_non_admin_and_uninitialized_contract() {
        with_contract(|env| {
            let stranger = Address::generate(env);
            let ctx = GuardContext::new(env.clone(), stranger.clone());
            assert_eq!(
                AdminGuard.execute(&ctx),
                GuardResult::Fail(Error::NotInitialized)
            );

            let primary = Address::generate(env);
            env.storage().instance().set(&DataKey::Admin, &primary);
            let ctx = GuardContext::new(env.clone(), stranger);
            assert_eq!(
                AdminGuard.execute(&ctx),
                GuardResult::Fail(Error::Unauthorized)
            );
            assert_eq!(require_admin_for_context(&ctx), Err(Error::Unauthorized));
        });
    }
}
