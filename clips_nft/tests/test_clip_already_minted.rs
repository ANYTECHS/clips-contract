#![cfg(test)]

use soroban_sdk::{testutils::Address as _, Address, Env};

use clips_nft::{
    AtomicMintContract, AtomicMintContractClient, Error,
};

fn setup(env: &Env) -> (AtomicMintContractClient<'_>, Address) {
    let contract_id = env.register(AtomicMintContract, ());
    let client = AtomicMintContractClient::new(env, &contract_id);
    let admin = Address::generate(env);
    client.initialize(&admin);
    (client, admin)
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