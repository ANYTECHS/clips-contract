//! Treasury wallet storage.
//!
//! Stores the treasury wallet responsible for receiving platform fees.
//!
//! # Storage
//! Key: `StorageKey::TreasuryWallet` (instance storage)
//!
//! This module is a thin compatibility layer that delegates to the
//! centralized storage module (`crate::storage::treasury_wallet`).

use soroban_sdk::{Address, Env};

/// Save the treasury wallet. Overwrites any existing value (also used for updates).
pub fn set_treasury_wallet(env: &Env, wallet: &Address) {
    crate::storage::treasury_wallet::set_treasury_wallet(env, wallet);
}

/// Return the treasury wallet, or `None` if not set.
pub fn get_treasury_wallet(env: &Env) -> Option<Address> {
    crate::storage::treasury_wallet::get_treasury_wallet(env)
}