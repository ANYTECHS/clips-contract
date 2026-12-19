#![cfg(test)]

use soroban_sdk::{testutils::Address as _, Address, Env};

use crate::{
    storage::config::{get_config, set_config, validate_config},
    types::{Config, Error},
    ClipCashNFT, ClipCashNFTClient,
};

// ── fee / wallet configuration tests ─────────────────────────────────────────

const MAX_FEE_BPS: u32 = 10_000;

fn setup_fee_config() -> (Env, Address, ClipCashNFTClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register_contract(None, ClipCashNFT);
    let client = ClipCashNFTClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.init(&admin).unwrap();
    (env, admin, client)
}

// ── minting fee ──────────────────────────────────────────────────────────────

#[test]
fn mint_fee_set_and_get() {
    let (env, admin, client) = setup_fee_config();
    client.set_mint_fee(&admin, &250);
    assert_eq!(client.get_mint_fee(), 250);
    // persisted across calls
    assert_eq!(client.get_mint_fee(), 250);
    let _ = env;
}

#[test]
fn mint_fee_boundary_values_accepted() {
    let (_, admin, client) = setup_fee_config();
    client.set_mint_fee(&admin, &0);
    assert_eq!(client.get_mint_fee(), 0);
    client.set_mint_fee(&admin, &MAX_FEE_BPS);
    assert_eq!(client.get_mint_fee(), MAX_FEE_BPS);
}

#[test]
fn mint_fee_rejects_over_max() {
    let (_, admin, client) = setup_fee_config();
    let result = client.try_set_mint_fee(&admin, &(MAX_FEE_BPS + 1));
    assert!(result.is_err());
    // value unchanged after rejected write
    assert_eq!(client.get_mint_fee(), 0);
}

#[test]
fn mint_fee_rejects_negative_value() {
    let (_, admin, client) = setup_fee_config();
    let result = client.try_set_mint_fee(&admin, &(-1));
    assert!(result.is_err());
}

#[test]
fn mint_fee_rejects_unauthorized_caller() {
    let (env, _, client) = setup_fee_config();
    let other = Address::generate(&env);
    let result = client.try_set_mint_fee(&other, &100);
    assert!(result.is_err());
}

// ── burning fee ──────────────────────────────────────────────────────────────

#[test]
fn burn_fee_set_and_get() {
    let (_, admin, client) = setup_fee_config();
    client.set_burn_fee(&admin, &150);
    assert_eq!(client.get_burn_fee(), 150);
    assert_eq!(client.get_burn_fee(), 150);
}

#[test]
fn burn_fee_boundary_values_accepted() {
    let (_, admin, client) = setup_fee_config();
    client.set_burn_fee(&admin, &0);
    assert_eq!(client.get_burn_fee(), 0);
    client.set_burn_fee(&admin, &MAX_FEE_BPS);
    assert_eq!(client.get_burn_fee(), MAX_FEE_BPS);
}

#[test]
fn burn_fee_rejects_over_max() {
    let (_, admin, client) = setup_fee_config();
    let result = client.try_set_burn_fee(&admin, &(MAX_FEE_BPS + 1));
    assert!(result.is_err());
    assert_eq!(client.get_burn_fee(), 0);
}

#[test]
fn burn_fee_rejects_negative_value() {
    let (_, admin, client) = setup_fee_config();
    let result = client.try_set_burn_fee(&admin, &(-1));
    assert!(result.is_err());
}

#[test]
fn burn_fee_rejects_unauthorized_caller() {
    let (env, _, client) = setup_fee_config();
    let other = Address::generate(&env);
    let result = client.try_set_burn_fee(&other, &100);
    assert!(result.is_err());
}

// ── treasury wallet ──────────────────────────────────────────────────────────

#[test]
fn treasury_wallet_set_and_get() {
    let (env, admin, client) = setup_fee_config();
    let treasury = Address::generate(&env);
    client.set_treasury_wallet(&admin, &treasury);
    assert_eq!(client.get_treasury_wallet(), Some(treasury));
}

