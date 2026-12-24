#![cfg(test)]

use soroban_sdk::{testutils::Address as _, Address, Env};

use crate::royalty::{RoyaltyError, RoyaltyStorage, MAX_ROYALTY_BPS};
use crate::royalty_config::RoyaltyConfig;
use crate::royalty_recipient::RoyaltyRecipient;

fn setup_env() -> Env {
    let env = Env::default();
    env.mock_all_auths();
    env
}

fn valid_recipient(env: &Env) -> Address {
    Address::generate(env)
}

#[test]
fn test_save_and_retrieve_royalty() {
    let env = setup_env();
    let token_id = 1u32;
    let recipient = valid_recipient(&env);
    let bps = 500u32;

    RoyaltyStorage::save_royalty(&env, token_id, &recipient, bps).unwrap();

    let stored = RoyaltyStorage::get_royalty(&env, token_id).unwrap();
    assert_eq!(stored.recipient, recipient);
    assert_eq!(stored.bps, bps);
}

#[test]
fn test_update_existing_royalty() {
    let env = setup_env();
    let token_id = 2u32;
    let recipient = valid_recipient(&env);
    let new_recipient = valid_recipient(&env);

    RoyaltyStorage::save_royalty(&env, token_id, &recipient, 300).unwrap();
    RoyaltyStorage::update_royalty(&env, token_id, &new_recipient, 750).unwrap();

    let stored = RoyaltyStorage::get_royalty(&env, token_id).unwrap();
    assert_eq!(stored.recipient, new_recipient);
    assert_eq!(stored.bps, 750);
}

#[test]
fn test_reject_duplicate_save() {
    let env = setup_env();
    let token_id = 3u32;
    let recipient = valid_recipient(&env);

    RoyaltyStorage::save_royalty(&env, token_id, &recipient, 250).unwrap();
    let result = RoyaltyStorage::save_royalty(&env, token_id, &recipient, 250);

    assert_eq!(result, Err(RoyaltyError::RoyaltyAlreadyExists));
}

#[test]
fn test_reject_update_missing_record() {
    let env = setup_env();
    let token_id = 4u32;
    let recipient = valid_recipient(&env);

    let result = RoyaltyStorage::update_royalty(&env, token_id, &recipient, 250);

    assert_eq!(result, Err(RoyaltyError::RoyaltyNotFound));
}

#[test]
fn test_reject_invalid_percentage_above_max() {
    let env = setup_env();
    let token_id = 5u32;
    let recipient = valid_recipient(&env);

    let result = RoyaltyStorage::save_royalty(&env, token_id, &recipient, MAX_ROYALTY_BPS + 1);

    assert_eq!(result, Err(RoyaltyError::InvalidRoyaltyPercentage));
}

#[test]
fn test_reject_invalid_recipient_via_validation_pipeline() {
    let env = setup_env();
    let token_id = 6u32;
    let invalid_recipient = Address::generate(&env);

    let result = RoyaltyRecipient::validate_recipient(&env, &invalid_recipient);

    assert!(result.is_err());
}

#[test]
fn test_default_royalty_fallback_during_mint() {
    let env = setup_env();
    let token_id = 7u32;
    let default_recipient = valid_recipient(&env);
    let default_bps = 400u32;

    RoyaltyConfig::set_default_royalty(&env, &default_recipient, default_bps).unwrap();

    let applied = RoyaltyStorage::apply_default_on_mint(&env, token_id).unwrap();
    assert_eq!(applied.recipient, default_recipient);
    assert_eq!(applied.bps, default_bps);

    let stored = RoyaltyStorage::get_royalty(&env, token_id).unwrap();
    assert_eq!(stored.recipient, default_recipient);
    assert_eq!(stored.bps, default_bps);
}

#[test]
fn test_royalty_assigned_event_emitted_on_save() {
    let env = setup_env();
    let token_id = 8u32;
    let recipient = valid_recipient(&env);

    RoyaltyStorage::save_royalty(&env, token_id, &recipient, 500).unwrap();

    let events = env.events().all();
    assert!(!events.is_empty());
}

#[test]
fn test_royalty_updated_event_emitted_on_update() {
    let env = setup_env();
    let token_id = 9u32;
    let recipient = valid_recipient(&env);
    let new_recipient = valid_recipient(&env);

    RoyaltyStorage::save_royalty(&env, token_id, &recipient, 300).unwrap();
    RoyaltyStorage::update_royalty(&env, token_id, &new_recipient, 600).unwrap();

    let events = env.events().all();
    assert!(!events.is_empty());
}