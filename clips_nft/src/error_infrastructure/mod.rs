//! Centralized error infrastructure for the ClipCash contract.
//!
//! This module is the single source of truth for the standardized, reusable
//! error space described by the "[Errors]" issue series. It provides:
//!
//! * [`registry`] — a centralized registry of unique error codes grouped by
//!   module (`#981`).
//! * [`initialization`] — errors related to contract initialization
//!   (`#1377`): already initialized, not initialized, invalid initialization
//!   parameters, missing administrator, and invalid initial configuration.
//! * [`configuration`] — errors for invalid contract configuration
//!   operations (`#983`), covering invalid fee, royalty limit, batch size,
//!   unsupported asset, invalid configuration value, invalid address,
//!   invalid URI, invalid limit and unauthorized configuration update
//!   (codes 210–218).
//! * [`validation`] — reusable helpers that return standardized validation
//!   errors (`#984`).
//! * [`marketplace`] — errors for marketplace and payment operations
//!   (`#???`).
//!
//! # Error code allocation
//!
//! Each module owns a contiguous, non-overlapping block so codes are unique
//! across the whole contract and indexers can bucket failures reliably:
//!
//! | Module          | Codes    |
//! |-----------------|----------|
//! | `initialization`| 200–204  |
//! | `configuration` | 210–218  |
//! | `validation`    | 220–225  |
//! | `royalty`       | 240–244  |
//! | `marketplace`   | 260–263  |
//!
//! The [`registry`] is kept in lock-step with the enums defined here and is
//! guarded by tests that fail on duplicate codes or names.
//!
//! # Usage
//!
//! ```rust,ignore
//! use crate::error_infrastructure::{InitializationError, ValidationError, MarketplaceError};
//!
//! if !initialized {
//!     return Err(InitializationError::ContractNotInitialized);
//! }
//! validation::ensure_valid_address(true)?;
//! return Err(MarketplaceError::ExpiredListing);
//! ```

pub mod configuration;
pub mod initialization;
pub mod payment_replay;
pub mod marketplace;
pub mod registry;
pub mod royalty_validation;
pub mod validation;

pub use configuration::{
    ensure_supported_asset, ensure_valid_batch_size, ensure_valid_configuration_value,
    ensure_valid_fee, ensure_valid_royalty_limit, ConfigurationError,
};
pub use configuration::ConfigurationError::{
    InvalidAddress, InvalidFee, InvalidLimit, InvalidURI, UnauthorizedConfigurationUpdate,
};
pub use initialization::InitializationError;
pub use payment_replay::PaymentReplayError;
pub use marketplace::MarketplaceError;
pub use registry::{codes_for_module, error_code, name_for, ErrorCode};
pub use royalty_validation::RoyaltyValidationError;
pub use validation::ValidationError;
