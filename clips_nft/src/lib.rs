//! `clips_nft` — ClipCash NFT smart contract (Stellar Soroban).
//!
//! This crate provides the on-chain logic for minting video clips as NFTs
//! with EIP-2981-style royalty support.

#![no_std]
#![allow(clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]
#![allow(
    deprecated,
    dead_code,
    unused_variables,
    unused_imports,
    unused_mut,
    unused_assignments
)]

mod collection;
pub mod collection_info;
mod token_counter;
mod token_owner;
mod treasury_wallet;

pub use blacklist::{add_wallet, is_blacklisted, remove_wallet};
pub use collection::{get_collection_info, set_collection_info, CollectionInfo};
pub use config::{get_config, set_config, Config, CONTRACT_VERSION};
pub use default_royalty::{
    get_default_royalty_bps, has_default_royalty_bps, set_default_royalty_bps,
    validate_default_royalty_bps, DEFAULT_ROYALTY_BPS, MAX_ROYALTY_BPS,
};
pub use marketplace_fee::{
    get_marketplace_fee, has_marketplace_fee, set_marketplace_fee, validate_marketplace_fee,
    DEFAULT_MARKETPLACE_FEE_BPS, MAX_MARKETPLACE_FEE_BPS,
};
pub use operator_approval::{is_operator, remove_operator, save_operator};
pub use pause_state::{get_pause_state, save_pause_state};
pub use platform_fee::{
    get_platform_fee, has_platform_fee, set_platform_fee, validate_platform_fee,
    DEFAULT_PLATFORM_FEE_BPS, MAX_PLATFORM_FEE_BPS,
};
pub use config_guard::{
    guard_config_update, is_config_authorized, require_config_admin, require_config_owner,
};
pub use config_validator::{
    validate_address, validate_address_present, validate_batch_mint_size,
    validate_batch_transfer_size, validate_collection_limit, validate_config, validate_fee,
    validate_royalty_bps, validate_uri, MAX_COLLECTION_LIMIT,
};
pub use payment_currency::{add_currency, get_currencies, is_supported, remove_currency};
pub use token_counter::{get_token_counter, increment_token_counter, reset_token_counter};
// ─── Chain configuration: minting/burning fees, treasury & emergency admin ────
pub use chain_config::minting_fee::{get_minting_fee, set_minting_fee};
pub use chain_config::burning_fee::{get_burning_fee, set_burning_fee};
pub use chain_config::treasury_wallet::{get_treasury_wallet, set_treasury_wallet};
pub use chain_config::emergency_admin::{
    clear_emergency_admin, get_emergency_admin, is_emergency_admin, set_emergency_admin,
};
pub use token_counter_storage::{increment_token_count, read_token_count, reset_token_count};
pub use token_owner::{get_token_owner, set_token_owner};
pub use types::{DataKey, Error, MintEvent, Royalty, RoyaltyInfo, TokenData, TokenId};

use soroban_sdk::{
    contract, contractimpl, token, Address, BytesN, Env, String,
};
extern crate alloc;
extern crate std;

/// Maximum allowable listing/offer price. Mirrors the bound enforced by the
/// marketplace listing validator (#865).

#[cfg(not(target_arch = "wasm32"))]
#[contract]
pub struct ClipCashNFT;

#[cfg(not(target_arch = "wasm32"))]
#[contractimpl]
impl ClipCashNFT {
    pub fn init(env: Env, admin: Address) -> Result<(), Error> {
        crate::        init_guard::require_not_initialized(&env)?;
        env.storage().instance().set(&crate::types::DataKey::Admin, &admin);
        crate::contract_owner_storage::set_contract_owner(&env, &admin);
        crate::storage::config::set_config(
            &env,
            &crate::types::Config {
                admin: admin.clone(),
                max_royalty_bps: crate::storage_constants::DEFAULT_ROYALTY_BPS,
                mint_cooldown_secs: 0,
                platform_fee_bps: 0,
            },
        );
        crate::contract_version::save_version(&env, crate::storage_constants::CONTRACT_VERSION);
        crate::contract_version::save_semantic_version(
            &env,
            &String::from_str(&env, crate::storage_constants::CONTRACT_SEMANTIC_VERSION),
        );
        crate::collection_info::set_name(
            &env,
            &String::from_str(&env, crate::collection_info::DEFAULT_NAME),
        );
        crate::collection_info::set_symbol(
            &env,
            &String::from_str(&env, crate::collection_info::DEFAULT_SYMBOL),
        );
        Ok(())
    }

    pub fn get_collection_symbol(env: Env) -> String {
        crate::collection_info::get_symbol(&env)
    }

    pub fn get_collection_name(env: Env) -> String {
        crate::collection_info::get_name(&env)
    }

    /// Return the semantic version of the deployed contract.
    pub fn get_contract_version(env: Env) -> String {
        crate::contract_version::get_contract_version(&env)
    }

    /// Return the original ClipCash clip ID mapped to `token_id`.
    pub fn get_clip_id(env: Env, token_id: TokenId) -> Result<u32, Error> {
        crate::clip_id_storage::get_clip_id(&env, token_id)
    }

    /// Return the NFT token ID mapped to `clip_id`.
    pub fn clip_id_to_token(env: Env, clip_id: u32) -> Result<TokenId, Error> {
        crate::clip_id_storage::clip_id_to_token(&env, clip_id)
    }

    /// Return `true` when `clip_id` is already mapped to an NFT.
    pub fn is_clip_mapped(env: Env, clip_id: u32) -> bool {
        crate::clip_id_storage::is_clip_mapped(&env, clip_id)
    }

    /// Mint a new NFT to `params.owner` (delegates to the atomic-mint executor).
    ///
    /// Exposed on the main contract so the full marketplace lifecycle
    /// (mint → list → buy) can be exercised end-to-end.
    pub fn mint(env: Env, params: crate::atomic_mint::MintParams) -> Result<TokenId, Error> {
        if !env.storage().instance().has(&crate::types::DataKey::Admin) {
            return Err(Error::NotInitialized);
        }
        crate::mint_authorization::require_mint_auth(&env, &params.owner)?;
        if crate::blacklist::is_blacklisted(&env, &params.owner) {
            return Err(Error::Unauthorized);
        }
        crate::atomic_mint::execute_atomic_mint(&env, &params)
    }

    pub fn get_config(env: Env) -> crate::types::Config {
        crate::storage::config::get_config(&env)
    }

    // ── Minting fee configuration (issue #1507) ──────────────────────────────

    /// Return the configured minting fee in basis points.
    pub fn get_minting_fee(env: Env) -> u32 {
        crate::chain_config::minting_fee::get_minting_fee(&env)
    }

    /// Set the minting fee in basis points (admin only).
    pub fn set_minting_fee(env: Env, admin: Address, fee_bps: u32) -> Result<(), Error> {
        crate::chain_config::minting_fee::set_minting_fee(&env, &admin, fee_bps)
    }

    // ── Burning fee configuration (issue #1508) ──────────────────────────────

    /// Return the configured burning fee in basis points.
    pub fn get_burning_fee(env: Env) -> u32 {
        crate::chain_config::burning_fee::get_burning_fee(&env)
    }

    /// Set the burning fee in basis points (admin only).
    pub fn set_burning_fee(env: Env, admin: Address, fee_bps: u32) -> Result<(), Error> {
        crate::chain_config::burning_fee::set_burning_fee(&env, &admin, fee_bps)
    }

    // ── Treasury wallet configuration (issue #1509) ──────────────────────────

    /// Return the configured treasury wallet address, if any.
    pub fn get_treasury_wallet(env: Env) -> Option<Address> {
        crate::chain_config::treasury_wallet::get_treasury_wallet(&env)
    }

    /// Set the treasury wallet address (admin only).
    pub fn set_treasury_wallet(
        env: Env,
        admin: Address,
        wallet: Address,
    ) -> Result<(), Error> {
        crate::chain_config::treasury_wallet::set_treasury_wallet(&env, &admin, &wallet)
    }

    // ── Emergency admin wallet configuration (issue #1510) ───────────────────

    /// Return the configured emergency admin wallet address, if any.
    pub fn get_emergency_admin(env: Env) -> Option<Address> {
        crate::chain_config::emergency_admin::get_emergency_admin(&env)
    }

    /// Set the emergency admin wallet address (admin only).
    pub fn set_emergency_admin(
        env: Env,
        admin: Address,
        wallet: Address,
    ) -> Result<(), Error> {
        crate::chain_config::emergency_admin::set_emergency_admin(&env, &admin, &wallet)
    }

    /// Clear the emergency admin wallet address (admin only).
    pub fn clear_emergency_admin(env: Env, admin: Address) -> Result<(), Error> {
        crate::chain_config::emergency_admin::clear_emergency_admin(&env, &admin)
    }

    /// Return whether `wallet` is the configured emergency admin.
    pub fn is_emergency_admin(env: Env, wallet: Address) -> bool {
        crate::chain_config::emergency_admin::is_emergency_admin(&env, &wallet)
    }

    pub fn set_config(
        env: Env,
        updater: Address,
        config: crate::types::Config,
    ) -> Result<(), crate::types::Error> {
        config_guard::guard_config_update(&env, &updater, &config)?;
        let previous = env
            .storage()
            .instance()
            .get::<_, crate::types::Config>(&crate::storage::keys::StorageKey::Config);
        crate::storage::config::set_config(&env, &config);
        if let Some(previous) = previous {
            let timestamp = env.ledger().timestamp();
            config_updated_event::emit_numeric_change(
                &env,
                types::ConfigField::PlatformFee,
                previous.platform_fee_bps as u64,
                config.platform_fee_bps as u64,
                &updater,
                timestamp,
            );
            config_updated_event::emit_numeric_change(
                &env,
                types::ConfigField::MaxRoyalty,
                previous.max_royalty_bps as u64,
                config.max_royalty_bps as u64,
                &updater,
                timestamp,
            );
            config_updated_event::emit_numeric_change(
                &env,
                types::ConfigField::MintCooldown,
                previous.mint_cooldown_secs,
                config.mint_cooldown_secs,
                &updater,
                timestamp,
            );
            config_updated_event::emit_address_change(
                &env,
                types::ConfigField::Admin,
                &previous.admin,
                &config.admin,
                &updater,
                timestamp,
            );
        }
        Ok(())
    }
}

// ─── Core types ───────────────────────────────────────────────────────────────
pub mod types;
pub use types::{
    ApprovalRevokedEvent, ApprovalScope, BatchId, BatchMintResponse, BurnEvent, ConfigField,
    ConfigUpdatedEvent, ConfigValue, ContractInitializedEvent, ContractPausedEvent,
    ContractUnpausedEvent,
    CreatorAssignedEvent, Listing, ListingId, ListingStatus, MetadataUpdatedEvent,
    MintSuccessResponse, NFTFrozenEvent, NFTMintedEvent, NFTUnfrozenEvent,
    RoyaltyFrozenEvent, RoyaltyPaidEvent, RoyaltyPayment, RoyaltyPaymentResult,
    RoyaltyPaymentsDisabledEvent, RoyaltyRecipient, RoyaltyUpdatedEvent,
    TransactionStatus, TransferEvent, TransferResult,
};
pub mod contract_version;
pub use contract_version::{
    get_contract_version, get_migration_version, get_upgrade_timestamp,
    get_version_record, read_version, save_semantic_version, save_version,
    store_migration_version, store_upgrade_timestamp, ContractVersionRecord,
};
pub mod default_royalty;
pub mod errors;
pub mod chain_config;

