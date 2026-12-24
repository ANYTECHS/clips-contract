#![cfg(test)]

use clips_nft::{Error, ClipsNftContract, ClipsNftContractClient};
use clips_nft::config::Config;
use soroban_sdk::{testutils::Address as _, Address, Env};

mod test_helpers;
use test_helpers::setup;

#[test]
fn test_config_guard_authorized() {
    let ctx = setup();
    let env = ctx.env;

    let valid_config = Config {
        owner: ctx.admin.clone(),
        version: 1,
        platform_fee_bps: 100,
        default_royalty_bps: 500,
        paused: false,
        max_batch_mint_size: 50,
        max_batch_transfer_size: 50,
        max_collection_size: 10_000,
    };

    assert_eq!(
        ctx.client.try_set_config(&ctx.admin, &valid_config),
        Ok(Ok(()))
    );
}

#[test]
fn test_config_guard_unauthorized() {
    let ctx = setup();
    let intruder = Address::generate(ctx.env);

    let valid_config = Config {
        owner: ctx.admin.clone(),
        version: 1,
        platform_fee_bps: 100,
        default_royalty_bps: 500,
        paused: false,
        max_batch_mint_size: 50,
        max_batch_transfer_size: 50,
        max_collection_size: 10_000,
    };

    assert_eq!(ctx.client.try_set_config(&ctx.admin, &valid_config), Ok(Ok(())));
    let previous = ctx.client.get_config().unwrap();
    let mut attempted = valid_config.clone();
    attempted.owner = intruder.clone();
    attempted.platform_fee_bps = 900;

    assert_eq!(
        ctx.client.try_set_config(&intruder, &attempted),
        Err(Ok(Error::UnauthorizedConfigurationUpdate))
    );

    let stored = ctx.client.get_config().unwrap();
    assert_eq!(stored.owner, previous.owner);
    assert_eq!(stored.version, previous.version);
    assert_eq!(stored.platform_fee_bps, previous.platform_fee_bps);
    assert_eq!(stored.default_royalty_bps, previous.default_royalty_bps);
    assert_eq!(stored.paused, previous.paused);
    assert_eq!(stored.max_batch_mint_size, previous.max_batch_mint_size);
    assert_eq!(stored.max_batch_transfer_size, previous.max_batch_transfer_size);
    assert_eq!(stored.max_collection_size, previous.max_collection_size);
}

#[test]
fn test_config_service_rejects_unauthorized_update_without_mutation() {
    let ctx = setup();
    let intruder = Address::generate(ctx.env);
    let initial = Config {
        owner: ctx.admin.clone(),
        version: 1,
        platform_fee_bps: 100,
        default_royalty_bps: 500,
        paused: false,
        max_batch_mint_size: 50,
        max_batch_transfer_size: 50,
        max_collection_size: 10_000,
    };
    ctx.client.set_config(&ctx.admin, &initial);

    let mut attempted = initial.clone();
    attempted.owner = intruder.clone();
    attempted.platform_fee_bps = 900;
    let result = ctx.env.as_contract(&ctx.client.address, || {
        clips_nft::ConfigService::update_config(ctx.env, attempted, intruder)
    });

    assert_eq!(result, Err(Error::UnauthorizedConfigurationUpdate));
    let stored = ctx.client.get_config().unwrap();
    assert_eq!(stored.owner, initial.owner);
    assert_eq!(stored.platform_fee_bps, initial.platform_fee_bps);
    assert_eq!(stored.default_royalty_bps, initial.default_royalty_bps);
    assert_eq!(stored.max_batch_mint_size, initial.max_batch_mint_size);
    assert_eq!(stored.max_batch_transfer_size, initial.max_batch_transfer_size);
    assert_eq!(stored.max_collection_size, initial.max_collection_size);
}

#[test]
fn test_config_guard_invalid_platform_fee() {
    let ctx = setup();
    
    let mut config = ctx.client.get_config().unwrap();
    // Over max platform fee (1000 = 10%)
    config.platform_fee_bps = 2000;

    assert_eq!(
        ctx.client.try_set_config(&ctx.admin, &config),
        Err(Ok(Error::InvalidBasisPoints))
    );
}

