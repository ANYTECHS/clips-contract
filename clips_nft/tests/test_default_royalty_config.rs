//! Integration tests for platform fee, marketplace fee, default royalty, and
//! maximum royalty configuration entry points on [`ClipsNftContract`].

#![cfg(test)]

use clips_nft::{
    ClipsNftContract, ClipsNftContractClient, Error, DEFAULT_MARKETPLACE_FEE_BPS,
    DEFAULT_PLATFORM_FEE_BPS, DEFAULT_ROYALTY_BPS, MAX_MARKETPLACE_FEE_BPS, MAX_PLATFORM_FEE_BPS,
    MAX_ROYALTY_BPS,
};
use soroban_sdk::{testutils::Address as _, Address, Env};

fn setup() -> (Env, Address, ClipsNftContractClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(ClipsNftContract, ());
    let client = ClipsNftContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.init(&admin);
    (env, admin, client)
}

// ── Platform fee tests ────────────────────────────────────────────────────────

#[test]
fn platform_fee_defaults_and_round_trips() {
    let (_env, admin, client) = setup();
    assert_eq!(client.get_platform_fee(), DEFAULT_PLATFORM_FEE_BPS);

    client.set_platform_fee(&admin, &250);
    assert_eq!(client.get_platform_fee(), 250);

    client.set_platform_fee(&admin, &0);
    assert_eq!(client.get_platform_fee(), 0);

    client.set_platform_fee(&admin, &MAX_PLATFORM_FEE_BPS);
    assert_eq!(client.get_platform_fee(), MAX_PLATFORM_FEE_BPS);
}

#[test]
fn platform_fee_rejects_excess_and_unauthorized() {
    let (env, admin, client) = setup();
    let attacker = Address::generate(&env);

    assert_eq!(
        client.try_set_platform_fee(&admin, &(MAX_PLATFORM_FEE_BPS + 1)),
        Err(Ok(Error::InvalidBasisPoints))
    );
    assert_eq!(
        client.try_set_platform_fee(&attacker, &100),
        Err(Ok(Error::UnauthorizedConfigurationUpdate))
    );
    assert_eq!(client.get_platform_fee(), DEFAULT_PLATFORM_FEE_BPS);
}

// ── Marketplace fee tests ─────────────────────────────────────────────────────

#[test]
fn marketplace_fee_defaults_and_round_trips() {
    let (_env, admin, client) = setup();
    assert_eq!(client.get_marketplace_fee(), DEFAULT_MARKETPLACE_FEE_BPS);

    client.set_marketplace_fee(&admin, &300);
    assert_eq!(client.get_marketplace_fee(), 300);

    client.set_marketplace_fee(&admin, &0);
    assert_eq!(client.get_marketplace_fee(), 0);

    client.set_marketplace_fee(&admin, &MAX_MARKETPLACE_FEE_BPS);
    assert_eq!(client.get_marketplace_fee(), MAX_MARKETPLACE_FEE_BPS);
}

#[test]
fn marketplace_fee_rejects_excess_and_unauthorized() {
    let (env, admin, client) = setup();
    let attacker = Address::generate(&env);

    assert_eq!(
        client.try_set_marketplace_fee(&admin, &(MAX_MARKETPLACE_FEE_BPS + 1)),
        Err(Ok(Error::InvalidBasisPoints))
    );
    assert_eq!(
        client.try_set_marketplace_fee(&attacker, &200),
        Err(Ok(Error::UnauthorizedConfigurationUpdate))
    );
    assert_eq!(client.get_marketplace_fee(), DEFAULT_MARKETPLACE_FEE_BPS);
}

#[test]
fn marketplace_fee_is_independent_of_royalties_and_platform_fee() {
    let (_env, admin, client) = setup();

    client.set_default_royalty_bps(&admin, &750);
    client.set_platform_fee(&admin, &100);
    client.set_marketplace_fee(&admin, &250);

    assert_eq!(client.get_default_royalty_bps(), 750);
    assert_eq!(client.get_platform_fee(), 100);
    assert_eq!(client.get_marketplace_fee(), 250);

    // Updating marketplace fee leaves royalties and platform fee unchanged.
    client.set_marketplace_fee(&admin, &400);
    assert_eq!(client.get_default_royalty_bps(), 750);
    assert_eq!(client.get_platform_fee(), 100);
    assert_eq!(client.get_marketplace_fee(), 400);
}

// ── Default royalty tests ─────────────────────────────────────────────────────

#[test]
fn default_royalty_defaults_and_round_trips() {
    let (_env, admin, client) = setup();
    assert_eq!(client.get_default_royalty_bps(), DEFAULT_ROYALTY_BPS);

    client.set_default_royalty_bps(&admin, &750);
    assert_eq!(client.get_default_royalty_bps(), 750);

    client.set_default_royalty_bps(&admin, &0);
    assert_eq!(client.get_default_royalty_bps(), 0);

    client.set_default_royalty_bps(&admin, &MAX_ROYALTY_BPS);
    assert_eq!(client.get_default_royalty_bps(), MAX_ROYALTY_BPS);
}

#[test]
fn default_royalty_rejects_out_of_range_and_unauthorized() {
    let (env, admin, client) = setup();
    let attacker = Address::generate(&env);

    assert_eq!(
        client.try_set_default_royalty_bps(&admin, &(MAX_ROYALTY_BPS + 1)),
        Err(Ok(Error::InvalidBasisPoints))
    );
    assert_eq!(
        client.try_set_default_royalty_bps(&attacker, &500),
        Err(Ok(Error::UnauthorizedConfigurationUpdate))
    );
    assert_eq!(client.get_default_royalty_bps(), DEFAULT_ROYALTY_BPS);
}

// ── Maximum royalty tests ─────────────────────────────────────────────────────

#[test]
fn max_royalty_defaults_and_round_trips() {
    let (_env, admin, client) = setup();
    assert_eq!(client.get_max_royalty_bps(), MAX_ROYALTY_BPS);

    client.set_max_royalty_bps(&admin, &1_500);
    assert_eq!(client.get_max_royalty_bps(), 1_500);

    client.set_max_royalty_bps(&admin, &0);
    assert_eq!(client.get_max_royalty_bps(), 0);

    client.set_max_royalty_bps(&admin, &MAX_ROYALTY_BPS);
    assert_eq!(client.get_max_royalty_bps(), MAX_ROYALTY_BPS);
}

#[test]
fn max_royalty_rejects_invalid_and_enforces_ceiling_on_default_royalty() {
    let (env, admin, client) = setup();
    let attacker = Address::generate(&env);

    assert_eq!(
        client.try_set_max_royalty_bps(&admin, &(MAX_ROYALTY_BPS + 1)),
        Err(Ok(Error::InvalidBasisPoints))
    );
    assert_eq!(
        client.try_set_max_royalty_bps(&attacker, &1_000),
        Err(Ok(Error::UnauthorizedConfigurationUpdate))
    );

    client.set_max_royalty_bps(&admin, &1_000);
    assert_eq!(client.get_max_royalty_bps(), 1_000);

    // Default royalty within ceiling succeeds; above ceiling is rejected.
    client.set_default_royalty_bps(&admin, &1_000);
    assert_eq!(client.get_default_royalty_bps(), 1_000);
    assert_eq!(
        client.try_set_default_royalty_bps(&admin, &1_001),
        Err(Ok(Error::RoyaltyTooHigh))
    );
    assert_eq!(client.get_default_royalty_bps(), 1_000);
}
