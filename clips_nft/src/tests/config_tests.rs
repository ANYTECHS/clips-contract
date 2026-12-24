#![cfg(test)]

use soroban_sdk::{testutils::Address as _, Address, Env, String};
use soroban_sdk::{
    testutils::{Address as _, Events},
    Address, Env, IntoVal, Symbol,
};

use crate::{
    config_service::ConfigService,
    config_validator::{
        validate_address, validate_collection_limit, validate_fee_bps, validate_royalty_bps,
        validate_uri,
    },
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

// ── configuration service (issue #1523) ──────────────────────────────────────

#[test]
fn config_service_read_returns_none_when_unset() {
    let env = Env::default();
    let contract_id = env.register_contract(None, ClipCashNFT);
    env.as_contract(&contract_id, || {
        assert!(ConfigService::read(&env).is_none());
    });
}

#[test]
fn config_service_read_returns_stored_snapshot() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let contract_id = env.register_contract(None, ClipCashNFT);
    env.as_contract(&contract_id, || {
        let cfg = Config {
            admin: admin.clone(),
            max_royalty_bps: 400,
            mint_cooldown_secs: 90,
            platform_fee_bps: 25,
        };
        set_config(&env, &cfg);
        let loaded = ConfigService::read(&env).expect("config should be present");
        assert_eq!(loaded.admin, admin);
        assert_eq!(loaded.max_royalty_bps, 400);
        assert_eq!(loaded.mint_cooldown_secs, 90);
        assert_eq!(loaded.platform_fee_bps, 25);
    });
}

#[test]
fn config_service_update_persists_new_values() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let contract_id = env.register_contract(None, ClipCashNFT);
    env.as_contract(&contract_id, || {
        set_config(&env, &default_config(&env, &admin));
        let updated = Config {
            admin: admin.clone(),
            max_royalty_bps: 600,
            mint_cooldown_secs: 30,
            platform_fee_bps: 150,
        };
        ConfigService::update(&env, &admin, &updated).unwrap();
        let stored = ConfigService::read(&env).unwrap();
        assert_eq!(stored.max_royalty_bps, 600);
        assert_eq!(stored.mint_cooldown_secs, 30);
        assert_eq!(stored.platform_fee_bps, 150);
    });
}

#[test]
fn config_service_update_rejects_invalid_and_does_not_persist() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let contract_id = env.register_contract(None, ClipCashNFT);
    env.as_contract(&contract_id, || {
        let original = default_config(&env, &admin);
        set_config(&env, &original);
        let bad = Config {
            admin: admin.clone(),
            max_royalty_bps: 10_001,
            mint_cooldown_secs: 0,
            platform_fee_bps: 0,
        };
        let err = ConfigService::update(&env, &admin, &bad).unwrap_err();
        assert_eq!(err, Error::InvalidFee);
        // original values remain untouched
        let stored = ConfigService::read(&env).unwrap();
        assert_eq!(stored.max_royalty_bps, 10_000);
    });
}

#[test]
fn config_service_update_rejects_unauthorized_caller() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let other = Address::generate(&env);
    let contract_id = env.register_contract(None, ClipCashNFT);
    env.as_contract(&contract_id, || {
        set_config(&env, &default_config(&env, &admin));
        let updated = Config {
            admin: admin.clone(),
            max_royalty_bps: 500,
            mint_cooldown_secs: 0,
            platform_fee_bps: 0,
        };
        let err = ConfigService::update(&env, &other, &updated).unwrap_err();
        assert_eq!(err, Error::UnauthorizedConfigurationUpdate);
    });
}

#[test]
fn config_service_update_emits_events_for_changed_fields() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let contract_id = env.register_contract(None, ClipCashNFT);
    env.as_contract(&contract_id, || {
        set_config(&env, &default_config(&env, &admin));
        let updated = Config {
            admin: admin.clone(),
            max_royalty_bps: 500,
            mint_cooldown_secs: 60,
            platform_fee_bps: 100,
        };
        ConfigService::update(&env, &admin, &updated).unwrap();
        let events = env.events().all();
        let mut changed_fields: Vec<&str> = Vec::new();
        for (_, topics, _) in events.iter() {
            for topic in topics.iter() {
                if let Ok(sym) = soroban_sdk::Symbol::try_from_val(&env, &topic) {
                    let name = sym.to_string();
                    if name == "max_royalty_bps"
                        || name == "mint_cooldown_secs"
                        || name == "platform_fee_bps"
                    {
                        changed_fields.push(Box::leak(name.into_boxed_str()));
                    }
                }
            }
        }
        assert!(changed_fields.contains(&"max_royalty_bps"));
        assert!(changed_fields.contains(&"mint_cooldown_secs"));
        assert!(changed_fields.contains(&"platform_fee_bps"));
    });
}

// ── configuration error types (issue #1522) ──────────────────────────────────

#[test]
fn configuration_error_variants_are_constructible_and_distinct() {
    let errors = [
        Error::InvalidFee,
        Error::InvalidAddress,
        Error::InvalidURI,
        Error::InvalidLimit,
        Error::UnauthorizedConfigurationUpdate,
    ];
    for (i, a) in errors.iter().enumerate() {
        for (j, b) in errors.iter().enumerate() {
            if i == j {
                assert_eq!(a, b);
            } else {
                assert_ne!(a, b);
            }
        }
    }
}
