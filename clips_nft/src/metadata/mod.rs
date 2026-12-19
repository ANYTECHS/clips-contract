//! # Metadata Module
//!
//! This module is responsible for managing all NFT metadata structures,
//! helpers, and validation logic for the ClipsNFT contract.
//!
//! ## Overview
//!
//! The metadata module provides:
//! - **Types**: Core metadata structures (`Attribute`, `ClipMetadata`, `TokenMetadata`,
//!   `CreatorMetadata`, `RoyaltyMetadata`, `CollectionMetadata`)
//! - **Validation**: URL protocol validation, metadata field validation
//! - **Storage**: Metadata persistence and retrieval operations
//! - **Helpers**: Utility functions for metadata manipulation and JSON generation
//!
//! ## Structure
//!
//! - `types.rs` - Core metadata type definitions
//! - `validation.rs` - Metadata validation logic
//! - `storage.rs` - Metadata storage operations
//! - `helpers.rs` - Utility functions for metadata operations
//! - `errors.rs` - Metadata error definitions
//! - `constants.rs` - Metadata constants and limits
//! - `metadata_builder.rs` - Builder utilities for constructing metadata
//!
//! ## Usage
//!
//! ```rust,ignore
//! use crate::metadata::{
//!     ClipMetadata, ClipMetadataBuilder, MetadataError, validate_metadata_uri, save_metadata,
//! };
//!
//! // Validate a metadata URL
//! validate_metadata_uri(&env, &uri)?;
//!
//! // Build metadata using the builder
//! let metadata = ClipMetadataBuilder::new()
//!     .name("My Clip")
//!     .description("A clip NFT")
//!     .build();
//!
//! // Save metadata for a token
//! save_metadata(&env, token_id, &uri);
//! ```

mod constants;
mod errors;
mod helpers;
mod metadata_builder;
mod storage;
#[cfg(test)]
mod tests;
pub mod types;
pub mod validation;

// Re-export public types
pub use types::{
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

// Re-export metadata errors
pub use errors::MetadataError;

// Re-export constants
pub use constants::*;

// Re-export validation functions
pub use validation::{
    validate_animation_metadata, validate_animation_url, validate_attributes,
    validate_clip_metadata, validate_collection_metadata, validate_creator_metadata,
    validate_description, validate_external_url, validate_image_url,
    validate_metadata, validate_metadata_image, validate_metadata_uri,
    validate_royalty_metadata, validate_token_metadata, validate_url,
    SUPPORTED_PROTOCOLS,
};

// Re-export storage functions
pub use storage::{
    get_metadata, metadata_exists, remove_metadata, save_metadata, save_validated_metadata,
    update_metadata,
};

// Re-export helper functions
pub use helpers::{
    build_metadata_json, clear_optional_field, filter_empty_attributes, has_duplicate_traits,
    is_empty_string, normalize_url,
};

// Re-export builder utilities
pub use metadata_builder::{ClipMetadataBuilder, TokenMetadataBuilder};
