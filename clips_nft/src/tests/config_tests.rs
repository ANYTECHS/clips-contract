#![cfg(test)]

use soroban_sdk::{testutils::Address as _, Address, Env, String};
use soroban_sdk::{
    testutils::{Address as _, Events},
    Address, Env, IntoVal, Symbol,
};

use crate::{
    config_validator::{
        validate_address, validate_collection_limit, validate_fee_bps, validate_royalty_bps,
        validate_uri,
    },
    storage::config::{get_config, set_config, validate_config},
    types::{Config, Error},
    ClipCashNFT, ClipCashNFTClient,
};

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
        metadata_base_uri: String::from_str(env, "https://metadata.clipcash.io/"),
        ipfs_gateway: String::from_str(env, "https://ipfs.io/ipfs/"),
        max_collection_size: 10_000,
        max_batch_mint_size: 100,
    }
}

// ── validate_config ───────────────────────────────────────────────────────────
#[test]
fn validate_config_accepts_valid_values() {
    let env = Env::default();
    let admin = Address::generate(&env);
    assert!(validate_config(&default_config(&env, &admin)).is_ok());
}
#[test]
fn validate_config_rejects_max_royalty_over_10000() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let mut cfg = default_config(&env, &admin);
    cfg.max_royalty_bps = 10_001;
    assert!(validate_config(&cfg).is_err());
}
#[test]
fn validate_config_rejects_platform_fee_over_10000() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let mut cfg = default_config(&env, &admin);
    cfg.platform_fee_bps = 10_001;
    assert!(validate_config(&cfg).is_err());
}
#[test]
fn validate_config_accepts_boundary_values() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let cfg = Config {
        admin: admin.clone(),
        max_royalty_bps: 10_000,
        mint_cooldown_secs: u64::MAX,
        platform_fee_bps: 10_000,
        max_batch_mint_size: 100,
    };
    assert!(validate_config(&cfg).is_ok());
}
#[test]
fn validate_config_rejects_zero_batch_mint_size() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let mut cfg = default_config(&env, &admin);
    cfg.max_batch_mint_size = 0;
    assert!(validate_config(&cfg).is_err());
}
#[test]
fn validate_config_accepts_minimum_batch_mint_size() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let mut cfg = default_config(&env, &admin);
    cfg.max_batch_mint_size = 1;
    assert!(validate_config(&cfg).is_ok());
}
#[test]
fn validate_config_accepts_maximum_batch_mint_size() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let mut cfg = default_config(&env, &admin);
    cfg.max_batch_mint_size = 100;
    assert!(validate_config(&cfg).is_ok());
}
#[test]
fn validate_config_rejects_batch_mint_size_above_maximum() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let mut cfg = default_config(&env, &admin);
    cfg.max_batch_mint_size = 101;
    assert!(validate_config(&cfg).is_err());
}

// ── init & get_config ─────────────────────────────────────────────────────────
#[test]
fn init_sets_default_config() {
    let (env, admin, client) = setup();
    let cfg = client.get_config();
    assert_eq!(cfg.admin, admin);
    assert_eq!(cfg.max_royalty_bps, 10_000);
    assert_eq!(cfg.mint_cooldown_secs, 0);
    assert_eq!(cfg.platform_fee_bps, 0);
    assert_eq!(cfg.max_batch_mint_size, 100);
}
#[test]
fn init_returns_already_initialized_on_reinit() {
    let (_, admin, client) = setup();
    assert_eq!(client.init(&admin), Err(Error::AlreadyInitialized));
}

// ── set_config ────────────────────────────────────────────────────────────────
#[test]
fn set_config_updates_successfully() {
    let (env, admin, client) = setup();
    let updated = Config {
        admin: admin.clone(),
        max_royalty_bps: 500,
        mint_cooldown_secs: 3600,
        platform_fee_bps: 200,
        max_batch_mint_size: 50,
    };
    client.set_config(&admin, &updated);
    let stored = client.get_config();
    assert_eq!(stored.max_royalty_bps, 500);
    assert_eq!(stored.mint_cooldown_secs, 3600);
    assert_eq!(stored.platform_fee_bps, 200);
    assert_eq!(stored.max_batch_mint_size, 50);
}
#[test]
fn set_config_persists_across_calls() {
    let (env, admin, client) = setup();
    let updated = Config {
        admin: admin.clone(),
        max_royalty_bps: 750,
        mint_cooldown_secs: 60,
        platform_fee_bps: 100,
        max_batch_mint_size: 25,
    };
    client.set_config(&admin, &updated);
    // second read returns same values
    let stored = client.get_config();
    assert_eq!(stored.max_royalty_bps, 750);
    assert_eq!(stored.max_batch_mint_size, 25);
}
#[test]
fn set_config_rejects_invalid_basis_points() {
    let (env, admin, client) = setup();
    let bad = Config {
        admin: admin.clone(),
        max_royalty_bps: 20_000, // invalid
        mint_cooldown_secs: 0,
        platform_fee_bps: 0,
        max_batch_mint_size: 100,
    };
    let result = client.try_set_config(&admin, &bad);
    assert!(result.is_err());
}
#[test]
fn set_config_rejects_invalid_batch_mint_size() {
    let (env, admin, client) = setup();
    let bad = Config {
        admin: admin.clone(),
        max_royalty_bps: 500,
        mint_cooldown_secs: 0,
        platform_fee_bps: 0,
        max_batch_mint_size: 0,
    };
    let result = client.try_set_config(&admin, &bad);
    assert!(result.is_err());
}
#[test]
fn set_config_rejects_unauthorized_caller() {
    let (env, _, client) = setup();
    let other = Address::generate(&env);
    let cfg = Config {
        admin: other.clone(),
        max_royalty_bps: 500,
        mint_cooldown_secs: 0,
        platform_fee_bps: 0,
        max_batch_mint_size: 100,
    };
    let result = client.try_set_config(&other, &cfg);
    assert!(result.is_err());
}

// ── configuration update event ────────────────────────────────────────────────
#[test]
fn set_config_emits_update_event() {
    let (env, admin, client) = setup();
    let updated = Config {
        admin: admin.clone(),
        max_royalty_bps: 500,
        mint_cooldown_secs: 3600,
        platform_fee_bps: 200,
        max_batch_mint_size: 50,
    };
    client.set_config(&admin, &updated);

    let events = env.events().all();
    let last = events.last().expect("expected a config update event");
    let (contract_id, topics, data) = last;
    assert_eq!(contract_id, client.address);
    assert_eq!(
        topics,
        (Symbol::new(&env, "config_updated"),).into_val(&env)
    );
    let (key, old_value, new_value, updater): (Symbol, i128, i128, Address) =
        data.into_val(&env);
    assert_eq!(key, Symbol::new(&env, "max_royalty_bps"));
    assert_eq!(old_value, 10_000);
    assert_eq!(new_value, 500);
    assert_eq!(updater, admin);
}

// ── storage persistence (low-level) ──────────────────────────────────────────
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
            max_batch_mint_size: 75,
        };
        set_config(&env, &cfg);
        let loaded = get_config(&env);
        assert_eq!(loaded.max_royalty_bps, 300);
        assert_eq!(loaded.mint_cooldown_secs, 120);
        assert_eq!(loaded.platform_fee_bps, 50);
        assert_eq!(loaded.max_batch_mint_size, 75);
    });
}