#[test]
fn test_config_guard_invalid_royalty() {
    let ctx = setup();
    
    let mut config = ctx.client.get_config().unwrap();
    // Over max royalty (10_000 = 100%)
    config.default_royalty_bps = 11_000;

    assert_eq!(
        ctx.client.try_set_config(&ctx.admin, &config),
        Err(Ok(Error::InvalidBasisPoints))
    );
}

#[test]
fn test_config_guard_invalid_combined_deduction() {
    let ctx = setup();
    
    let mut config = ctx.client.get_config().unwrap();
    // Combined > 10_000
    config.default_royalty_bps = 9_500;
    config.platform_fee_bps = 1_000;

    assert_eq!(
        ctx.client.try_set_config(&ctx.admin, &config),
        Err(Ok(Error::TotalDeductionsExceedSalePrice))
    );
}

#[test]
fn test_config_guard_invalid_batch_sizes() {
    let ctx = setup();
    
    let mut config = ctx.client.get_config().unwrap();
    config.max_batch_mint_size = 0;

    assert_eq!(
        ctx.client.try_set_config(&ctx.admin, &config),
        Err(Ok(Error::InvalidConfig))
    );

    let mut config2 = ctx.client.get_config().unwrap();
    config2.max_batch_transfer_size = 101; // typically max is 100

    assert_eq!(
        ctx.client.try_set_config(&ctx.admin, &config2),
        Err(Ok(Error::InvalidConfig))
    );
}

#[test]
fn test_config_update_guard_owner_authorized() {
    let ctx = setup();
    let owner = ctx.client.get_config().unwrap().owner;

    let mut updated = ctx.client.get_config().unwrap();
    updated.version = 2;
    updated.platform_fee_bps = 250;
    updated.default_royalty_bps = 750;

    assert_eq!(
        ctx.client.try_set_config(&owner, &updated),
        Ok(Ok(()))
    );

    let stored = ctx.client.get_config().unwrap();
    assert_eq!(stored.version, 2);
    assert_eq!(stored.platform_fee_bps, 250);
    assert_eq!(stored.default_royalty_bps, 750);
}

#[test]
fn test_config_update_guard_admin_authorized() {
    let ctx = setup();
    let admin = Address::generate(ctx.env);
    ctx.client.add_admin(&ctx.admin, &admin);

    let mut updated = ctx.client.get_config().unwrap();
    updated.version = 3;
    updated.platform_fee_bps = 300;

    assert_eq!(
        ctx.client.try_set_config(&admin, &updated),
        Ok(Ok(()))
    );

    let stored = ctx.client.get_config().unwrap();
    assert_eq!(stored.version, 3);
    assert_eq!(stored.platform_fee_bps, 300);
}

#[test]
fn test_config_update_guard_unauthorized_caller_rejected() {
    let ctx = setup();
    let intruder = Address::generate(ctx.env);

    let mut attempted = ctx.client.get_config().unwrap();
    attempted.version = 99;
    attempted.platform_fee_bps = 900;

    assert_eq!(
        ctx.client.try_set_config(&intruder, &attempted),
        Err(Ok(Error::UnauthorizedConfigurationUpdate))
    );
}

#[test]
fn test_config_update_guard_rejected_update_does_not_mutate() {
    let ctx = setup();
    let intruder = Address::generate(ctx.env);
    let before = ctx.client.get_config().unwrap();

    let mut attempted = before.clone();
    attempted.owner = intruder.clone();
    attempted.version = before.version + 1;
    attempted.platform_fee_bps = 900;
    attempted.default_royalty_bps = 1_000;
    attempted.paused = !before.paused;
    attempted.max_batch_mint_size = 10;
    attempted.max_batch_transfer_size = 10;
    attempted.max_collection_size = 500;

    assert_eq!(
        ctx.client.try_set_config(&intruder, &attempted),
        Err(Ok(Error::UnauthorizedConfigurationUpdate))
    );

    let after = ctx.client.get_config().unwrap();
    assert_eq!(after.owner, before.owner);
    assert_eq!(after.version, before.version);
    assert_eq!(after.platform_fee_bps, before.platform_fee_bps);
    assert_eq!(after.default_royalty_bps, before.default_royalty_bps);
    assert_eq!(after.paused, before.paused);
    assert_eq!(after.max_batch_mint_size, before.max_batch_mint_size);
    assert_eq!(after.max_batch_transfer_size, before.max_batch_transfer_size);
    assert_eq!(after.max_collection_size, before.max_collection_size);
}
