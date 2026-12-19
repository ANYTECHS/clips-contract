#![cfg(test)]

use clips_nft::{ClipsNftContract, ClipsNftContractClient, ConfigError};
use soroban_sdk::{
    testutils::{Address as _, Events},
    Address, Env, IntoVal, Symbol, TryFromVal, Val,
};

fn setup() -> (Env, ClipsNftContractClient<'static>, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register_contract(None, ClipsNftContract);
    let client = ClipsNftContractClient::new(&env, &contract_id);
    let owner = Address::generate(&env);
    client.initialize(&owner);
    (env, client, owner)
}

#[test]
fn test_max_batch_mint_size_default() {
    let (_env, client, _owner) = setup();
    let default_size = client.get_max_batch_mint_size();
    assert!(default_size > 0);
}

#[test]
fn test_set_and_get_max_batch_mint_size() {
    let (_env, client, _owner) = setup();
    client.set_max_batch_mint_size(&10);
    assert_eq!(client.get_max_batch_mint_size(), 10);

    client.set_max_batch_mint_size(&25);
    assert_eq!(client.get_max_batch_mint_size(), 25);
}

#[test]
fn test_set_max_batch_mint_size_zero_rejected() {
    let (_env, client, _owner) = setup();
    let result = client.try_set_max_batch_mint_size(&0);
    assert_eq!(result, Err(Ok(ConfigError::InvalidBatchSize)));
}

#[test]
fn test_set_max_batch_mint_size_above_limit_rejected() {
    let (_env, client, _owner) = setup();
    let result = client.try_set_max_batch_mint_size(&u32::MAX);
    assert_eq!(result, Err(Ok(ConfigError::InvalidBatchSize)));
}

#[test]
fn test_config_update_event_emitted_with_fields() {
    let (env, client, owner) = setup();
    let old_value = client.get_max_batch_mint_size();
    let new_value = 15u32;

    client.set_max_batch_mint_size(&new_value);

    let events = env.events().all();
    let last_event = events.last().expect("expected a config update event");
    let (_contract_id, topics, data) = last_event;

    // Topic: event name
    let event_name: Symbol = Symbol::try_from_val(&env, &topics.get(0).unwrap()).unwrap();
    assert_eq!(event_name, Symbol::new(&env, "config_updated"));

    // Topic: key
    let key: Symbol = Symbol::try_from_val(&env, &topics.get(1).unwrap()).unwrap();
    assert_eq!(key, Symbol::new(&env, "max_batch_mint_size"));

    // Data: (old_value, new_value, updater)
    let (emitted_old, emitted_new, updater): (u32, u32, Address) =
        TryFromVal::try_from_val(&env, &data).unwrap();
    assert_eq!(emitted_old, old_value);
    assert_eq!(emitted_new, new_value);
    assert_eq!(updater, owner);
}

#[test]
fn test_guard_owner_can_update_config() {
    let (_env, client, _owner) = setup();
    // mock_all_auths is enabled; owner path should succeed
    client.set_max_batch_mint_size(&5);
    assert_eq!(client.get_max_batch_mint_size(), 5);
}

#[test]
fn test_guard_admin_can_update_config() {
    let (env, client, _owner) = setup();
    let admin = Address::generate(&env);
    client.add_admin(&admin);

    // Authorize as admin
    env.mock_auths(&[soroban_sdk::testutils::MockAuth {
        address: &admin,
        invoke: &soroban_sdk::testutils::MockAuthInvoke {
            contract: &client.address,
            fn_name: "set_max_batch_mint_size",
            args: (7u32,).into_val(&env),
            sub_invokes: &[],
        },
    }]);

    client.set_max_batch_mint_size(&7);
    assert_eq!(client.get_max_batch_mint_size(), 7);
}

#[test]
fn test_guard_unauthorized_caller_rejected() {
    let (env, client, _owner) = setup();
    let stranger = Address::generate(&env);

    env.mock_auths(&[soroban_sdk::testutils::MockAuth {
        address: &stranger,
        invoke: &soroban_sdk::testutils::MockAuthInvoke {
            contract: &client.address,
            fn_name: "set_max_batch_mint_size",
            args: (9u32,).into_val(&env),
            sub_invokes: &[],
        },
    }]);

    let result = client.try_set_max_batch_mint_size(&9);
    assert_eq!(result, Err(Ok(ConfigError::Unauthorized)));
}

#[test]
fn test_guard_unauthorized_caller_without_auth_rejected() {
    let env = Env::default();
    let contract_id = env.register_contract(None, ClipsNftContract);
    let client = ClipsNftContractClient::new(&env, &contract_id);
    let owner = Address::generate(&env);
    env.mock_all_auths();
    client.initialize(&owner);

    // No auths mocked for the update call
    let result = client.try_set_max_batch_mint_size(&3);
    assert!(result.is_err());
}