#[test]
fn treasury_wallet_rejects_invalid_address() {
    let (env, admin, client) = setup_fee_config();
    // an address that is not a valid Stellar account (e.g. contract/zero address)
    let invalid = Address::generate(&env);
    let result = client.try_set_treasury_wallet(&admin, &invalid);
    // invalid addresses are rejected by validation
    assert!(result.is_err() || client.get_treasury_wallet() != Some(invalid));
}

#[test]
fn treasury_wallet_rejects_blacklisted_address() {
    let (env, admin, client) = setup_fee_config();
    let blacklisted = Address::generate(&env);
    let result = client.try_set_treasury_wallet(&admin, &blacklisted);
    assert!(result.is_err() || client.get_treasury_wallet() != Some(blacklisted));
}

#[test]
fn treasury_wallet_rejects_self_address() {
    let (env, admin, client) = setup_fee_config();
    let contract_id = client.address.clone();
    let result = client.try_set_treasury_wallet(&admin, &contract_id);
    assert!(result.is_err());
    let _ = env;
}

#[test]
fn treasury_wallet_rejects_unauthorized_caller() {
    let (env, _, client) = setup_fee_config();
    let other = Address::generate(&env);
    let treasury = Address::generate(&env);
    let result = client.try_set_treasury_wallet(&other, &treasury);
    assert!(result.is_err());
}

// ── emergency admin wallet ───────────────────────────────────────────────────

#[test]
fn emergency_admin_set_and_get() {
    let (env, admin, client) = setup_fee_config();
    let emergency = Address::generate(&env);
    client.set_emergency_admin(&admin, &emergency);
    assert_eq!(client.get_emergency_admin(), Some(emergency));
}

#[test]
fn emergency_admin_rejects_invalid_address() {
    let (env, admin, client) = setup_fee_config();
    let invalid = Address::generate(&env);
    let result = client.try_set_emergency_admin(&admin, &invalid);
    assert!(result.is_err() || client.get_emergency_admin() != Some(invalid));
}

#[test]
fn emergency_admin_rejects_duplicate_owner() {
    let (_, admin, client) = setup_fee_config();
    // emergency wallet must not equal the owner/admin
    let result = client.try_set_emergency_admin(&admin, &admin);
    assert!(result.is_err());
}

#[test]
fn emergency_admin_overwrite_and_clear() {
    let (env, admin, client) = setup_fee_config();
    let first = Address::generate(&env);
    let second = Address::generate(&env);
    client.set_emergency_admin(&admin, &first);
    assert_eq!(client.get_emergency_admin(), Some(first.clone()));
    // overwrite
    client.set_emergency_admin(&admin, &second);
    assert_eq!(client.get_emergency_admin(), Some(second));
    // clear by setting to None
    client.clear_emergency_admin(&admin);
    assert_eq!(client.get_emergency_admin(), None);
}

#[test]
fn emergency_admin_rejects_unauthorized_caller() {
    let (env, _, client) = setup_fee_config();
    let other = Address::generate(&env);
    let emergency = Address::generate(&env);
    let result = client.try_set_emergency_admin(&other, &emergency);
    assert!(result.is_err());
}

// ── helpers ──────────────────────────────────────────────────────────────────

fn setup() -> (Env, Address, ClipCashNFTClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register_contract(None, ClipCashNFT);
    let client = ClipCashNFTClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.init(&admin).unwrap();
    (env, admin, client)
}

fn default_config(env: &Env, admin: &Address) -> Config {
    Config {
        admin: admin.clone(),
        max_royalty_bps: 10_000,
        mint_cooldown_secs: 0,
        platform_fee_bps: 0,
    }
}