// ─── Centralized error infrastructure (issues #981–#984, #1378, #1379) ───────
pub mod error_infrastructure;
pub use error_infrastructure::{
    codes_for_module, error_code, name_for, ConfigurationError, InitializationError,
    ValidationError,
};
// Configuration errors (issue #1378): invalid fee, royalty limit, batch size,
// unsupported asset, and invalid configuration value.
pub use error_infrastructure::configuration::{
    invalid_batch_size, invalid_configuration_value, invalid_fee, invalid_royalty_limit,
    unsupported_asset, ConfigurationErrorKind,
};
// Validation error helpers (issue #1379): invalid address, amount, token ID,
// URI, timestamp, and configuration.
pub use error_infrastructure::validation::{
    invalid_address, invalid_amount, invalid_configuration, invalid_timestamp, invalid_token_id,
    invalid_uri, ValidationErrorKind,
};

// ─── Initialization errors (issue #1377) ─────────────────────────────────────
pub use error_infrastructure::InitializationError as InitError;

// ─── Metadata types ───────────────────────────────────────────────────────────
pub mod metadata;
pub use crate::metadata::{
    AnimationMetadata,
    Attribute,
    ClipMetadata,
    CollectionMetadata,
    CreatorMetadata,
    MetadataAttribute,
    MetadataImage,
    RoyaltyMetadata,
    TokenMetadata,
};

// ─── Mint pipeline ────────────────────────────────────────────────────────────
pub mod mint_request;
pub use mint_request::{BatchMintRequest, MintRequest};

pub mod transfer_request;
pub use transfer_request::{BatchTransferRequest, TransferRequest};
pub mod transfer_request_validator;
pub use transfer_request_validator::validate_transfer_request;
pub mod transfer_service;

// ─── Batch transfer validator (issue #1198) ────────────────────────────────────
/// Batch transfer validator — validates batch NFT transfers before execution
/// (issue #1198).
pub mod batch_transfer_validator;
pub use batch_transfer_validator::{
    validate_batch_size as validate_batch_transfer_size,
    validate_batch_transfer, validate_collection_sizes, validate_recipients,
    validate_token_ids as validate_batch_token_ids, BatchTransferInput, BatchTransferValidator,
};

pub mod listing_request;
pub use listing_request::ListingRequest;
pub mod purchase_request;
pub use purchase_request::PurchaseRequest;
pub mod listing_id_generator;
pub mod listing_expiration_validator;
pub use listing_expiration_validator::{
    is_expired as is_listing_expired, validate_listing_expiration, MIN_LISTING_DURATION_SECS,
};
pub mod listing_price_validator;
pub use listing_price_validator::{validate_listing_price, MAX_LISTING_PRICE};
pub mod listing_storage;
/// Listing authorization guard — verifies caller can create/modify a listing (issue #1070).
pub mod listing_auth_guard;
/// Listing cancellation guard — verifies caller can cancel a listing (issue #1264).
pub mod listing_cancellation_guard;
/// Listing modification guard — verifies caller can modify a listing (issue #1265).
pub mod listing_modification_guard;
/// Offer acceptance guard — verifies caller can accept an offer (issue #1266).
pub mod offer_acceptance_guard;

pub mod approval_granted_event;
pub mod batch_mint_event;
pub mod burn_event;
pub mod creator_event;
pub mod listing_cancelled_event;
pub mod mint_event;
pub mod nft_frozen_event;
pub mod nft_listed_event;
pub mod nft_sold_event;
pub mod nft_unfrozen_event;
pub mod offer_accepted_event;
pub mod offer_created_event;
pub mod royalty_assigned_event;
pub mod royalty_frozen_event;
pub mod royalty_paid_event;
pub mod royalty_updated_event;
pub mod transfer_event;


pub mod pause_event;


pub mod metadata_updated_event;

// ─── Royalty event emitters ──────────────────────────────────────────────────

pub mod mint_validator;
pub use mint_validator::{validate_batch_mint, validate_mint, validate_mint_request};
pub mod purchase_validator;
pub use purchase_validator::{
    validate_purchase, validate_purchase_for_token, validate_purchase_request,
};

// ─── Payment amount validator (issue #1206) ────────────────────────────────
/// Payment amount validator — validates payment amounts used by marketplace
/// and royalty operations (issue #1206).
pub mod payment_amount_validator;
pub use payment_amount_validator::{
    check_add_overflow, check_mul_overflow, check_sub_overflow, compute_bps_amount,
    validate_amount_within_bounds, validate_exact_payment, validate_non_negative,
    validate_non_zero, validate_positive, validate_positive_within_bounds, MAX_PAYMENT_AMOUNT,
};
// ─── Offer request validator (issue #1203) ─────────────────────────────────
/// Offer request validator — validates offers submitted for NFTs (issue #1203).
pub mod offer_request_validator;
pub use offer_request_validator::{
    validate_buyer, validate_nft_exists, validate_offer_amount, validate_offer_asset,
    validate_offer_expiration, validate_offer_request, OfferRequest,
};
// ─── Purchase request validator (issue #1202) ──────────────────────────────
/// Purchase request validator — validates NFT purchase requests before
/// marketplace settlement (issue #1202).
pub mod purchase_request_validator;
pub use purchase_request_validator::{
    validate_listing_exists, validate_listing_status, validate_purchase_amount,
    validate_purchase_asset, validate_purchase_buyer,
    validate_purchase_for_token as validate_purchase_for_token_v2,
    validate_purchase_request as validate_purchase_request_v2,
};

// ─── Centralized validator module (issues #1083, #1084, #1085) ───────────────
/// Centralized validator module — standard interface, result, and reusable
/// entry points organizing all contract validation logic (issues #1083–#1085).
pub mod validators;
pub use validators::{
    run_validator, standardize, validate_all, FnValidator, ValidationContext, ValidationResult,
    Validator,
};

/// Mint authorization guard — reusable check for all minting entry-points.
pub mod mint_authorization;
pub use mint_authorization::{
    is_minter, remove_approved_minter, require_mint_auth, set_approved_minter,
};

pub mod mint_service;
pub use mint_service::{execute_batch_mint, execute_mint, execute_mint_with_media, MintResult};

// ─── Storage modules ──────────────────────────────────────────────────────────
pub mod administrator_storage;
pub use administrator_storage::{
    add_admin, check_admin, get_admins, remove_admin,
};
pub mod blacklisted_clip_storage;
pub mod clip_id_storage;
pub use clip_id_storage::{
    clip_id_to_token, get_clip_id, is_clip_mapped, save_clip_id,
};
pub mod collection_supply;
pub mod contract_owner_storage;
pub mod creator_storage;
pub use creator_storage::{get_creator as get_nft_creator, save_creator};
pub mod event_counter_storage;
pub mod media_uri_storage;
pub mod metadata_manager;
pub mod minted_clip_index;
pub use minted_clip_index::{
    add_minted_clip, check_minted_clip, is_clip_minted,
};
pub mod minter_role_storage;
pub mod owner_storage;
pub mod royalty_storage;
pub mod storage;
/// Re-exports of the storage facade helpers (issue #1526).
///
/// External callers and tests can access these via `clips_nft::storage::*`
/// or directly from the crate root.
pub use storage::{get, has, remove, set, StorageError as StorageModuleError};
pub mod storage_cleanup;
pub mod storage_deserializer;
/// Storage read/write performance benchmark tests (issues #1190, #1565).
///
/// Measures storage read/write performance and documents the results.
pub mod storage_benchmark_tests;
/// Reusable storage-layer error definitions (issues #1185, #1560).
///
/// Provides `StorageNotFound`, `StorageConflict`, `InvalidStorageKey`, and
/// `DuplicateRecord` errors for storage operations.
pub mod storage_errors;
pub use storage_errors::{
    DuplicateRecord, InvalidStorageKey, StorageConflict, StorageError, StorageErrorKind,
    StorageNotFound,
};
/// Storage access guard — reusable authorization checks before storage
/// mutations (issue #1564).
///
/// Verifies permissions and returns storage errors on failure.
pub mod storage_guard;
pub use storage_guard::{
    require_storage_admin, require_storage_auth, require_storage_write_auth,
    verify_storage_permission,
};

// ─── Metadata types ───────────────────────────────────────────────────────────

pub use crate::metadata::{Attribute, ClipMetadata, CreatorMetadata, MetadataImage, TokenMetadata};

// ─── Metadata types (issue #1568) ─────────────────────────────────────────────
/// Base metadata module — manages all NFT metadata structures, helpers, and
/// validation logic (issue #1568).

pub use crate::metadata::{
    get_metadata, set_metadata, update_metadata, validate_metadata, Attribute, ClipMetadata,
    CreatorMetadata, MetadataImage, MetadataValidationError, TokenMetadata,
};
pub mod storage_serializer;
pub use storage_serializer::{
    deserialize_struct, serialize_struct, StorageSerializer,
};
pub mod storage_validator;
pub mod token_counter_storage;
pub mod token_metadata_storage;
pub mod token_storage;
pub mod token_uri_storage;
pub use token_uri_storage::{
    get_token_uri, save_token_uri, validate_token_uri,
};
pub mod total_supply;
pub mod verify_mint;
pub mod wallet_token_index;
pub use storage_deserializer::{
    deserialize_clip_id, deserialize_metadata, deserialize_owner, deserialize_royalty,
    deserialize_token, deserialize_token_uri, read_instance, read_persistent,
    require_persistent,
};

// ─── Minting feature modules (issues #665, #668, #669, #672) ─────────────────
pub mod preview_video_uri;
pub mod thumbnail_uri;

// ─── Minting storage tasks (issues #673–#676) ────────────────────────────────
pub mod creator_portfolio;
pub mod creator_royalty;
pub mod nft_collection;
pub mod owner_portfolio;
pub mod royalty_percentage;

// ─── Minting royalty / metadata tasks (issues #666, #667, #670, #671) ─────────
pub mod mint_metadata_link;
pub mod mint_metadata_uri;
pub mod mint_royalty_init;
pub mod royalty_earnings;
pub mod royalty_payment;
pub mod royalty_payment_replay;
pub mod royalty_recipient_validator;
pub use royalty_recipient_validator::{
    validate_royalty_recipient, validate_royalty_recipients, RoyaltyRecipientValidator,
};

// ─── Administrative / lifecycle events (issues #931–#934) ────────────────────
pub mod approval_revoked_event;
pub mod config_updated_event;


// ─── Guard / safety ───────────────────────────────────────────────────────────
pub mod blacklist;

pub mod frozen_token;
pub mod frozen_token_validator;
pub mod token_lifecycle;
pub mod operator_approval;
pub mod pause_guard;
pub mod pause_state;
pub mod token_approval;
pub mod transfer_guard;
/// Focused reusable transfer authorization guard (issue #1024).
pub mod transfer_auth_guard;
/// Focused recipient validation guard (issue #1025).
pub mod transfer_recipient_guard;
pub mod recipient_validator;

// ─── Metadata update guard (issue #1023) ─────────────────────────────────────
pub mod metadata_update_guard;
pub use metadata_update_guard::{
    check_metadata_update, guard_metadata_update, MetadataUpdateGuard,
};

// ─── Reusable transfer / minting guard errors (issues #989–#992) ─────────────
pub mod reusable_errors;
pub use reusable_errors::{
    already_exists::{
        ensure_token_does_not_exist, ensure_unique_token, TokenAlreadyExistsError,
    },
    frozen_token::{ensure_not_frozen, is_token_frozen, require_not_frozen, FrozenTokenError},
    invalid_recipient::{
        ensure_recipient, ensure_valid_recipient, is_valid_recipient, InvalidRecipientError,
    },
    self_transfer::{ensure_no_self_transfer, is_self_transfer, SelfTransferNotAllowedError},
};

// ─── Reusable mint / royalty errors (issues #1464–#1466) ─────────────────────
pub mod clip_already_minted_error;
pub use clip_already_minted_error::{
    ensure_clip_not_minted, require_clip_not_minted, ClipAlreadyMintedError,
};
pub mod invalid_royalty_error;
pub use invalid_royalty_error::{ensure_valid_royalty, require_valid_royalty};
pub mod unauthorized_mint_error;
pub use unauthorized_mint_error::{
    ensure_authorized_mint, require_authorized_mint, UnauthorizedMintError,
};

