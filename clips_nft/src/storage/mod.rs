//! Contract storage module — issue #1151.
//!
//! Organises all persistent and instance storage helpers behind one module tree
//! so entry points never touch raw storage keys directly.
//!
//! # Sub-modules
//!
//! | Module            | Issue  | Responsibility                                    |
//! |-------------------|--------|---------------------------------------------------|
//! | [`keys`]          | #1151  | Compact enum of every storage key used on-chain   |
//! | [`config`]        | #1153  | [`Config`] getter / setter / validator            |
//! | [`owner`]         | #1154  | Contract owner address (save / read / update)     |
//! | [`administrator`] | #1155  | Multi-admin set (add / remove / check)            |
//! | [`royalty_recipient_storage`] | #1541 | Royalty recipient address (save / get / update) |
//! | [`treasury_wallet`] | #1531 | Treasury wallet address (save / get / update)   |
//! | [`administrator`] | #1530  | Multi-admin set (add / remove / check)            |
//! | [`token_uri`]     | #1536  | NFT metadata URI (save / read / validate)         |
//! | [`minted_clips`]  | #1538  | Minted clip index (add / check / dedupe)          |
//! | [`creator`]       | #1539  | Creator wallet per NFT (save / read)              |
//! | [`errors`]        | #1560  | Storage-layer error definitions                   |
//! | [`royalty_history`] | #1542 | Royalty payment history (store / retrieve)       |
//! | [`royalty`]       | #1540  | Royalty info per NFT (save / update / retrieve)   |
//!
//! # Re-exports
//!
//! The most commonly used helpers are re-exported from the crate root of this
//! module so callers can write `storage::get_config(env)` without importing
//! the nested path.

pub mod administrator;
pub mod config;
pub mod creator;
pub mod errors;
pub mod keys;
pub mod minted_clips;
pub mod owner;
pub mod royalty_history;
pub mod royalty_recipient_storage;
pub mod royalty;
pub mod treasury_wallet;
pub mod token_uri;

// ── Convenience re-exports ────────────────────────────────────────────────────

// Config helpers (issue #1153)
pub use config::{get_config, set_config, validate_config};

// Owner helpers (issue #1154)
pub use owner::{get_owner, save_owner, update_owner};

// Administrator helpers (issue #1530)
pub use administrator::{add_admin, is_admin, remove_admin};

// Royalty recipient helpers (issue #1541)
pub use royalty_recipient_storage::{get_recipient, save_recipient, update_recipient};
// Treasury wallet helpers (issue #1531)
pub use treasury_wallet::{get_treasury_wallet, save_treasury_wallet, update_treasury_wallet};
// Token URI helpers (issue #1536)
pub use token_uri::{get_token_uri, save_token_uri, validate_token_uri};

// Minted clip index helpers (issue #1538)
pub use minted_clips::{add_minted_clip, is_clip_minted};

// Creator helpers (issue #1539)
pub use creator::{get_creator, save_creator};

// Storage-layer error type and helper constructors (issue #1560)
pub use errors::{
    duplicate_record, invalid_storage_key, storage_conflict, storage_not_found, StorageError,
};

// Royalty history helpers (issue #1542)
pub use royalty_history::{get_payment_history, store_payment};
// Royalty helpers (issue #1540)
pub use royalty::{get_royalty, save_royalty, update_royalty};

// Storage key enum
pub use keys::StorageKey;
