//! Platform revenue storage (issue #1543).
//!
//! Tracks cumulative platform revenue generated from fees.
//!
//! # Storage
//! Key: `DataKey::PlatformRevenue` (instance storage)
//! Value: `i128` — total revenue in the smallest asset unit.
//!
//! # Acceptance criteria
//! - **Save revenue**: [`save_platform_revenue`] overwrites the stored total.
//! - **Update revenue**: [`update_platform_revenue`] adds a fee delta to the
//!   stored total, rejecting overflow instead of wrapping.
//! - **Read revenue**: [`get_platform_revenue`] returns the stored total
//!   (defaults to `0` when nothing has been saved yet).

use soroban_sdk::Env;

use crate::types::{DataKey, Error};

/// Overwrite the stored platform revenue with `amount`.
pub fn save_platform_revenue(env: &Env, amount: i128) {
    env.storage()
        .instance()
        .set(&DataKey::PlatformRevenue, &amount);
}

/// Add `delta` to the current platform revenue total.
///
/// # Errors
/// Returns [`Error::RoyaltyOverflow`] if the addition would overflow `i128`.
/// The stored value is left unchanged on error.
pub fn update_platform_revenue(env: &Env, delta: i128) -> Result<i128, Error> {
    let current = get_platform_revenue(env);
    let next = current.checked_add(delta).ok_or(Error::RoyaltyOverflow)?;
    env.storage()
        .instance()
        .set(&DataKey::PlatformRevenue, &next);
    Ok(next)
}

/// Return the current cumulative platform revenue (defaults to `0`).
pub fn get_platform_revenue(env: &Env) -> i128 {
    env.storage()
        .instance()
        .get(&DataKey::PlatformRevenue)
        .unwrap_or(0)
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
    fn read_revenue_defaults_to_zero() {
        with_contract(|env| {
            assert_eq!(get_platform_revenue(env), 0);
        });
    }

    #[test]
    fn save_revenue_persists_amount() {
        with_contract(|env| {
            save_platform_revenue(env, 500);
            assert_eq!(get_platform_revenue(env), 500);
        });
    }

    #[test]
    fn save_revenue_overwrites_previous_amount() {
        with_contract(|env| {
            save_platform_revenue(env, 500);
            save_platform_revenue(env, 900);
            assert_eq!(get_platform_revenue(env), 900);
        });
    }

    #[test]
    fn update_revenue_accumulates() {
        with_contract(|env| {
            save_platform_revenue(env, 500);
            assert_eq!(update_platform_revenue(env, 250), Ok(750));
            assert_eq!(get_platform_revenue(env), 750);
        });
    }

    #[test]
    fn update_revenue_overflows_safely() {
        with_contract(|env| {
            save_platform_revenue(env, i128::MAX);
            assert_eq!(
                update_platform_revenue(env, 1),
                Err(Error::RoyaltyOverflow)
            );
            assert_eq!(get_platform_revenue(env), i128::MAX);
        });
    }
}