// ─── Royalty guards (issues #843, #847) ──────────────────────────────────────
// ─── Royalty guards (issues #843, #847, #1028) ───────────────────────────────
pub mod royalty_admin_guard;
pub mod royalty_emergency;
pub mod royalty_pause_guard;
/// Royalty authorization guard — unified pre-condition check for all sensitive
/// royalty configuration changes (issue #1028).
pub mod royalty_auth_guard;
pub use royalty_auth_guard::{
    require_royalty_admin_auth, require_royalty_auth, require_royalty_auth_no_token,
};

// ─── Centralized guards module (issues #1091, #1404) ────────────────────────
/// Centralized guard module — single discoverable entry point organizing all
/// authorization and validation guards used throughout the contract
/// (issues #1091, #1404).
pub mod guards;
pub use guards::{
    detect_replay_payment, is_payment_already_processed, record_payment_processed,
    require_admin_for_context, validate_royalty_recipient, validate_royalty_state,
    validate_royalty_within_maximum, AdminGuard,
    detect_replay_payment, is_payment_already_processed,
    record_payment_processed,
    validate_royalty_state, validate_royalty_within_maximum,
    // Guard traits and standardized result types.
    Guard, GuardContext, GuardResult,
    // Payment guards.
    require_payment_not_processed, require_valid_payment_amount,
    // Royalty guards.
    require_royalty_recipient_valid, require_royalty_state_valid,
    require_royalty_within_maximum,
};

// ─── NFT Offer Struct — dedicated buyer-offer representation ─────────────────
/// Dedicated NFT offer struct — canonical buyer-offer type satisfying all
/// acceptance criteria fields (offer_id, token_id, buyer, offer_amount,
/// payment_asset, expiration, status).
pub mod nft_offer;
pub use nft_offer::{NftOffer, NftOfferStatus};

// ─── Centralized Authorization Module ────────────────────────────────────────
/// Centralized authorization module — single source of truth for all
/// authorization logic, organized by contract feature (admin, minting,
/// marketplace, royalty).
pub mod authorization;

// ─── Marketplace (issues #851, #862) ─────────────────────────────────────────
pub mod marketplace;

// ─── Marketplace settlement (issues #1232, #1234, #1236) ─────────────────────
/// Marketplace settlement — proceeds distribution and sold-listing persistence.
pub mod marketplace_settlement;

// ─── Purchase state guard (issue #1027) ──────────────────────────────────────
/// Purchase state guard — verifies an NFT listing is purchasable (issue #1027).
pub mod purchase_state_guard;
pub use purchase_state_guard::{
    check_listing_active, check_listing_exists, check_listing_not_expired,
    check_listing_not_sold, get_purchasable_listing, require_purchasable,
    require_purchasable_listing,
};

// ─── Ownership authorization guard (issue #1089) ───────────────────────────────
/// Ownership authorization guard — verifies caller owns an NFT (issue #1089).
pub mod ownership_guard;
pub use ownership_guard::{
    check_caller_is_owner, get_owner_for_token, require_owner,
};

// ─── Admin access control guard (issue #1090) ────────────────────────────────
/// Admin access control guard — restricts admin operations (issue #1090).
pub mod admin_access_control_guard;
pub use admin_access_control_guard::{
    check_caller_is_admin, get_configured_admin, require_admin,
};

// ─── Admin authorization (issue #1253) ───────────────────────────────────────
/// Admin authorization — canonical guard restricting administrative operations
/// to the configured contract administrator (issue #1253).
pub mod admin_authorization;
pub use admin_authorization::{
    get_admin, require_admin_authorization, verify_admin_caller,
};

// ─── Administrator role definition (issue #1255) ─────────────────────────────
/// Administrator role — defines the admin role, its permitted operations, and
/// guards that protect every admin-only entry point (issue #1255).
pub mod administrator_role;
pub use administrator_role::{
    is_admin_operation_permitted, require_admin_for, require_administrator,
    AdminOperation, AdminPermission,
};

// ─── Role assignment (issue #1256) ───────────────────────────────────────────
/// Role assignment — controlled grant and revocation of roles by authorized
/// role managers (issue #1256).
pub mod role_assignment;
pub use role_assignment::{
    assign_role, has_role, require_role_manager, revoke_role,
    validate_assignment_target, AssignableRole,
};

// ─── Guard composition framework (issue #1091) ───────────────────────────────
/// Guard composition framework — combines multiple guards (issue #1091).
pub mod guard_composition;
pub use guard_composition::{sequence, GuardBuilder, GuardComposition};

// ─── Operator approval guard (issue #1092) ────────────────────────────────────
/// Operator approval guard — validates operator authorization (issue #1092).
pub mod operator_approval_guard;
pub use operator_approval_guard::{
    check_operator_approved, get_operator_approval, require_operator_approval, ApprovalType,
};

// ─── Operator validator (issue #1197) ─────────────────────────────────────────
/// Operator validator — validates NFT operators before granting or using
/// transfer permissions (issue #1197).
pub mod operator_validator;
pub use operator_validator::{
    validate_operator, validate_operator_address, validate_operator_combination,
    validate_owner_address, OperatorInput, OperatorValidator,
};

// ─── Token approval authorization guard (issue #1259) ─────────────────────────
/// Token approval authorization guard — validates token approval authorization (issue #1259).
pub mod token_approval_auth_guard;
pub use token_approval_auth_guard::{
    authorize_and_grant_approval, authorize_and_revoke_approval, check_approval_authority,
    check_target_operator_valid, require_operator_for_all_auth, require_token_approval_auth,
    require_token_approval_revoke_auth, validate_target_operator,
};
pub use token_approval_auth_guard as token_approval_auth;

// ─── NFT existence validation guard (issue #1093) ─────────────────────────────
/// NFT existence guard — validates NFT existence before operations (issue #1093).
pub mod nft_existence_guard;
pub use nft_existence_guard::{
    check_token_exists, guard_token_exists, require_token_exists,
    require_token_exists_for_context, TokenExistenceGuard,
};

// ─── Freeze state guard (issue #1094) ──────────────────────────────────────────
/// Freeze state guard — prevents operations on frozen NFTs (issue #1094).
pub mod freeze_state_guard;
pub use freeze_state_guard::{
    get_freeze_state, require_not_frozen_or_admin,
};

// ─── Owner validation guard (issue #1095) ──────────────────────────────────────
/// Owner validation guard — validates NFT owner matches expected (issue #1095).
pub mod owner_validation_guard;
pub use owner_validation_guard::{
    check_owner_matches, get_current_owner, require_owner_matches,
};

// ─── Standardized guard architecture ───────────────────────────────────────────
/// Guard result types — standardized success/failure states for all guards.
pub mod guard_result;
pub use guard_result::GuardResult;


/// Common interface pattern for all guard implementations.
pub mod guard_interface;
pub use guard_interface::{Guard, GuardContext, GuardOutcome};

/// Token frozen guard — prevents operations against frozen NFTs (issue #1416).
pub mod token_frozen_guard;
pub use token_frozen_guard::{
    is_token_frozen as is_token_frozen_guard, require_token_not_frozen as require_token_unfrozen,
    require_token_not_frozen_or_admin, TokenFrozenGuard,
};

/// Guard validator — executes guards before protected operations.
pub mod guard_validator;
pub use guard_validator::{execute_guard, execute_guards, GuardValidator};

/// Guard execution helper — evaluates guards before a protected operation
/// and maps validation failures to the appropriate contract error (issue #1407).
pub mod guard_execution_helper;
pub use guard_execution_helper::{
    execute, execute_all, execute_before, GuardExecutionHelper,
};

/// NFT state guard — validates NFT active state before operations.
pub mod nft_state_guard;
pub use nft_state_guard::{
    is_token_active, require_token_active, require_token_not_frozen,
    token_exists, token_is_frozen, NftStateGuard,
};

// ─── Configuration ────────────────────────────────────────────────────────────
pub mod config;
pub use config::{ConfigService, MAX_BATCH_MINT_SIZE, MAX_COLLECTION_SIZE};
pub mod config_service;
pub use config_service::ConfigService as ConfigurationService;
pub mod config_guard;
pub mod config_validator;
// Configuration error types (issue #1522): invalid fee, address, URI, limit,
// and unauthorized configuration update.
pub use error_infrastructure::configuration::{
    InvalidAddress as ConfigInvalidAddress, InvalidFee, InvalidLimit, InvalidURI,
    UnauthorizedConfigurationUpdate,
};
pub mod init_guard;
pub mod initialization_validator;
pub use initialization_validator::{
    validate_initialization, validate_initialization_params,
    validate_initialization_parameters, validate_initialization_values,
    InitializationParams,
};
pub mod reentrancy_guard;
pub mod validation_pipeline;
pub use validation_pipeline::ValidationPipeline;
/// Shared reusable validation helper primitives (issue #1087).
pub mod validation_helpers;
pub mod storage_constants;
/// Alias for [`CONTRACT_VERSION`]; retained for backward compatibility.
pub use storage_constants::CONTRACT_VERSION as VERSION;
pub use storage_constants::{
    DEFAULT_NEXT_BATCH_ID, KEY_PREFIX_APPROVAL, KEY_PREFIX_BATCH, KEY_PREFIX_BLACKLIST,
    KEY_PREFIX_CLIP_ID, KEY_PREFIX_COLLECTION, KEY_PREFIX_CONFIG, KEY_PREFIX_CREATOR,
    KEY_PREFIX_FROZEN, KEY_PREFIX_LISTING, KEY_PREFIX_MEDIA_URI, KEY_PREFIX_METADATA,
    KEY_PREFIX_MINTER, KEY_PREFIX_NONCE, KEY_PREFIX_OFFER, KEY_PREFIX_OPERATOR,
    KEY_PREFIX_OWNER, KEY_PREFIX_PAUSE, KEY_PREFIX_ROYALTY, KEY_PREFIX_SIGNATURE,
    KEY_PREFIX_TOKEN, KEY_PREFIX_TOKEN_URI, KEY_PREFIX_TREASURY, KEY_PREFIX_WALLET_INDEX,
    MAX_BATCH_SIZE, MAX_METADATA_SIZE, MAX_URI_LENGTH,
};