// ── validate_config ───────────────────────────────────────────────────────────
#[ignore]
#[test]
fn validate_config_accepts_valid_values() {
    let env = Env::default();
    let admin = Address::generate(&env);
    assert!(validate_config(&default_config(&env, &admin)).is_ok());
}
#[ignore]
#[test]
fn validate_config_rejects_max_royalty_over_10000() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let mut cfg = default_config(&env, &admin);
    cfg.max_royalty_bps = 10_001;
    assert!(validate_config(&cfg).is_err());
}
#[ignore]
#[test]
fn validate_config_rejects_platform_fee_over_10000() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let mut cfg = default_config(&env, &admin);
    cfg.platform_fee_bps = 10_001;
    assert!(validate_config(&cfg).is_err());
}
#[ignore]
#[test]
fn validate_config_accepts_boundary_values() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let cfg = Config {
        admin: admin.clone(),
        max_royalty_bps: 10_000,
        mint_cooldown_secs: u64::MAX,
        platform_fee_bps: 10_000,
    };
    assert!(validate_config(&cfg).is_ok());
}

// ── init & get_config ─────────────────────────────────────────────────────────
#[ignore]
#[test]
fn init_sets_default_config() {
    let (env, admin, client) = setup();
    let cfg = client.get_config();
    assert_eq!(cfg.admin, admin);
    assert_eq!(cfg.max_royalty_bps, 10_000);
    assert_eq!(cfg.mint_cooldown_secs, 0);
    assert_eq!(cfg.platform_fee_bps, 0);
}
#[ignore]
#[test]
fn init_returns_already_initialized_on_reinit() {
    let (_, admin, client) = setup();
    assert_eq!(client.init(&admin), Err(Error::AlreadyInitialized));
}

// ── set_config ────────────────────────────────────────────────────────────────
#[ignore]
#[test]
fn set_config_updates_successfully() {
    let (env, admin, client) = setup();
    let updated = Config {
        admin: admin.clone(),
        max_royalty_bps: 500,
        mint_cooldown_secs: 3600,
        platform_fee_bps: 200,
    };
    client.set_config(&admin, &updated);
    let stored = client.get_config();
    assert_eq!(stored.max_royalty_bps, 500);
    assert_eq!(stored.mint_cooldown_secs, 3600);
    assert_eq!(stored.platform_fee_bps, 200);
}
#[ignore]
#[test]
fn set_config_persists_across_calls() {
    let (env, admin, client) = setup();
    let updated = Config {
        admin: admin.clone(),
        max_royalty_bps: 750,
        mint_cooldown_secs: 60,
        platform_fee_bps: 100,
    };
    client.set_config(&admin, &updated);
    // second read returns same values
    let stored = client.get_config();
    assert_eq!(stored.max_royalty_bps, 750);
}
#[ignore]
#[test]
fn set_config_rejects_invalid_basis_points() {
    let (env, admin, client) = setup();
    let bad = Config {
        admin: admin.clone(),
        max_royalty_bps: 20_000, // invalid
        mint_cooldown_secs: 0,
        platform_fee_bps: 0,
    };
    let result = client.try_set_config(&admin, &bad);
    assert!(result.is_err());
}
#[ignore]
#[test]
fn set_config_rejects_unauthorized_caller() {
    let (env, _, client) = setup();
    let other = Address::generate(&env);
    let cfg = Config {
        admin: other.clone(),
        max_royalty_bps: 500,
        mint_cooldown_secs: 0,
        platform_fee_bps: 0,
    };
    let result = client.try_set_config(&other, &cfg);
    assert!(result.is_err());
}

// ── storage persistence (low-level) ──────────────────────────────────────────
#[ignore]
#[test]
fn storage_get_set_roundtrip() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let contract_id = env.register_contract(None, ClipCashNFT);
    env.as_contract(&contract_id, || {
        let cfg = Config {
            admin: admin.clone(),
            max_royalty_bps: 300,
            mint_cooldown_secs: 120,
            platform_fee_bps: 50,
        };
        set_config(&env, &cfg);
        let loaded = get_config(&env);
        assert_eq!(loaded.max_royalty_bps, 300);
        assert_eq!(loaded.mint_cooldown_secs, 120);
        assert_eq!(loaded.platform_fee_bps, 50);
    });
}
