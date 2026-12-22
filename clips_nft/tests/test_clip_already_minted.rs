//! Tests for the reusable `ClipAlreadyMinted` error (issue #1464).

#![cfg(test)]

use clips_nft::clip_already_minted_error::{
    ensure_clip_not_minted, require_clip_not_minted, ClipAlreadyMintedError,
};
use clips_nft::{clip_id_storage, AtomicMintContract};
use soroban_sdk::{testutils::Address as _, Env};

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