// ─── Domain / feature modules ─────────────────────────────────────────────────
pub mod clip_info_metadata;
pub mod clip_metadata;
pub mod metadata_config;
pub mod metadata_repository;
pub mod metadata_size;
pub mod metadata_timestamps;
pub mod metadata_update_policy;
pub mod metadata_uri_builder;
pub mod metadata_uri_validator;
pub mod metadata_validator;
pub mod metadata_version;
pub use metadata_version::{
    get_metadata_version, get_version, MetadataVersion, DEFAULT_METADATA_VERSION,
};
pub mod migration;
pub use migration::{is_fully_migrated, migrate_to_current, run_migrations};
pub mod net_seller_amount;
pub use net_seller_amount::{calculate_net_seller_amount, NetSellerAmount};
pub mod marketplace_fee;
pub mod payment_currency;
pub mod platform_fee;
pub mod platform_recipient;
pub mod platform_revenue;
pub use platform_revenue::{
    get_platform_revenue, save_platform_revenue, update_platform_revenue,
};
pub mod royalty_config;
pub use royalty_config::RoyaltyConfig;
/// Standardized invalid-royalty errors (issue #1401).
pub mod royalty_errors;
pub use royalty_errors::{
    validate_royalty_config, InvalidRoyaltyError, RoyaltyValidationOutcome,
};
/// Standardized duplicate-payment error (issue #1402).
pub mod duplicate_payment_error;
pub use duplicate_payment_error::{
    ensure_not_duplicate_payment, is_duplicate_payment, mark_payment_processed,
    DuplicatePaymentError,
};
pub mod royalty_recipient_validation;
pub use royalty_recipient_validation::{
    validate_royalty_recipient as validate_recipient, validate_royalty_recipient_address,
};
pub mod maximum_royalty;
pub use maximum_royalty::{
    allowed_royalty_bps, get_max_royalty_bps, has_max_royalty_bps, set_max_royalty_bps,
    validate_max_royalty_bps, validate_royalty_within_max,
};
pub mod nft_royalty_storage;
pub use nft_royalty_storage::{
    get_nft_royalty_config, has_nft_royalty_config, set_nft_royalty_config,
};
/// Consolidated royalty storage — canonical save/update/retrieve API for
/// per-NFT royalty records (issue #1540).
pub mod royalty_storage;
pub use royalty_storage::{
    get_royalty, require_royalty, save_royalty, update_royalty, RoyaltyRecord,
};
pub mod royalty_percentage_validator;
pub use royalty_percentage_validator::{validate_royalty_percentage, RoyaltyPercentageValidator};
/// Reusable royalty recipient + percentage struct (issue #1462).
pub mod royalty_info_struct;
pub use royalty_info_struct::{new_royalty_info, validate_royalty_info};
pub mod royalty_history;
pub use royalty_history::{
    get_payment_history, get_royalty_history, record_payment, record_royalty_payment,
};
pub mod royalty_recipient;
pub mod royalty_recipient_index;
pub mod royalty_recipient_storage;
pub use royalty_recipient_storage::{get_recipient, save_recipient, update_recipient};
pub mod royalty_recipient_struct;
pub use royalty_recipient_struct::{new_royalty_recipient, validate_royalty_recipient_struct};
pub mod royalty_authorization;
pub mod royalty_validator;
pub mod safe_math;
pub use royalty_authorization::authorize_royalty_update;
pub mod royalty_freeze;
pub use royalty_freeze::{freeze_royalty, is_royalty_frozen};
pub mod royalty_lifecycle;
pub use royalty_lifecycle::{royalty_state, validate_state_for_update, RoyaltyLifecycleState};
pub mod royalty_updater;
pub use royalty_updater::update_royalty_configuration;
pub mod royalty_calculation;
pub use royalty_calculation::{basis_point_percentage, calculate_royalty_amount, is_zero_royalty};
pub mod royalty_validation_pipeline;
pub use royalty_validation_pipeline::{
    validate_royalty_configuration, validate_royalty_operation,
    validate_token_exists,
};
pub mod social_platform;
pub mod video_reference;
pub mod virality_score;

// ─── Transaction deduction validator (issue #807) ────────────────────────────
pub mod transaction_deduction_validator;

// ─── Royalty asset validator (issue #810) ───────────────────────────────────
pub mod royalty_asset_validator;

// ─── Atomic mint executor ─────────────────────────────────────────────────────
pub mod atomic_mint;
#[cfg(not(target_arch = "wasm32"))]
pub use atomic_mint::AtomicMintContract;

// ─── Centralized event module ─────────────────────────────────────────────────
pub mod events;

// ─── Standardized error catalog (issues #985–#988, #1382) ────────────────────
pub mod error_catalog;
pub use error_catalog::{
    categorize_by_code, ensure_owner, ensure_token_exists, is_owner, require_token_exists,
    ErrorCategory, TokenNotFoundError, UnauthorizedOwnerError,
};

// ─── Error category constants (issue #1380) ─────────────────────────────────
pub use error_catalog::ErrorCategory as Category;
// ─── Event helpers and conventions (issues #907, #908, #909, #910) ────────────
pub mod event_topics;
pub mod nft_event_helper;
pub mod address_event_helper;

pub mod batch_id_storage;
pub mod nonce_storage;
pub mod signature_replay_storage;
pub use signature_replay_storage::hash_signature;
pub mod token_id_generator;
pub mod token_owner_storage;

/// Token ID validator — validates NFT token identifiers before contract operations.
pub mod token_id_validator;

/// Creator address validator — validates creator addresses associated with NFTs.
pub mod creator_address_validator;
pub use creator_address_validator::{
    get_creator, has_creator, validate_creator_address, validate_creator_assignment,
    verify_creator_association,
};

// ─── Creator authorization storage (issue #1249) ─────────────────────────────
/// Per-token authorized delegate storage — tracks the explicitly authorized
/// account that may act on a creator's behalf (issue #1249).
pub mod creator_auth_storage;
pub use creator_auth_storage::{
    get_authorized_account, has_authorized_account, is_authorized_account,
    remove_authorized_account, require_authorized_account, set_authorized_account,
};

// ─── Creator authorization guard (issue #1249) ───────────────────────────────
/// Creator authorization guard — restricts creator-specific operations to the
/// registered creator or an explicitly authorized delegate (issue #1249).
pub mod creator_guard;
pub use creator_guard::{
    is_creator_or_authorized, require_creator, require_creator_or_authorized,
};

// ─── Caller identity validator ────────────────────────────────────────────────
/// Caller identity validator — validates caller identity before executing
/// operations that require authentication.
pub mod caller_validator;
pub use caller_validator::{
    caller_has_role, get_caller, is_admin_caller, reject_blacklisted, reject_self_call,
    require_caller_role, validate_caller, CallerRole,
};

// ─── Role-Based Access Control (issue #1254) ──────────────────────────────────
/// Role-based access control — maps roles to permitted actions and validates
/// callers before protected operations (issue #1254).
pub mod role_based_access_control;
pub use role_based_access_control::{
    caller_may_perform, check_caller_action, require_role, resolve_role, role_permits_action,
    ContractAction, ContractRole, RoleContext,
};
pub use token_id_validator::{
    validate_token_id, validate_token_id_format, validate_token_id_formats, validate_token_ids,
    INVALID_TOKEN_ID_SENTINEL,
};

// ─── ClipsNftContract — primary on-chain contract ─────────────────────────────
//
// This is the main deployable contract that exposes all public entry points.
// Storage helper functions live in their respective modules; this impl block
// wires them to the Soroban ABI.

/// The primary ClipCash NFT contract.
///
/// Exposes all public entry points:
/// - Contract initialization (`init`)
/// - Default royalty configuration (`set_default_royalty_bps`, `get_default_royalty_bps`)
///
/// Storage delegation pattern: each entry point validates caller auth, then
/// delegates to the appropriate storage module.
#[contract]
pub struct ClipsNftContract;

#[contractimpl]
impl ClipsNftContract {
    // ── Initialization ────────────────────────────────────────────────────────

