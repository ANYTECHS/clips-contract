#![cfg(test)]

use soroban_sdk::{testutils::Address as _, Address, Env};

use crate::{
    config_service::ConfigService,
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
