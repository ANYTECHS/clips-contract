//! Tests for the reusable `ClipAlreadyMinted` error (issue #1464).

#![cfg(test)]

use clips_nft::clip_already_minted_error::{
    ensure_clip_not_minted, require_clip_not_minted, ClipAlreadyMintedError,
};
use clips_nft::{clip_id_storage, AtomicMintContract, AtomicMintContractClient, Error};
use soroban_sdk::{testutils::Address as _, Address, Env};

fn setup(env: &Env) -> (AtomicMintContractClient<'_>, Address) {
    let contract_id = env.register(AtomicMintContract, ());
    let client = AtomicMintContractClient::new(env, &contract_id);
    let admin = Address::generate(env);
    client.initialize(&admin);
    (client, admin)
}

fn with_contract<F, R>(f: F) -> R
where
    F: FnOnce(&Env) -> R,
{
    let env = Env::default();
    let contract_id = env.register(AtomicMintContract, ());
    env.as_contract(&contract_id, || f(&env))
}

#[test]
fn error_enum_is_documented_with_unique_code() {
    assert_eq!(ClipAlreadyMintedError::CODE, 310);
    assert_eq!(
        ClipAlreadyMintedError::ClipAlreadyMinted.name(),
        "ClipAlreadyMinted"
    );
    assert_eq!(ClipAlreadyMintedError::MODULE, "minting");
}

#[test]
fn guard_rejects_already_minted_clip() {
    assert!(ensure_clip_not_minted(false).is_ok());
    assert_eq!(
        ensure_clip_not_minted(true),
        Err(ClipAlreadyMintedError::ClipAlreadyMinted)
    );
}

#[test]
fn minting_an_existing_clip_returns_the_error() {
    with_contract(|env| {
        let _owner = Address::generate(env);

        assert!(require_clip_not_minted(env, 42).is_ok());
        clip_id_storage::save_clip_id(env, 1, 42).unwrap();

        assert_eq!(
            require_clip_not_minted(env, 42),
            Err(ClipAlreadyMintedError::ClipAlreadyMinted)
        );
    });
}

#[test]
fn test_save_and_read_clip_id() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let token_id: u32 = 1;
    let clip_id: u32 = 42;

    client.set_clip_id(&token_id, &clip_id);

    let stored = client.get_clip_id(&token_id);
    assert_eq!(stored, clip_id);
}

#[test]
fn test_clip_id_reverse_lookup() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let token_id: u32 = 7;
    let clip_id: u32 = 99;

    client.set_clip_id(&token_id, &clip_id);

    let mapped_token = client.clip_id_to_token(&clip_id);
    assert_eq!(mapped_token, token_id);
}

#[test]
fn test_duplicate_clip_id_rejected() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let clip_id: u32 = 123;
    client.set_clip_id(&1, &clip_id);

    let result = client.try_set_clip_id(&2, &clip_id);
    assert_eq!(result, Err(Ok(Error::ClipAlreadyMinted)));
}

#[test]
fn test_resaving_clip_id_for_same_token_rejected() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let token_id: u32 = 5;
    let clip_id: u32 = 55;
    client.set_clip_id(&token_id, &clip_id);

    let result = client.try_set_clip_id(&token_id, &clip_id);
    assert_eq!(result, Err(Ok(Error::ClipAlreadyMinted)));
}

#[test]
fn test_get_clip_id_unmapped_token_returns_not_found() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let result = client.try_get_clip_id(&999);
    assert_eq!(result, Err(Ok(Error::TokenNotFound)));
}