    /// Initialize the contract, recording `admin` as the sole administrator.
    ///
    /// Must be called exactly once before any other entry point. Subsequent
    /// calls fail with [`Error::AlreadyInitialized`].
    pub fn init(env: Env, admin: Address) -> Result<(), Error> {
        init_guard::require_not_initialized(&env)?;
        initialization_validator::validate_owner_address(&env, &admin)?;
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::NextTokenId, &0u32);
        env.storage().instance().set(
            &DataKey::NextBatchId,
            &crate::storage_constants::DEFAULT_NEXT_BATCH_ID,
        );
        crate::contract_version::save_version(
            &env,
            crate::storage_constants::CONTRACT_VERSION,
        );
        crate::contract_version::save_semantic_version(
            &env,
            &String::from_str(
                &env,
                crate::storage_constants::CONTRACT_SEMANTIC_VERSION,
            ),
        );
        crate::collection_info::set_name(
            &env,
            &String::from_str(&env, crate::collection_info::DEFAULT_NAME),
        );
        crate::collection_info::set_symbol(
            &env,
            &String::from_str(&env, crate::collection_info::DEFAULT_SYMBOL),
        );
        events::initialization::emit_contract_initialized(
            &env,
            &admin,
            env.ledger().timestamp(),
            crate::storage_constants::CONTRACT_VERSION,
        );
        Ok(())
    }

    /// Initialize all persisted collection and fee parameters.
    ///
    /// Like [`Self::init`], this may only be called once. A repeated call
    /// returns [`Error::AlreadyInitialized`].
    pub fn initialize(
        env: Env,
        params: InitializationParams,
    ) -> Result<(), Error> {
        init_guard::require_not_initialized(&env)?;
        initialization_validator::validate_initialization(&env, &params)?;

        env.storage().instance().set(&DataKey::Admin, &params.owner);
        crate::contract_owner_storage::set_contract_owner(&env, &params.owner);
        env.storage().instance().set(&DataKey::NextTokenId, &0u32);
        env.storage().instance().set(
            &DataKey::NextBatchId,
            &crate::storage_constants::DEFAULT_NEXT_BATCH_ID,
        );
        crate::contract_version::save_version(
            &env,
            crate::storage_constants::CONTRACT_VERSION,
        );
        crate::contract_version::save_semantic_version(
            &env,
            &String::from_str(
                &env,
                crate::storage_constants::CONTRACT_SEMANTIC_VERSION,
            ),
        );
        crate::default_royalty::set_default_royalty_bps(
            &env,
            params.royalty_percentage_bps,
        )?;
        crate::platform_fee::set_platform_fee(&env, params.platform_fee_bps)?;
        crate::collection_info::set_name(&env, &params.collection_name);
        crate::collection_info::set_symbol(&env, &params.collection_symbol);
        Ok(())
    }

    /// Return the persisted NFT collection symbol.
    pub fn get_collection_symbol(env: Env) -> soroban_sdk::String {
        crate::collection_info::get_symbol(&env)
    }

    /// Descriptive alias for collection symbol callers.
    pub fn get_symbol(env: Env) -> soroban_sdk::String {
        crate::collection_info::get_symbol(&env)
    }

    /// Return the persisted NFT collection name.
    pub fn get_collection_name(env: Env) -> soroban_sdk::String {
        crate::collection_info::get_name(&env)
    }

    /// Return the semantic version of the deployed contract.
    pub fn get_contract_version(env: Env) -> soroban_sdk::String {
        crate::contract_version::get_contract_version(&env)
    }

    // ── Clip ID storage (issue #1537) ────────────────────────────────────────

    /// Return the original ClipCash clip ID mapped to `token_id`.
    pub fn get_clip_id(env: Env, token_id: TokenId) -> Result<u32, Error> {
        crate::clip_id_storage::get_clip_id(&env, token_id)
    }

    /// Return the NFT token ID mapped to `clip_id`.
    pub fn clip_id_to_token(env: Env, clip_id: u32) -> Result<TokenId, Error> {
        crate::clip_id_storage::clip_id_to_token(&env, clip_id)
    }

    /// Return `true` when `clip_id` is already mapped to an NFT.
    pub fn is_clip_mapped(env: Env, clip_id: u32) -> bool {
        crate::clip_id_storage::is_clip_mapped(&env, clip_id)
    }

    // ── Global configuration (issue #975) ────────────────────────────────────

    pub fn get_config(env: Env) -> Option<crate::config::Config> {
        config::get_config(&env)
    }

    // ── Minting fee configuration (issue #1507) ──────────────────────────────

    /// Return the configured minting fee in basis points.
    pub fn get_minting_fee(env: Env) -> u32 {
        crate::chain_config::minting_fee::get_minting_fee(&env)
    }

    /// Set the minting fee in basis points (admin only).
    pub fn set_minting_fee(env: Env, admin: Address, fee_bps: u32) -> Result<(), Error> {
        crate::chain_config::minting_fee::set_minting_fee(&env, &admin, fee_bps)
    }

    // ── Burning fee configuration (issue #1508) ──────────────────────────────

    /// Return the configured burning fee in basis points.
    pub fn get_burning_fee(env: Env) -> u32 {
        crate::chain_config::burning_fee::get_burning_fee(&env)
    }

    /// Set the burning fee in basis points (admin only).
    pub fn set_burning_fee(env: Env, admin: Address, fee_bps: u32) -> Result<(), Error> {
        crate::chain_config::burning_fee::set_burning_fee(&env, &admin, fee_bps)
    }

    // ── Treasury wallet configuration (issue #1509) ──────────────────────────

    /// Return the configured treasury wallet address, if any.
    pub fn get_treasury_wallet(env: Env) -> Option<Address> {
        crate::chain_config::treasury_wallet::get_treasury_wallet(&env)
    }

    /// Set the treasury wallet address (admin only).
    pub fn set_treasury_wallet(
        env: Env,
        admin: Address,
        wallet: Address,
    ) -> Result<(), Error> {
        crate::chain_config::treasury_wallet::set_treasury_wallet(&env, &admin, &wallet)
    }

    // ── Emergency admin wallet configuration (issue #1510) ───────────────────

    /// Return the configured emergency admin wallet address, if any.
    pub fn get_emergency_admin(env: Env) -> Option<Address> {
        crate::chain_config::emergency_admin::get_emergency_admin(&env)
    }

    /// Set the emergency admin wallet address (admin only).
    pub fn set_emergency_admin(
        env: Env,
        admin: Address,
        wallet: Address,
    ) -> Result<(), Error> {
        crate::chain_config::emergency_admin::set_emergency_admin(&env, &admin, &wallet)
    }

    /// Clear the emergency admin wallet address (admin only).
    pub fn clear_emergency_admin(env: Env, admin: Address) -> Result<(), Error> {
        crate::chain_config::emergency_admin::clear_emergency_admin(&env, &admin)
    }

    /// Return whether `wallet` is the configured emergency admin.
    pub fn is_emergency_admin(env: Env, wallet: Address) -> bool {
        crate::chain_config::emergency_admin::is_emergency_admin(&env, &wallet)
    }

    pub fn set_config(
        env: Env,
        updater: Address,
        config: crate::config::Config,
    ) -> Result<(), Error> {
        config::set_config(&env, config, updater)
    }

    // ── Default royalty configuration (issues #486, #485, #483) ─────────────

    /// Store the contract-wide default royalty basis points.
    ///
    /// This value is applied to newly minted NFTs when no per-token royalty
    /// is explicitly provided.
    ///
    /// # Authorization
    /// Caller must be the contract admin.
    ///
    /// # Validation
    /// `bps` must be in `0..=10_000` (0 %–100 %). Returns
    /// [`Error::InvalidBasisPoints`] for out-of-range values.
    ///
    /// # Storage
    /// Written to `DataKey::DefaultRoyaltyBps` in instance storage.
    pub fn set_default_royalty_bps(env: Env, admin: Address, bps: u32) -> Result<(), Error> {
        config_guard::require_config_admin(&env, &admin)?;
        let previous = default_royalty::get_default_royalty_bps(&env);
        default_royalty::set_default_royalty_bps(&env, bps)?;
        config_updated_event::emit_numeric_change(
            &env,
            types::ConfigField::DefaultRoyalty,
            previous as u64,
            bps as u64,
            &admin,
            env.ledger().timestamp(),
        );
        Ok(())
    }

    /// Return the current contract-wide default royalty in basis points.
    pub fn get_default_royalty_bps(env: Env) -> u32 {
        default_royalty::get_default_royalty_bps(&env)
    }

    /// Set the platform fee in basis points collected during marketplace transactions.
    ///
    /// # Authorization
    /// Caller must be the contract admin.
    ///
    /// # Validation
    /// `fee_bps` must be in `0..=1_000` (0 %–10 %). Returns
    /// [`Error::InvalidBasisPoints`] when the maximum platform fee is exceeded.
    ///
    /// Emits a `"cfg_updt"` event with the previous and new values when the
    /// configured fee changes.
    pub fn set_platform_fee(env: Env, admin: Address, fee_bps: u32) -> Result<(), Error> {
        config_guard::require_config_admin(&env, &admin)?;
        let previous = platform_fee::get_platform_fee(&env);
        platform_fee::set_platform_fee(&env, fee_bps)?;
        config_updated_event::emit_numeric_change(
            &env,
            types::ConfigField::PlatformFee,
            previous as u64,
            fee_bps as u64,
            &admin,
            env.ledger().timestamp(),
        );
        Ok(())
    }

    /// Return the current platform fee in basis points (defaults to `0`).
    pub fn get_platform_fee(env: Env) -> u32 {
        platform_fee::get_platform_fee(&env)
    }

    // ── Marketplace transaction fee configuration ────────────────────────────

    /// Set the marketplace transaction fee in basis points, stored separately
    /// from creator royalty fees and platform fees.
    ///
    /// # Authorization
    /// Caller must be the contract admin.
    ///
    /// # Validation
    /// `fee_bps` must be in `0..=1_000` (0 %–10 %). Returns
    /// [`Error::InvalidBasisPoints`] when the maximum marketplace fee is exceeded.
    ///
    /// Emits a `"cfg_updt"` event with the previous and new values when the
    /// configured fee changes.
    pub fn set_marketplace_fee(env: Env, admin: Address, fee_bps: u32) -> Result<(), Error> {
        config_guard::require_config_admin(&env, &admin)?;
        let previous = marketplace_fee::get_marketplace_fee(&env);
        marketplace_fee::set_marketplace_fee(&env, fee_bps)?;
        config_updated_event::emit_numeric_change(
            &env,
            types::ConfigField::MarketplaceFee,
            previous as u64,
            fee_bps as u64,
            &admin,
            env.ledger().timestamp(),
        );
        Ok(())
    }

    /// Return the current marketplace transaction fee in basis points (defaults to `0`).
    pub fn get_marketplace_fee(env: Env) -> u32 {
        marketplace_fee::get_marketplace_fee(&env)
    }

    /// Set the maximum metadata size in bytes.
    ///
    /// Emits a `"cfg_updt"` event with the previous and new values when the
    /// configured limit changes.
    pub fn set_max_metadata_size(env: Env, admin: Address, size: u32) -> Result<(), Error> {
        config_guard::require_config_admin(&env, &admin)?;
        let previous = metadata_config::get_max_metadata_size(&env);
        metadata_config::set_max_metadata_size(&env, size)?;
        config_updated_event::emit_numeric_change(
            &env,
            types::ConfigField::MaxMetadataSize,
            previous as u64,
            size as u64,
            &admin,
            env.ledger().timestamp(),
        );
        Ok(())
    }

    // ── Maximum royalty configuration (issue #782) ───────────────────────────

    /// Store the configurable contract-wide maximum royalty ceiling in basis
    /// points.
    ///
    /// Administrators use this setting to define the highest royalty percentage
    /// a creator may assign. It is applied by royalty validation so that no
    /// royalty write may exceed the stored ceiling.
    ///
    /// # Authorization
    /// Caller must be the contract admin.
    ///
    /// # Validation
    /// `bps` must be in `0..=10_000` (0 %–100 %). Returns
    /// [`Error::InvalidBasisPoints`] for out-of-range values.
    ///
    /// # Storage
    /// Written to `DataKey::MaximumRoyaltyBps` in instance storage.
    ///
    /// Emits a `"cfg_updt"` event with the previous and new values when the
    /// configured maximum changes.
    pub fn set_max_royalty_bps(env: Env, admin: Address, bps: u32) -> Result<(), Error> {
        config_guard::require_config_admin(&env, &admin)?;
        let previous = maximum_royalty::get_max_royalty_bps(&env);
        maximum_royalty::set_max_royalty_bps(&env, bps)?;
        config_updated_event::emit_numeric_change(
            &env,
            types::ConfigField::MaxRoyalty,
            previous as u64,
            bps as u64,
            &admin,
            env.ledger().timestamp(),
        );
        Ok(())
    }

    /// Return the current contract-wide maximum royalty ceiling in basis points.
    ///
    /// Falls back to the hard upper bound (10 000 bps = 100 %) when no explicit
    /// ceiling has been configured.
    pub fn get_max_royalty_bps(env: Env) -> u32 {
        maximum_royalty::get_max_royalty_bps(&env)
    }

    // ── Pause lifecycle (issues #933, #934) ──────────────────────────────────

    /// Pause the contract, blocking every entry point guarded by
    /// [`pause_guard::require_not_paused`] (issue #933).
    ///
    /// Emits a `"cfg_pause"` [`ContractPausedEvent`] carrying the administrator,
    /// the ledger timestamp, and an optional free-text `reason`.
    ///
    /// # Errors
    /// - [`Error::NotInitialized`] if the contract has not been initialized.
    /// - [`Error::UnauthorizedConfigurationUpdate`] if `admin` is not the
    ///   contract administrator.
    /// - [`Error::ContractPaused`] if the contract is already paused, so a
    ///   received event always marks a real state change.
    pub fn pause(
        env: Env,
        admin: Address,
        reason: Option<soroban_sdk::String>,
    ) -> Result<(), Error> {
        config_guard::require_config_admin(&env, &admin)?;
        if pause_state::get_pause_state(&env) {
            return Err(Error::ContractPaused);
        }
        pause_state::save_pause_state(&env, true);
        pause_event::emit_contract_paused(&env, &admin, reason, env.ledger().timestamp());
        Ok(())
    }

    /// Resume a paused contract (issue #934).
    ///
    /// Emits a `"cfg_pause"` [`ContractUnpausedEvent`] carrying the
    /// administrator and the ledger timestamp.
    ///
    /// # Errors
    /// - [`Error::NotInitialized`] if the contract has not been initialized.
    /// - [`Error::UnauthorizedConfigurationUpdate`] if `admin` is not the
    ///   contract administrator.
    /// - [`Error::NotPaused`] if the contract is not currently paused.
    pub fn unpause(env: Env, admin: Address) -> Result<(), Error> {
        config_guard::require_config_admin(&env, &admin)?;
        if !pause_state::get_pause_state(&env) {
            return Err(Error::NotPaused);
        }
        pause_state::save_pause_state(&env, false);
        pause_event::emit_contract_unpaused(&env, &admin, env.ledger().timestamp());
        Ok(())
    }

    /// Return `true` while the contract is paused.
    pub fn is_paused(env: Env) -> bool {
        pause_state::get_pause_state(&env)
    }

    // ── Approval revocation (issue #931) ─────────────────────────────────────

    /// Grant a single-token transfer approval.
    pub fn approve(
        env: Env,
        caller: Address,
        operator: Address,
        token_id: TokenId,
    ) -> Result<(), Error> {
        pause_guard::require_not_paused(&env)?;
        caller.require_auth();
        token_lifecycle::require_active(&env, token_id)?;
        token_owner_storage::verify_owner(&env, token_id, &caller)?;
        if operator == caller || operator == env.current_contract_address() {
            return Err(Error::InvalidRecipient);
        }
        token_approval::save_approval_checked(&env, token_id, &operator)
    }

    /// Grant or revoke operator approval for all tokens owned by the caller.
    pub fn set_approval_for_all(
        env: Env,
        owner: Address,
        operator: Address,
        approved: bool,
    ) -> Result<(), Error> {
        pause_guard::require_not_paused(&env)?;
        owner.require_auth();
        if operator == owner {
            return Err(Error::InvalidRecipient);
        }
        if approved {
            operator_approval::save_operator_checked(&env, &owner, &operator)
        } else {
            operator_approval::revoke_operator_checked(&env, &owner, &operator)
        }
    }

    pub fn get_approved(env: Env, token_id: TokenId) -> Option<Address> {
        token_approval::get_approval(&env, token_id)
    }

    pub fn is_approved_for_all(env: Env, owner: Address, operator: Address) -> bool {
        operator_approval::is_operator(&env, &owner, &operator)
    }

    /// Revoke a single-token approval.
    ///
    /// Only the token owner may revoke a single-token approval. Unauthorized
    /// callers are rejected and valid approvals are preserved on failure.
    ///
    /// # Errors
    /// - [`Error::ContractPaused`]   — contract is currently paused.
    /// - [`Error::TokenNotFound`]    — token does not exist.
    /// - [`Error::Unauthorized`]     — caller is not the token owner.
    /// - [`Error::ApprovalNotFound`] — no approval exists to revoke.
    pub fn revoke_approval(
        env: Env,
        caller: Address,
        token_id: TokenId,
    ) -> Result<(), Error> {
        // Guard 1: contract must not be paused.
        pause_guard::require_not_paused(&env)?;
        // Guard 2: require a signed authorization envelope from the caller.
        caller.require_auth();
        // Guard 3: token must be active (not burned / non-existent).
        token_lifecycle::require_active(&env, token_id)?;
        // Guard 4: verify the caller is the token owner — rejects unauthorized callers
        // and preserves valid approvals when this check fails.
        token_owner_storage::verify_owner(&env, token_id, &caller)?;
        token_approval::revoke_approval_checked(&env, &caller, token_id).map(|_| ())
    }

    /// Revoke an operator approval.
    ///
    /// Only the owner who originally granted the operator approval may revoke
    /// it. Unauthorized callers are rejected with [`Error::Unauthorized`] and
    /// the operator approval is preserved.
    ///
    /// # Errors
    /// - [`Error::ContractPaused`]   — contract is currently paused.
    /// - [`Error::Unauthorized`]     — caller auth check failed.
    /// - [`Error::ApprovalNotFound`] — no such operator approval exists.
    pub fn revoke_operator_approval(
        env: Env,
        owner: Address,
        operator: Address,
    ) -> Result<(), Error> {
        // Guard 1: contract must not be paused.
        pause_guard::require_not_paused(&env)?;
        // Guard 2: require a signed authorization envelope from the owner.
        owner.require_auth();
        operator_approval::revoke_operator_checked(&env, &owner, &operator)
    }

    pub fn owner_of(env: Env, token_id: TokenId) -> Result<Address, Error> {
        token_lifecycle::require_active(&env, token_id)?;
        token_owner_storage::get_owner(&env, token_id)
    }

    pub fn is_burned(env: Env, token_id: TokenId) -> bool {
        token_lifecycle::is_burned(&env, token_id)
    }

    pub fn transfer(
        env: Env,
        caller: Address,
        from: Address,
        to: Address,
        token_id: TokenId,
    ) -> Result<(), Error> {
        transfer_service::transfer(&env, &caller, &from, &to, token_id)
    }

    pub fn transfer_from(
        env: Env,
        caller: Address,
        from: Address,
        to: Address,
        token_id: TokenId,
    ) -> Result<(), Error> {
        transfer_service::transfer(&env, &caller, &from, &to, token_id)
    }

    pub fn transfer_request(
        env: Env,
        caller: Address,
        request: TransferRequest,
    ) -> Result<(), Error> {
        transfer_service::transfer_request(&env, &caller, &request)
    }

    pub fn transfer_as_operator(
        env: Env,
        caller: Address,
        from: Address,
        to: Address,
        token_id: TokenId,
    ) -> Result<(), Error> {
        caller.require_auth();
        token_lifecycle::require_transferable(&env, token_id)?;
        transfer_guard::require_operator_authorized(&env, &caller, &from, token_id)?;
        transfer_service::transfer(&env, &caller, &from, &to, token_id)
    }

    pub fn batch_transfer(
        env: Env,
        caller: Address,
        requests: soroban_sdk::Vec<TransferRequest>,
    ) -> Result<(), Error> {
        transfer_service::batch_transfer(&env, &caller, &requests)
    }

    pub fn batch_transfer_request(
        env: Env,
        caller: Address,
        batch: BatchTransferRequest,
    ) -> Result<(), Error> {
        transfer_service::batch_transfer(&env, &caller, &batch.requests)
    }

    // ── Supported payment assets (issue #932) ────────────────────────────────

    /// Register a supported payment currency (issue #932).
    ///
    /// Emits a `"cfg_updt"` [`ConfigUpdatedEvent`] for
    /// [`ConfigField::SupportedAsset`] on success.
    pub fn add_currency(env: Env, admin: Address, currency: Address) -> Result<(), Error> {
        config_guard::require_config_admin(&env, &admin)?;
        payment_currency::add_currency_by(&env, &admin, currency)
    }

    /// Deregister a supported payment currency (issue #932).
    ///
    /// Emits a `"cfg_updt"` [`ConfigUpdatedEvent`] for
    /// [`ConfigField::SupportedAsset`] on success.
    pub fn remove_currency(env: Env, admin: Address, currency: Address) -> Result<(), Error> {
        config_guard::require_config_admin(&env, &admin)?;
        payment_currency::remove_currency_by(&env, &admin, &currency)
    }

    /// Return every currently supported payment currency.
    pub fn get_currencies(env: Env) -> soroban_sdk::Vec<Address> {
        payment_currency::get_currencies(&env)
    }

    /// Process a royalty payment for a secondary sale (issues #809, #810, #831, #832, #833, #837).
    ///
    /// Computes the royalty amount from `sale_price` using the token's configured
    /// royalty, validates the recipient and asset, executes the transfer, records
    /// the payment, increments cumulative earnings, and emits a `RoyaltyPaidEvent`.
    ///
    /// Replay protection is enforced: re-processing the same payment returns
    /// [`Error::PaymentAlreadyProcessed`].
    pub fn pay_royalty(
        env: Env,
        payer: Address,
        token_id: TokenId,
        sale_price: i128,
    ) -> Result<RoyaltyPaymentResult, Error> {
        pause_guard::require_not_paused(&env)?;
        royalty_pause_guard::require_royalty_not_paused(&env)?;
        if frozen_token::is_frozen(&env, token_id) {
            return Err(Error::Unauthorized);
        }
        if blacklist::is_blacklisted(&env, &payer) {
            return Err(Error::InvalidAddress);
        }
        token_storage::require_token_exists(&env, token_id)?;
        royalty_payment::pay_royalty(&env, &payer, token_id, sale_price)
    }

    pub fn set_royalty_payments_disabled(
        env: Env,
        caller: Address,
        disabled: bool,
    ) -> Result<(), Error> {
        royalty_emergency::set_payments_disabled(&env, &caller, disabled)
    }

    pub fn are_royalty_payments_disabled(env: Env) -> bool {
        royalty_emergency::is_payments_disabled(&env)
    }

    /// Return royalty info for a token (read-only preview).
    pub fn royalty_info(
        env: Env,
        token_id: TokenId,
        sale_price: i128,
    ) -> Result<RoyaltyInfo, Error> {
        royalty_payment::royalty_info(&env, token_id, sale_price)
    }

    /// Set royalty configuration for a token (issues #791, #831).
    ///
    /// Verifies the token exists before assignment, returning
    /// [`Error::TokenNotFound`] for nonexistent NFTs.
    /// Retrieve the cumulative royalty earnings generated by a token.
    pub fn get_cumulative_earnings(env: Env, token_id: TokenId) -> i128 {
        royalty_earnings::get_cumulative_earnings(&env, token_id)
    }

    /// Set royalty configuration for a token.
    pub fn set_royalty(
        env: Env,
        admin: Address,
        token_id: TokenId,
        royalty: Royalty,
    ) -> Result<(), Error> {
        config_guard::require_config_admin(&env, &admin)?;
        royalty_pause_guard::require_royalty_not_paused(&env)?;
        pause_guard::require_not_paused(&env)?;
        // NFT state guard: frozen tokens cannot have royalty reconfigured.
        if frozen_token::is_frozen(&env, token_id) {
            return Err(Error::Unauthorized);
        }
        if blacklist::is_blacklisted(&env, &admin) {
            return Err(Error::InvalidAddress);
        }
        // Royalty state guard: permanently frozen royalty configs are immutable.
        royalty_freeze::require_not_frozen(&env, token_id)?;
        royalty_validator::validate_royalty(&royalty)?;
        let total_bps = royalty
            .recipients
            .iter()
            .fold(0u32, |acc, r| acc.saturating_add(r.basis_points));
        maximum_royalty::validate_royalty_within_max(&env, total_bps)?;
        crate::royalty_recipient_validator::validate_royalty_recipients(&env, &royalty)?;
        token_storage::require_token_exists(&env, token_id)?;
        token_storage::set_royalty(&env, token_id, &royalty);
        Ok(())
    }

    /// Get royalty configuration for a token.
    pub fn get_royalty(env: Env, token_id: TokenId) -> Result<Royalty, Error> {
        token_storage::get_royalty(&env, token_id)
    }

    /// Freeze a token and emit an audit event.
    pub fn freeze_token(
        env: Env,
        caller: Address,
        token_id: TokenId,
        reason: Option<String>,
    ) -> Result<(), Error> {
        config_guard::require_config_admin(&env, &caller)?;
        token_lifecycle::freeze_token(&env, token_id)?;
        nft_frozen_event::emit_nft_frozen(
            &env,
            token_id,
            &caller,
            reason.as_ref(),
            env.ledger().timestamp(),
        );
        Ok(())
    }

    /// Remove the frozen state from a token and emit an audit event.
    pub fn unfreeze_token(env: Env, caller: Address, token_id: TokenId) -> Result<(), Error> {
        config_guard::require_config_admin(&env, &caller)?;
        token_lifecycle::unfreeze_token(&env, token_id)?;
        nft_unfrozen_event::emit_nft_unfrozen(
            &env,
            token_id,
            &caller,
            env.ledger().timestamp(),
        );
        Ok(())
    }

    /// Update the metadata reference for an existing NFT (issue #961).
    ///
    /// Validates that the token exists, the caller is the owner / creator / admin,
    /// the token is not frozen, and the one-time update policy permits the change.
    /// Persists the new URI, marks the update slot as consumed, and emits a
    /// `MetadataUpdatedEvent` carrying token ID, previous/new metadata references
    /// and ledger timestamp.
    ///
    /// # Acceptance criteria (#961)
    /// - `token_id`              — On-chain token identifier whose metadata changed.
    /// - `previous_uri`          — Previous metadata reference before the update.
    /// - `new_uri`               — New metadata reference after the update.
    /// - `timestamp`             — Ledger timestamp at update time.
    ///
    /// # Errors
    /// - [`Error::TokenNotFound`] if the token does not exist.
    /// - [`Error::Unauthorized`] if caller is not owner/creator/admin or token is frozen.
    /// - [`Error::MetadataAlreadyUpdated`] if non-admin already used their one-time slot.
    /// - [`Error::InvalidURI`] or [`Error::MetadataSizeTooLarge`] for malformed URIs.
    pub fn update_metadata(
        env: Env,
        caller: Address,
        token_id: TokenId,
        new_uri: String,
    ) -> Result<(), Error> {
        // 1. Guard — token existence, authorization, frozen, policy.
        crate::metadata_update_guard::check_metadata_update(&env, &caller, token_id)?;

        // 2. Validate new URI (scheme + size).
        crate::metadata_uri_builder::validate_uri(&new_uri)?;
        crate::metadata_config::validate_metadata_size(&env, &new_uri)?;

        // 3. Capture previous metadata reference.
        let previous_uri = crate::metadata::get_metadata(&env, token_id)?;

        // 4. Persist new metadata (maintains MetadataIndex).
        crate::metadata::update_metadata(&env, token_id, &new_uri)?;
        // Also keep token_metadata_storage in sync for legacy readers.
        let _ = crate::token_metadata_storage::update_metadata(&env, token_id, &new_uri);

        // 5. Mark one-time update slot as consumed.
        crate::metadata_update_policy::mark_update_used(&env, token_id);

        // 6. Emit event with timestamp.
        let ts = env.ledger().timestamp();
        crate::metadata_updated_event::emit_metadata_updated(
            &env, token_id, &previous_uri, &new_uri, &caller, ts,
        );

        Ok(())
    }

    /// Permanently destroy a token owned or operated by the caller.
    pub fn burn_token(env: Env, caller: Address, token_id: TokenId) -> Result<(), Error> {
        caller.require_auth();
        token_lifecycle::burn_token(&env, &caller, token_id).map(|_| ())
    }

    /// Reassign the creator of an existing NFT (issue #920).
    ///
    /// Restricted to the contract admin. Updates the stored creator address
    /// and emits a [`CreatorAssignedEvent`] so off-chain indexers can track
    /// the change.
    ///
    /// # Errors
    /// - [`Error::TokenNotFound`] if the token does not exist.
    /// - [`Error::UnauthorizedConfigurationUpdate`] if `caller` is not the admin.
    pub fn reassign_creator(
        env: Env,
        caller: Address,
        token_id: TokenId,
        new_creator: Address,
    ) -> Result<(), Error> {
        config_guard::require_config_admin(&env, &caller)?;
        token_storage::require_token_exists(&env, token_id)?;

        creator_storage::set_creator(&env, token_id, &new_creator);
        let clip_id = clip_id_storage::get_clip_id(&env, token_id).unwrap_or(0);
        creator_event::emit_creator_assigned(
            &env,
            token_id,
            &new_creator,
            clip_id,
            env.ledger().timestamp(),
        );
        Ok(())
    }

    // ── Marketplace listing lifecycle (issues #871, #883, #884) ──────────────

    /// List an NFT for sale in the marketplace.
    ///
    /// Validates all pre-conditions, generates a unique listing ID, persists the
    /// listing, and emits an `NftListedEvent` for off-chain indexers.
    ///
    /// # Acceptance Criteria
    /// 1. Validate listing (price, payment asset, expiration, no duplicate active listing)
    /// 2. Verify ownership (caller must own the NFT)
    /// 3. Generate listing ID (monotonic counter)
    /// 4. Store listing (persistent storage)
    /// 5. Emit listing event (NftListedEvent)
    /// 6. Return listing ID
    pub fn list_nft(env: Env, request: ListingRequest) -> Result<ListingId, Error> {
        request.seller.require_auth();
        pause_guard::require_not_paused(&env)?;
        if frozen_token::is_frozen(&env, request.token_id) {
            return Err(Error::Unauthorized);
        }
        if blacklist::is_blacklisted(&env, &request.seller) {
            return Err(Error::InvalidAddress);
        }
        marketplace::list_nft(&env, &request)
    }

    pub fn create_listing(env: Env, listing: ListingRequest) -> Result<ListingId, Error> {
        let listing = listing;
        pause_guard::require_not_paused(&env)?;
        
        // Verify listing authority: NFT exists, is not frozen, and caller has permission
        listing_auth_guard::require_listing_auth(&env, &listing.seller, listing.token_id)?;
        
        if blacklist::is_blacklisted(&env, &listing.seller) {
            return Err(Error::InvalidAddress);
        }
        marketplace::listing_validator::validate_listing(
            &env,
            &listing.seller,
            listing.token_id,
            listing.price,
            &listing.payment_asset,
            listing.expiration,
        )?;
        let mut listing = listing;
        let listing_id = listing_storage::create_listing(&env, &mut listing)?;
        events::listing::emit_listing_created(
            &env,
            listing.token_id,
            &listing.seller,
            listing.price,
            &listing.payment_asset,
            listing.expiration,
            env.ledger().timestamp(),
        );
        Ok(listing_id)
    }

    pub fn get_listing(env: Env, token_id: TokenId) -> Result<ListingRequest, Error> {
        listing_storage::get_listing(&env, token_id)
    }

    pub fn cancel_listing(env: Env, seller: Address, token_id: TokenId) -> Result<(), Error> {
        pause_guard::require_not_paused(&env)?;
        
        // Verify cancellation authority: listing exists, token not frozen, and caller has permission
        listing_cancellation_guard::require_cancellation_auth(&env, &seller, token_id)?;
        
        if frozen_token::is_frozen(&env, token_id) {
            return Err(Error::Unauthorized);
        }
        if blacklist::is_blacklisted(&env, &seller) {
            return Err(Error::InvalidAddress);
        }
        
        let listing = listing_storage::get_listing(&env, token_id)?;
        listing_storage::remove_listing(&env, token_id)?;
        events::listing::emit_listing_cancelled(
            &env,
            listing.listing_id,
            token_id,
            &listing.seller,
            events::timestamp::current_timestamp(&env),
        );
        Ok(())
    }

    /// Update the price and/or expiration of an active listing (issue #871).
    ///
    /// Only the seller may update a listing they created. The new price must be
    /// positive and within the maximum bound, and the new expiration (if set)
    /// must be in the future.
    pub fn update_listing(
        env: Env,
        seller: Address,
        token_id: TokenId,
        new_price: i128,
        new_expiration: u64,
    ) -> Result<(), Error> {
        pause_guard::require_not_paused(&env)?;
        
        // Verify modification authority: caller is seller and listing is modifiable (Active state)
        listing_modification_guard::require_modification_auth(&env, &seller, token_id)?;
        
        if frozen_token::is_frozen(&env, token_id) {
            return Err(Error::Unauthorized);
        }
        if blacklist::is_blacklisted(&env, &seller) {
            return Err(Error::InvalidAddress);
        }

        let listing = listing_storage::get_listing(&env, token_id)?;
        if new_price <= 0 {
            return Err(Error::InvalidSalePrice);
        }
        if new_price > MAX_LISTING_PRICE {
            return Err(Error::PriceOverflow);
        }
        let now = env.ledger().timestamp();
        if new_expiration != 0 && new_expiration <= now {
            return Err(Error::ListingExpired);
        }

        let old_price = listing.price;
        let old_expiration = listing.expiration;
        let listing_id = listing.listing_id;
        let mut updated = listing;
        updated.price = new_price;
        updated.expiration = new_expiration;
        listing_storage::save_listing(&env, &updated)?;

        events::listing::emit_listing_updated(
            &env,
            listing_id,
            token_id,
            &seller,
            old_price,
            new_price,
            old_expiration,
            new_expiration,
            now,
        );
        Ok(())
    }

    /// Purchase an NFT at its listed price (issues #871, #883, #884).
    ///
    /// Enforces seller/buyer separation, listing liveness, payment asset, and
    /// exact amount, distributes royalties + platform fee, transfers the NFT,
    /// and emits [`NftSoldEvent`].
    pub fn buy_listing(
        env: Env,
        buyer: Address,
        token_id: TokenId,
        payment_asset: Address,
        amount: i128,
    ) -> Result<(), Error> {
        buyer.require_auth();
        pause_guard::require_not_paused(&env)?;
        // NFT state guard: frozen tokens cannot be purchased.
        if frozen_token::is_frozen(&env, token_id) {
            return Err(Error::Unauthorized);
        }
        // Purchase-state guard: a listing that is no longer active — in
        // particular one already marked `Sold` — must never be purchasable
        // again (issue #1236).
        crate::purchase_state_guard::require_purchasable(&env, token_id)?;

        let listing = listing_storage::get_listing(&env, token_id)?;
        if blacklist::is_blacklisted(&env, &buyer)
            || blacklist::is_blacklisted(&env, &listing.seller)
        {
            return Err(Error::InvalidAddress);
        }
        if listing.seller == buyer {
            return Err(Error::SelfTransferNotAllowed);
        }
        if listing.expiration != 0 && listing.expiration <= env.ledger().timestamp() {
            return Err(Error::ListingExpired);
        }
        if payment_asset != listing.payment_asset {
            return Err(Error::PaymentAssetMismatch);
        }
        // Marketplace guard: payment asset must be a supported currency.
        if !payment_currency::is_supported(&env, &payment_asset) {
            return Err(Error::UnsupportedAsset);
        }
        // Marketplace guard: price must be positive and within bounds.
        if listing.price <= 0 {
            return Err(Error::InvalidSalePrice);
        }
        if listing.price > MAX_LISTING_PRICE {
            return Err(Error::PriceOverflow);
        }
        if amount != listing.price {
            return Err(Error::IncorrectPaymentAmount);
        }
        let token_client = token::Client::new(&env, &payment_asset);
        if token_client.balance(&buyer) < amount {
            return Err(Error::InsufficientBalance);
        }

        token_owner_storage::verify_owner(&env, token_id, &listing.seller)?;

        let result = royalty_payment::pay_royalty(&env, &buyer, token_id, amount)?;

        let token_client = token::Client::new(&env, &payment_asset);
        if result.platform_fee > 0 {
            token_client.transfer(&buyer, env.current_contract_address(), &result.platform_fee);
        }
        let seller_net = amount
            .checked_sub(result.total_royalty)
            .and_then(|v| v.checked_sub(result.platform_fee))
            .ok_or(Error::InvalidSalePrice)?;
        if seller_net > 0 {
            token_client.transfer(&buyer, &listing.seller, &seller_net);
        }

        // NFT transfer — only reached after every payment transfer above has
        // succeeded. Any token-transfer panic (insufficient balance, failed
        // settlement) reverts the whole transaction atomically, so ownership
        // is never moved when payment fails.
        //
        // Update every ownership index to keep them consistent with the new
        // owner: the dedicated owner record, the legacy `TokenData` entry, the
        // owner-portfolio index, and the wallet token index.
        token_owner_storage::update_owner(&env, token_id, &buyer)?;
        if let Ok(mut data) = token_storage::get_token(&env, token_id) {
            data.owner = buyer.clone();
            token_storage::set_token(&env, token_id, &data);
        }
        if owner_portfolio::owner_contains_token(&env, &listing.seller, token_id) {
            owner_portfolio::move_token_between_owners(&env, &listing.seller, &buyer, token_id)
                .map_err(|_| Error::BatchTransferFailed)?;
        }
        if wallet_token_index::wallet_contains_token(&env, &listing.seller, token_id) {
            wallet_token_index::move_token_between_wallets(&env, &listing.seller, &buyer, token_id)
                .map_err(|_| Error::BatchTransferFailed)?;
        }
        // Mark listing as Sold (keep the record so update_listing can explicitly
        // reject further modifications with ListingAlreadySold).
        listing_storage::update_listing_status(&env, token_id, ListingStatus::Sold)?;
        // Persist the sale — buyer and sale timestamp — so the completed
        // purchase is recorded on-chain and can never be purchased again
        // (issue #1236).
        crate::marketplace_settlement::mark_listing_sold(
            &env,
            token_id,
            &listing.seller,
            &buyer,
            amount,
        )?;

        crate::nft_sold_event::emit_nft_sold(
            &env,
            listing.listing_id,
            token_id,
            &listing.seller,
            &buyer,
            amount,
            &payment_asset,
            env.ledger().timestamp(),
        );
        // Ownership changed — emit NFT Transferred event (issue #958).
        crate::transfer_event::emit_nft_transferred(
            &env,
            token_id,
            &listing.seller,
            &buyer,
            env.ledger().timestamp(),
        );
        Ok(())
    }

    // ── Marketplace offers (issues #885, #886) ────────────────────────────────

    /// Place a buy offer on a token (issue #885).
    pub fn make_offer(
        env: Env,
        buyer: Address,
        token_id: TokenId,
        price: i128,
        payment_asset: Address,
        expires_at: u64,
    ) -> Result<(), Error> {
        buyer.require_auth();
        marketplace::offer_validator::validate_offer(
            &env,
            &buyer,
            token_id,
            price,
            &payment_asset,
            expires_at,
        )?;

        let now = env.ledger().timestamp();
        let offer = marketplace::offer_validator::build_offer(
            &env,
            &buyer,
            token_id,
            price,
            &payment_asset,
            expires_at,
        );
        marketplace::offer_storage::save_offer(&env, &offer);
        events::offer::emit_offer_made(
            &env,
            token_id,
            &buyer,
            price,
            &payment_asset,
            expires_at,
            now,
        );
        offer_created_event::emit_offer_created(
            &env,
            offer.offer_id,
            token_id,
            &buyer,
            price,
            &payment_asset,
            expires_at,
        );
        Ok(())
    }

    /// Accept a buyer's offer as the token owner (issue #885).
    pub fn accept_offer(env: Env, seller: Address, token_id: TokenId) -> Result<(), Error> {
        seller.require_auth();
        let offer = marketplace::offer_acceptance::validate_acceptance(&env, &seller, token_id)?;
        marketplace::offer_acceptance::settle_acceptance(&env, &seller, &offer)?;
        pause_guard::require_not_paused(&env)?;
        
        // Verify offer acceptance authority: offer exists, is active, caller is authorized
        offer_acceptance_guard::require_offer_acceptance_auth(&env, &seller, token_id)?;
        
        if frozen_token::is_frozen(&env, token_id) {
            return Err(Error::Unauthorized);
        }

        let offer = marketplace::offer_storage::get_offer(&env, token_id)?;
        if blacklist::is_blacklisted(&env, &seller) || blacklist::is_blacklisted(&env, &offer.buyer)
        {
            return Err(Error::InvalidAddress);
        }
        // Marketplace guard: offer payment asset must be a supported currency.
        if !payment_currency::is_supported(&env, &offer.payment_asset) {
            return Err(Error::UnsupportedAsset);
        }

        let result = royalty_payment::pay_royalty(&env, &offer.buyer, token_id, offer.price)?;

        let token_client = token::Client::new(&env, &offer.payment_asset);
        if result.platform_fee > 0 {
            token_client.transfer(
                &offer.buyer,
                env.current_contract_address(),
                &result.platform_fee,
            );
        }
        let seller_net = offer
            .price
            .checked_sub(result.total_royalty)
            .and_then(|v| v.checked_sub(result.platform_fee))
            .ok_or(Error::InvalidSalePrice)?;
        if seller_net > 0 {
            token_client.transfer(&offer.buyer, &seller, &seller_net);
        }

        token_owner_storage::update_owner(&env, token_id, &offer.buyer)?;
        let mut completed = offer;
        completed.status = marketplace::types::OfferStatus::Accepted;
        marketplace::offer_storage::update_offer(&env, &completed)?;
        marketplace::offer_storage::remove_offer(&env, token_id);

        offer_accepted_event::emit_offer_accepted(
            &env,
            completed.offer_id,
            completed.token_id,
            &completed.buyer,
            &seller,
            completed.price,
            env.ledger().timestamp(),
        );
        // Ownership changed — emit NFT Transferred event (issue #958).
        crate::transfer_event::emit_nft_transferred(
            &env,
            token_id,
            &seller,
            &completed.buyer,
            env.ledger().timestamp(),
        );
        Ok(())
    }

    /// Cancel an offer (issue #886). Only the buyer or an approved operator may cancel.
    pub fn cancel_offer(env: Env, caller: Address, token_id: TokenId) -> Result<(), Error> {
        caller.require_auth();
        pause_guard::require_not_paused(&env)?;
        let offer = marketplace::offer_storage::get_offer(&env, token_id)?;
        let is_buyer = caller == offer.buyer;
        let is_operator = operator_approval::is_operator(&env, &offer.buyer, &caller);
        if !is_buyer && !is_operator {
            return Err(Error::Unauthorized);
        }
        // Validate NFT state: token must exist and not be frozen at cancellation time.
        token_owner_storage::get_owner(&env, token_id)?;
        if frozen_token::is_frozen(&env, token_id) {
            return Err(Error::Unauthorized);
        }
        marketplace::offer_storage::remove_offer(&env, token_id);
        events::offer::emit_offer_cancelled(
            &env,
            token_id,
            &offer.buyer,
            &caller,
            env.ledger().timestamp(),
        );
        Ok(())
    }

    // ── Direct NFT transfer (issue #958) ─────────────────────────────────────

    /// Transfer an NFT from `from` to `to`, emitting an `NFTTransferredEvent`.
    ///
    /// Validates all transfer pre-conditions via [`transfer_guard::check_transfer`],
    /// updates ownership, clears any single-token approval, and emits
    /// `"nft_xfer"` with token ID, previous owner, new owner, and timestamp.
    ///
    /// # Acceptance criteria (#958)
    /// - Token ID
    /// - Previous owner
    /// - New owner
    /// - Timestamp
    // ── Transfer operations (issue #1034) ─────────────────────────────────────

    /// Transfer via a [`TransferRequest`] DTO (mirrors `transfer` but accepts a
    /// single struct for batch-friendly callers).
    pub fn transfer_with_request(
        env: Env,
        caller: Address,
        request: crate::TransferRequest,
    ) -> Result<(), Error> {
        Self::transfer(env, caller, request.from, request.to, request.token_id)
    }
    pub fn transfer_with_result(
        env: Env,
        caller: Address,
        from: Address,
        to: Address,
        token_id: TokenId,
    ) -> Result<TransferResult, Error> {
        pause_guard::require_not_paused(&env)?;
        transfer_guard::check_transfer(&env, &caller, &from, &to, token_id)?;
        // Clear single-token approval on transfer
        let _ = token_approval::revoke_approval(&env, &from, token_id);
        // Update persistent ownership
        token_owner_storage::update_owner_after_validation(&env, token_id, &to);
        // Keep TokenData in sync
        if let Some(mut data) = env
            .storage()
            .persistent()
            .get::<DataKey, TokenData>(&DataKey::Token(token_id))
        {
            data.owner = to.clone();
            env.storage()
                .persistent()
                .set(&DataKey::Token(token_id), &data);
        }
        // Update wallet indexes
        wallet_token_index::remove_token_from_wallet(&env, &from, token_id);
        wallet_token_index::add_token_to_wallet(&env, &to, token_id).unwrap_or(());
        let ts = env.ledger().timestamp();
        transfer_event::emit_nft_transferred(&env, token_id, &from, &to, ts);
        Ok(TransferResult {
            token_id,
            previous_owner: from,
            new_owner: to,
            transfer_timestamp: ts,
            status: TransactionStatus::Success,
        })
    }

    /// Transfer via a [`TransferRequest`] DTO (issue #1034).
    pub fn transfer_from_request(
        env: Env,
        caller: Address,
        request: TransferRequest,
    ) -> Result<TransferResult, Error> {
        Self::transfer_with_result(env, caller, request.from, request.to, request.token_id)
    }

    /// Batch transfer with guard integration (issue #1034).
    pub fn batch_transfer_with_result(
        env: Env,
        caller: Address,
        batch: BatchTransferRequest,
    ) -> Result<soroban_sdk::Vec<TransferResult>, Error> {
        caller.require_auth();
        pause_guard::require_not_paused(&env)?;
        batch.validate_against_env(&env)?;
        let mut results = soroban_sdk::Vec::new(&env);
        for i in 0..batch.requests.len() {
            let req = batch.requests.get(i).unwrap();
            // Guard checks without re-invoking require_auth (already done once above)
            let current_owner = token_owner_storage::get_owner(&env, req.token_id)?;
            if current_owner != req.from {
                return Err(Error::TokenNotFound);
            }
            transfer_guard::check_not_self_transfer(&req.from, &req.to)?;
            transfer_guard::check_not_frozen(&env, req.token_id)?;
            transfer_guard::check_not_blacklisted(&env, &req.from, &req.to)?;
            transfer_guard::check_valid_recipient(&env, &req.to)?;
            // Caller authorization without second require_auth
            let is_owner = &caller == &req.from;
            let is_approved =
                token_approval::get_approval(&env, req.token_id) == Some(caller.clone());
            let is_operator = operator_approval::is_operator(&env, &req.from, &caller);
            let is_admin =
                crate::owner_storage::get_owner(&env).map_or(false, |admin| &caller == &admin);
            if !is_owner && !is_approved && !is_operator && !is_admin {
                return Err(Error::Unauthorized);
            }
            let _ = token_approval::revoke_approval(&env, &req.from, req.token_id);
            token_owner_storage::update_owner_after_validation(&env, req.token_id, &req.to);
            if let Some(mut data) = env
                .storage()
                .persistent()
                .get::<DataKey, TokenData>(&DataKey::Token(req.token_id))
            {
                data.owner = req.to.clone();
                env.storage()
                    .persistent()
                    .set(&DataKey::Token(req.token_id), &data);
            }
            wallet_token_index::remove_token_from_wallet(&env, &req.from, req.token_id);
            wallet_token_index::add_token_to_wallet(&env, &req.to, req.token_id).unwrap_or(());
            let ts = env.ledger().timestamp();
            transfer_event::emit_nft_transferred(&env, req.token_id, &req.from, &req.to, ts);
            results.push_back(TransferResult {
                token_id: req.token_id,
                previous_owner: req.from.clone(),
                new_owner: req.to.clone(),
                transfer_timestamp: ts,
                status: TransactionStatus::Success,
            });
        }
        Ok(results)
    }

    /// Retrieve the cumulative royalty earnings for a creator (issue #834).
    pub fn get_creator_earnings(env: Env, creator: Address) -> i128 {
        royalty_earnings::get_creator_earnings(&env, &creator)
    }

    /// Return the royalty payment history recorded for a token (issue #833).
    pub fn get_royalty_history(env: Env, token_id: TokenId) -> soroban_sdk::Vec<RoyaltyPayment> {
        royalty_history::get_royalty_history(&env, token_id)
    }

    /// Return the royalty payment history recorded for a recipient (issue #1542).
    pub fn get_royalty_payment_history(
        env: Env,
        recipient: Address,
    ) -> soroban_sdk::Vec<RoyaltyPayment> {
        royalty_history::get_payment_history(&env, &recipient)
    }

    /// Return a paginated slice of the royalty payment history for a recipient
    /// (issue #1542).
    ///
    /// `offset` is the number of most-recent payments to skip and `limit` is
    /// the maximum number of payments to return.
    pub fn get_royalty_payment_history_paginated(
        env: Env,
        recipient: Address,
        offset: u32,
        limit: u32,
    ) -> soroban_sdk::Vec<RoyaltyPayment> {
        let history = royalty_history::get_payment_history(&env, &recipient);
        let total = history.len();
        let mut page = soroban_sdk::Vec::new(&env);
        if offset >= total || limit == 0 {
            return page;
        }
        let end = core::cmp::min(total, offset.saturating_add(limit));
        for i in offset..end {
            if let Some(payment) = history.get(i) {
                page.push_back(payment);
            }
        }
        page
    }

    // ── Royalty lifecycle control (issues #794, #795) ──────────────────────

    /// Permanently freeze a token's royalty configuration (issue #794).
    ///
    /// Once frozen, the configuration can never be modified. Restricted to
    /// the contract admin, the token creator, or the token owner.
    pub fn freeze_royalty(env: Env, caller: Address, token_id: TokenId) -> Result<(), Error> {
        pause_guard::require_not_paused(&env)?;
        royalty_pause_guard::require_royalty_not_paused(&env)?;
        token_storage::require_token_exists(&env, token_id)?;
        if frozen_token::is_frozen(&env, token_id) {
            return Err(Error::Unauthorized);
        }
        royalty_freeze::freeze_royalty(&env, &caller, token_id)
    }

    /// Return whether a token's royalty configuration is frozen (issue #794).
    pub fn is_royalty_frozen(env: Env, token_id: TokenId) -> bool {
        royalty_freeze::is_royalty_frozen(&env, token_id)
    }

    /// Update a token's royalty configuration (issue #793).
    ///
    /// Restricted to the contract admin, the token creator, or the token
    /// owner. Rejected for unknown tokens, frozen configurations, and invalid
    /// incoming values.
    pub fn update_royalty(
        env: Env,
        caller: Address,
        token_id: TokenId,
        royalty: Royalty,
    ) -> Result<(), Error> {
        pause_guard::require_not_paused(&env)?;
        royalty_pause_guard::require_royalty_not_paused(&env)?;
        token_storage::require_token_exists(&env, token_id)?;
        if frozen_token::is_frozen(&env, token_id) {
            return Err(Error::Unauthorized);
        }
        if blacklist::is_blacklisted(&env, &caller) {
            return Err(Error::InvalidAddress);
        }
        royalty_updater::update_royalty_configuration(&env, &caller, token_id, &royalty)
    }
}

// ─── Internal unit-test suites ────────────────────────────────────────────────
#[cfg(test)]
pub mod tests;
// ─── Error infrastructure tests (issue #1381) ────────────────────────────────
#[cfg(test)]
pub mod error_infrastructure_tests;
