#![cfg(test)]

use clips_nft::{ClipsNFT, ClipsNFTClient, CreatorMetadata, RoyaltyMetadata, CollectionMetadata};
use soroban_sdk::{testutils::Address as _, Address, Env, String};

fn setup(env: &Env) -> (ClipsNFTClient<'_>, Address) {
    let contract_id = env.register(ClipsNFT, ());
    let client = ClipsNFTClient::new(env, &contract_id);
    let admin = Address::generate(env);
    client.initialize(&admin);
    (client, admin)
}

#[test]
fn test_creator_metadata_fields() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let creator = Address::generate(&env);
    let display_name = String::from_str(&env, "Alice Creator");
    let verified = true;

    let metadata = CreatorMetadata {
        address: creator.clone(),
        display_name: display_name.clone(),
        verified,
    };

    client.set_creator_metadata(&creator, &metadata);

    let stored = client.get_creator_metadata(&creator).unwrap();
    assert_eq!(stored.address, creator);
    assert_eq!(stored.display_name, display_name);
    assert_eq!(stored.verified, verified);
}

#[test]
fn test_creator_metadata_unverified() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let creator = Address::generate(&env);
    let metadata = CreatorMetadata {
        address: creator.clone(),
        display_name: String::from_str(&env, "Bob"),
        verified: false,
    };

    client.set_creator_metadata(&creator, &metadata);

    let stored = client.get_creator_metadata(&creator).unwrap();
    assert_eq!(stored.address, creator);
    assert_eq!(stored.display_name, String::from_str(&env, "Bob"));
    assert!(!stored.verified);
}

#[test]
fn test_creator_metadata_missing_returns_none() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let creator = Address::generate(&env);
    assert!(client.get_creator_metadata(&creator).is_none());
}

#[test]
fn test_royalty_metadata_fields() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let recipient = Address::generate(&env);
    let percentage: u32 = 500; // 5.00%

    let metadata = RoyaltyMetadata {
        recipient: recipient.clone(),
        percentage,
    };

    client.set_royalty_metadata(&metadata);

    let stored = client.get_royalty_metadata().unwrap();
    assert_eq!(stored.recipient, recipient);
    assert_eq!(stored.percentage, percentage);
}

#[test]
fn test_royalty_metadata_validation_rejects_excessive_percentage() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let recipient = Address::generate(&env);
    let metadata = RoyaltyMetadata {
        recipient,
        percentage: 10_001, // exceeds 100%
    };

    let result = client.try_set_royalty_metadata(&metadata);
    assert!(result.is_err());
}

#[test]
fn test_royalty_metadata_validation_accepts_boundaries() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let recipient = Address::generate(&env);

    let zero = RoyaltyMetadata {
        recipient: recipient.clone(),
        percentage: 0,
    };
    assert!(client.try_set_royalty_metadata(&zero).is_ok());
    assert_eq!(client.get_royalty_metadata().unwrap().percentage, 0);

    let max = RoyaltyMetadata {
        recipient: recipient.clone(),
        percentage: 10_000,
    };
    assert!(client.try_set_royalty_metadata(&max).is_ok());
    assert_eq!(client.get_royalty_metadata().unwrap().percentage, 10_000);
}

#[test]
fn test_royalty_metadata_missing_returns_none() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    assert!(client.get_royalty_metadata().is_none());
}

#[test]
fn test_collection_metadata_fields() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let metadata = CollectionMetadata {
        name: String::from_str(&env, "Clips Collection"),
        symbol: String::from_str(&env, "CLIPS"),
        description: String::from_str(&env, "A collection of clips NFTs"),
        banner_uri: String::from_str(&env, "https://example.com/banner.png"),
    };

    client.set_collection_metadata(&metadata);

    let stored = client.get_collection_metadata().unwrap();
    assert_eq!(stored.name, String::from_str(&env, "Clips Collection"));
    assert_eq!(stored.symbol, String::from_str(&env, "CLIPS"));
    assert_eq!(
        stored.description,
        String::from_str(&env, "A collection of clips NFTs")
    );
    assert_eq!(
        stored.banner_uri,
        String::from_str(&env, "https://example.com/banner.png")
    );
}

#[test]
fn test_collection_metadata_missing_returns_none() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    assert!(client.get_collection_metadata().is_none());
}

#[test]
fn test_collection_metadata_update_overwrites() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let first = CollectionMetadata {
        name: String::from_str(&env, "First"),
        symbol: String::from_str(&env, "FST"),
        description: String::from_str(&env, "First description"),
        banner_uri: String::from_str(&env, "https://example.com/first.png"),
    };
    client.set_collection_metadata(&first);

    let second = CollectionMetadata {
        name: String::from_str(&env, "Second"),
        symbol: String::from_str(&env, "SND"),
        description: String::from_str(&env, "Second description"),
        banner_uri: String::from_str(&env, "https://example.com/second.png"),
    };
    client.set_collection_metadata(&second);

    let stored = client.get_collection_metadata().unwrap();
    assert_eq!(stored.name, String::from_str(&env, "Second"));
    assert_eq!(stored.symbol, String::from_str(&env, "SND"));
    assert_eq!(
        stored.description,
        String::from_str(&env, "Second description")
    );
    assert_eq!(
        stored.banner_uri,
        String::from_str(&env, "https://example.com/second.png")
    );
}