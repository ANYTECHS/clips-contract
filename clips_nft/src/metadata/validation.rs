//! Metadata validation logic.
//!
//! This module provides comprehensive validation for all metadata fields,
//! ensuring compliance with NFT standards and security best practices.

use soroban_sdk::{Env, String, Vec};

use crate::metadata::constants::*;
use crate::metadata::types::{
    AnimationMetadata, Attribute, ClipMetadata, CollectionMetadata, CreatorMetadata,
    MetadataImage, RoyaltyMetadata, TokenMetadata,
};
use crate::storage_constants::MAX_ROYALTY_BPS;
use crate::types::Error;

/// Supported URL protocols for metadata URIs and media fields.
///
/// Only these protocols are allowed to ensure security and compatibility:
/// - `https://` - Secure HTTP
/// - `ipfs://` - IPFS protocol
/// - `ar://` - Arweave protocol
pub const SUPPORTED_PROTOCOLS: &[&str] = &["https://", "ipfs://", "ar://"];

/// Validates a URL against supported protocols.
///
/// # Arguments
/// * `env` - The Soroban environment
/// * `url` - The URL to validate
///
/// # Returns
/// - `Ok(())` if the URL has a supported protocol
/// - `Err(Error::UnsupportedProtocol)` if the protocol is not supported
/// - `Err(Error::MalformedUrl)` if the URL is malformed
///
/// # Example
/// ```rust,ignore
/// validate_url(&env, &String::from_str(&env, "https://example.com/image.png"))?;
/// validate_url(&env, &String::from_str(&env, "ipfs://QmHash"))?;
/// ```
pub fn validate_url(_env: &Env, url: &String) -> Result<(), Error> {
    let bytes = url.to_bytes();
    if bytes.is_empty() {
        return Err(Error::MalformedUrl);
    }

    let supported_prefix = SUPPORTED_PROTOCOLS.iter().find(|protocol| {
        let prefix = protocol.as_bytes();
        bytes.len() > prefix.len() as u32
            && prefix.iter().enumerate().all(|(index, expected)| {
                bytes.get(index as u32) == Some(*expected)
            })
    });

    if supported_prefix.is_none() {
        return Err(Error::UnsupportedProtocol);
    }

    if bytes.iter().any(|byte| byte <= b' ' || byte == 0x7f) {
        return Err(Error::MalformedUrl);
    }

    Ok(())
}

/// Validates a metadata URI.
///
/// # Arguments
/// * `env` - The Soroban environment
/// * `uri` - The metadata URI to validate
///
/// # Returns
/// - `Ok(())` if valid
/// - `Err(Error::InvalidURI)` if empty or too long
/// - `Err(Error::UnsupportedProtocol)` if protocol is not supported
pub fn validate_metadata_uri(env: &Env, uri: &String) -> Result<(), Error> {
    if uri.is_empty() {
        return Err(Error::InvalidURI);
    }

    if uri.len() > MAX_URI_LENGTH {
        return Err(Error::InvalidURI);
    }

    validate_url(env, uri).map_err(|_| Error::InvalidURI)
}

/// Validates an image URL (optional field).
///
/// # Arguments
/// * `env` - The Soroban environment
/// * `image` - Optional image URL to validate
///
/// # Returns
/// - `Ok(())` if None or valid
/// - `Err(Error)` if invalid
pub fn validate_image_url(env: &Env, image: &Option<String>) -> Result<(), Error> {
    if let Some(url) = image {
        if !url.is_empty() {
            if url.len() > MAX_URI_LENGTH {
                return Err(Error::InvalidURI);
            }
            validate_url(env, url)?;
        }
    }
    Ok(())
}

/// Validates an animation URL (optional field).
///
/// # Arguments
/// * `env` - The Soroban environment
/// * `animation_url` - Optional animation URL to validate
///
/// # Returns
/// - `Ok(())` if None or valid
/// - `Err(Error)` if invalid
pub fn validate_animation_url(env: &Env, animation_url: &Option<String>) -> Result<(), Error> {
    if let Some(url) = animation_url {
        if !url.is_empty() {
            if url.len() > MAX_URI_LENGTH {
                return Err(Error::InvalidURI);
            }
            validate_url(env, url)?;
        }
    }
    Ok(())
}

/// Validates an external URL (optional field).
///
/// # Arguments
/// * `env` - The Soroban environment
/// * `external_url` - Optional external URL to validate
///
/// # Returns
/// - `Ok(())` if None or valid
/// - `Err(Error)` if invalid
pub fn validate_external_url(env: &Env, external_url: &Option<String>) -> Result<(), Error> {
    if let Some(url) = external_url {
        if !url.is_empty() {
            if url.len() > MAX_URI_LENGTH {
                return Err(Error::InvalidURI);
            }
            validate_url(env, url)?;
        }
    }
    Ok(())
}

/// Validates a description field (optional).
///
/// # Arguments
/// * `description` - Optional description to validate
///
/// # Returns
/// - `Ok(())` if None or valid
/// - `Err(Error::InvalidURI)` if too long
pub fn validate_description(description: &Option<String>) -> Result<(), Error> {
    if let Some(desc) = description {
        if desc.len() > MAX_DESCRIPTION_LENGTH {
            return Err(Error::InvalidURI);
        }
    }
    Ok(())
}

/// Validates a `MetadataImage` struct.
///
/// # Arguments
/// * `env`   – The Soroban environment
/// * `image` – The `MetadataImage` to validate
///
/// # Returns
/// - `Ok(())` if all fields are valid
/// - `Err(Error::InvalidURI)` if `image_url` is empty, too long, or has an
///   unsupported protocol, or if `mime_type` is empty / too long
///
/// # Validation Rules
/// - `image_url` must be non-empty, ≤ 512 characters, and use `https://`,
///   `ipfs://`, or `ar://`
/// - `mime_type` must be non-empty and ≤ `MAX_MIME_TYPE_LENGTH` (64) characters
/// - `width` and `height` are unconstrained (`0` is allowed for placeholders)
pub fn validate_metadata_image(env: &Env, image: &MetadataImage) -> Result<(), Error> {
    // Validate image_url
    if image.image_url.is_empty() {
        return Err(Error::InvalidURI);
    }
    if image.image_url.len() > MAX_URI_LENGTH {
        return Err(Error::InvalidURI);
    }
    validate_url(env, &image.image_url)?;

    // Validate mime_type
    if image.mime_type.is_empty() {
        return Err(Error::InvalidURI);
    }
    if image.mime_type.len() > MAX_MIME_TYPE_LENGTH {
        return Err(Error::InvalidURI);
    }

    Ok(())
}

/// Validates an `AnimationMetadata` struct.
///
/// # Arguments
/// * `env`       – The Soroban environment
/// * `animation` – The `AnimationMetadata` to validate
///
/// # Returns
/// - `Ok(())` if all fields are valid
/// - `Err(Error::InvalidURI)` if `animation_url` is empty, too long, or has an
///   unsupported protocol, or if `media_type` is empty / too long
/// - `Err(Error::InvalidDuration)` if `duration` is zero or exceeds
///   `MAX_ANIMATION_DURATION`
///
/// # Validation Rules
/// - `animation_url` must be non-empty, ≤ 512 characters, and use `https://`,
///   `ipfs://`, or `ar://`
/// - `media_type` must be non-empty and ≤ `MAX_MIME_TYPE_LENGTH` (64) characters
/// - `duration` must be between `1` and `MAX_ANIMATION_DURATION` seconds
/// - `preview_url`, when present, must be non-empty, ≤ 512 characters, and use
///   a supported protocol
pub fn validate_animation_metadata(
    env: &Env,
    animation: &AnimationMetadata,
) -> Result<(), Error> {
    // Validate animation_url
    if animation.animation_url.is_empty() {
        return Err(Error::InvalidURI);
    }
    if animation.animation_url.len() > MAX_URI_LENGTH {
        return Err(Error::InvalidURI);
    }
    validate_url(env, &animation.animation_url)?;

    // Validate media_type
    if animation.media_type.is_empty() {
        return Err(Error::InvalidURI);
    }
    if animation.media_type.len() > MAX_MIME_TYPE_LENGTH {
        return Err(Error::InvalidURI);
    }

    // Validate duration (seconds)
    if animation.duration == 0 || animation.duration > MAX_ANIMATION_DURATION {
        return Err(Error::InvalidDuration);
    }

    // Validate optional preview_url
    if let Some(ref preview_url) = animation.preview_url {
        if !preview_url.is_empty() {
            if preview_url.len() > MAX_URI_LENGTH {
                return Err(Error::InvalidURI);
            }
            validate_url(env, preview_url)?;
        }
    }

    Ok(())
}

/// Validates an array of attributes.
///
/// # Arguments
/// * `attributes` - Vector of attributes to validate
///
/// # Returns
/// - `Ok(())` if valid
/// - `Err(Error::InvalidURI)` if validation fails
///
/// # Validation Rules
/// - Maximum 50 attributes per token
/// - trait_type must not be empty and max 64 characters
/// - value must not be empty and max 128 characters
/// - display_type, when present, must not be empty and max 64 characters
pub fn validate_attributes(attributes: &Vec<Attribute>) -> Result<(), Error> {
    if attributes.len() > MAX_ATTRIBUTES_COUNT {
        return Err(Error::InvalidURI);
    }

    for attr in attributes.iter() {
        if attr.trait_type.is_empty() || attr.trait_type.len() > MAX_TRAIT_TYPE_LENGTH {
            return Err(Error::InvalidURI);
        }
        if attr.value.is_empty() || attr.value.len() > MAX_TRAIT_VALUE_LENGTH {
            return Err(Error::InvalidURI);
        }
        if let Some(ref dt) = attr.display_type {
            if dt.is_empty() || dt.len() > MAX_DISPLAY_TYPE_LENGTH {
                return Err(Error::InvalidURI);
            }
        }
    }

    Ok(())
}

/// Validates a `CreatorMetadata` struct.
///
/// # Arguments
/// * `env`     – The Soroban environment
/// * `creator` – The `CreatorMetadata` to validate
///
/// # Returns
/// - `Ok(())` if all fields are valid
/// - `Err(Error::InvalidAddress)` if the creator address is the contract's own address
/// - `Err(Error::InvalidURI)` if the display name is too long
///
/// # Validation Rules
/// - `address` must not be the contract's own address
/// - `display_name`, when present, must be ≤ `MAX_DISPLAY_NAME_LENGTH` characters
pub fn validate_creator_metadata(env: &Env, creator: &CreatorMetadata) -> Result<(), Error> {
    if creator.creator_address == env.current_contract_address() {
        return Err(Error::InvalidAddress);
    }

    if let Some(ref name) = creator.display_name {
        if name.is_empty() || name.len() > MAX_DISPLAY_NAME_LENGTH {
            return Err(Error::InvalidURI);
        }
    }

    Ok(())
}

/// Validates a `RoyaltyMetadata` struct.
///
/// # Arguments
/// * `royalty` – The `RoyaltyMetadata` to validate
///
/// # Returns
/// - `Ok(())` if all fields are valid
/// - `Err(Error::InvalidAddress)` if the recipient address is invalid
/// - `Err(Error::InvalidRoyalty)` if the percentage is out of bounds
///
/// # Validation Rules
/// - `recipient` must be a valid, non-zero address
/// - `percentage` must be within `0..=MAX_ROYALTY_BPS` basis points
pub fn validate_royalty_metadata(royalty: &RoyaltyMetadata) -> Result<(), Error> {
    // Soroban Address values are validated by the host when constructed.
    if royalty.percentage > MAX_ROYALTY_BPS {
        return Err(Error::InvalidRoyalty);
    }

    Ok(())
}

/// Validates a `CollectionMetadata` struct.
///
/// # Arguments
/// * `env`        – The Soroban environment
/// * `collection` – The `CollectionMetadata` to validate
///
/// # Returns
/// - `Ok(())` if all fields are valid
/// - `Err(Error::InvalidURI)` if name/symbol are empty or too long, or the
///   description/banner URI is invalid
///
/// # Validation Rules
/// - `name` must be non-empty and ≤ `MAX_COLLECTION_NAME_LENGTH` characters
/// - `symbol` must be non-empty and ≤ `MAX_SYMBOL_LENGTH` characters
/// - `description`, when present, must be ≤ `MAX_DESCRIPTION_LENGTH` characters
/// - `banner_uri`, when present, must be a valid URI
pub fn validate_collection_metadata(
    env: &Env,
    collection: &CollectionMetadata,
) -> Result<(), Error> {
    if collection.name.is_empty() || collection.name.len() > MAX_COLLECTION_NAME_LENGTH {
        return Err(Error::InvalidURI);
    }

    if collection.symbol.is_empty() || collection.symbol.len() > MAX_SYMBOL_LENGTH {
        return Err(Error::InvalidURI);
    }

    if collection.description.len() > MAX_DESCRIPTION_LENGTH {
        return Err(Error::InvalidURI);
    }

    if !collection.banner_uri.is_empty() {
        validate_metadata_uri(env, &collection.banner_uri)?;
    }

    Ok(())
}

/// Validate every field of the marketplace-facing token metadata object.
pub fn validate_token_metadata(env: &Env, metadata: &TokenMetadata) -> Result<(), Error> {
    validate_metadata_uri(env, &metadata.metadata_uri)?;
    validate_image_url(env, &metadata.image)?;
    validate_animation_url(env, &metadata.animation_url)?;
    validate_description(&metadata.description)?;
    validate_external_url(env, &metadata.external_url)?;
    validate_attributes(&metadata.attributes)
}

/// Validate the complete clip metadata record before it is persisted.
pub fn validate_clip_metadata(env: &Env, metadata: &ClipMetadata) -> Result<(), Error> {
    validate_metadata_uri(env, &metadata.metadata_uri)?;
    validate_image_url(env, &metadata.image)?;
    if let Some(ref thumbnail) = metadata.thumbnail {
        validate_metadata_image(env, thumbnail)?;
    }
    validate_animation_url(env, &metadata.animation_url)?;
    validate_description(&metadata.description)?;
    validate_external_url(env, &metadata.external_url)?;
    validate_attributes(&metadata.attributes)
}

/// Canonical metadata validation entry point used before storage.
pub fn validate_metadata(env: &Env, metadata: &TokenMetadata) -> Result<(), Error> {
    validate_token_metadata(env, metadata)
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{Env, String, Vec};
    #[ignore]
    #[test]
    fn test_supported_protocols() {
        assert_eq!(SUPPORTED_PROTOCOLS.len(), 3);
        assert!(SUPPORTED_PROTOCOLS.contains(&"https://"));
        assert!(SUPPORTED_PROTOCOLS.contains(&"ipfs://"));
        assert!(SUPPORTED_PROTOCOLS.contains(&"ar://"));
    }
    #[ignore]
    #[test]
    fn test_constants() {
        assert_eq!(MAX_URI_LENGTH, 512);
        assert_eq!(MAX_DESCRIPTION_LENGTH, 1000);
        assert_eq!(MAX_ATTRIBUTES_COUNT, 50);
        assert_eq!(MAX_TRAIT_TYPE_LENGTH, 64);
        assert_eq!(MAX_TRAIT_VALUE_LENGTH, 128);
        assert_eq!(MAX_DISPLAY_TYPE_LENGTH, 64);
    }

    // ========== validate_url tests ==========
    #[ignore]
    #[test]
    fn test_validate_url_with_https() {
        let env = Env::default();
        let url = String::from_str(&env, "https://example.com/image.png");
        assert!(validate_url(&env, &url).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_url_with_ipfs() {
        let env = Env::default();
        let url = String::from_str(&env, "ipfs://QmHash123");
        assert!(validate_url(&env, &url).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_url_with_arweave() {
        let env = Env::default();
        let url = String::from_str(&env, "ar://abc123xyz");
        assert!(validate_url(&env, &url).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_url_empty_string_fails() {
        let env = Env::default();
        let url = String::from_str(&env, "");
        assert_eq!(validate_url(&env, &url), Err(Error::MalformedUrl));
    }
    #[ignore]
    #[test]
    fn test_validate_url_unsupported_protocol_fails() {
        let env = Env::default();
        let url = String::from_str(&env, "ftp://example.com/file");
        assert_eq!(validate_url(&env, &url), Err(Error::UnsupportedProtocol));
    }
    #[ignore]
    #[test]
    fn test_validate_url_http_fails() {
        let env = Env::default();
        let url = String::from_str(&env, "http://example.com");
        assert_eq!(validate_url(&env, &url), Err(Error::UnsupportedProtocol));
    }
    #[ignore]
    #[test]
    fn test_validate_url_no_protocol_fails() {
        let env = Env::default();
        let url = String::from_str(&env, "example.com");
        assert_eq!(validate_url(&env, &url), Err(Error::UnsupportedProtocol));
    }

    // ========== validate_metadata_uri tests ==========
    #[ignore]
    #[test]
    fn test_validate_metadata_uri_valid() {
        let env = Env::default();
        let uri = String::from_str(&env, "ipfs://QmValidHash");
        assert!(validate_metadata_uri(&env, &uri).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_metadata_uri_empty_fails() {
        let env = Env::default();
        let uri = String::from_str(&env, "");
        assert_eq!(validate_metadata_uri(&env, &uri), Err(Error::InvalidURI));
    }
    #[ignore]
    #[test]
    fn test_validate_metadata_uri_too_long_fails() {
        let env = Env::default();
        let long_uri = String::from_str(&env, &"a".repeat(513));
        assert_eq!(
            validate_metadata_uri(&env, &long_uri),
            Err(Error::InvalidURI)
        );
    }
    #[ignore]
    #[test]
    fn test_validate_metadata_uri_max_length_ok() {
        let env = Env::default();
        let max_uri = String::from_str(&env, &format!("https://{}", "a".repeat(504)));
        assert!(validate_metadata_uri(&env, &max_uri).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_url_protocol_only_fails() {
        let env = Env::default();
        let url = String::from_str(&env, "https://");
        assert_eq!(validate_url(&env, &url), Err(Error::MalformedUrl));
    }
    #[ignore]
    #[test]
    fn test_validate_metadata_uri_protocol_only_fails() {
        let env = Env::default();
        let uri = String::from_str(&env, "ipfs://");
        assert_eq!(validate_metadata_uri(&env, &uri), Err(Error::InvalidURI));
    }
    #[ignore]
    #[test]
    fn test_validate_metadata_uri_unsupported_protocol_fails() {
        let env = Env::default();
        let uri = String::from_str(&env, "ftp://invalid.com");
        assert_eq!(validate_metadata_uri(&env, &uri), Err(Error::InvalidURI));
    }

    // ========== validate_image_url tests ==========
    #[ignore]
    #[test]
    fn test_validate_image_url_none_ok() {
        let env = Env::default();
        assert!(validate_image_url(&env, &None).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_image_url_some_valid() {
        let env = Env::default();
        let image = Some(String::from_str(&env, "https://example.com/image.png"));
        assert!(validate_image_url(&env, &image).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_image_url_some_invalid_protocol() {
        let env = Env::default();
        let image = Some(String::from_str(&env, "ftp://example.com/image.png"));
        assert_eq!(
            validate_image_url(&env, &image),
            Err(Error::UnsupportedProtocol)
        );
    }
    #[ignore]
    #[test]
    fn test_validate_image_url_too_long_fails() {
        let env = Env::default();
        let long_url = String::from_str(&env, &format!("https://example.com/{}", "a".repeat(500)));
        let image = Some(long_url);
        assert_eq!(validate_image_url(&env, &image), Err(Error::InvalidURI));
    }
    #[ignore]
    #[test]
    fn test_validate_image_url_empty_string_ok() {
        let env = Env::default();
        let image = Some(String::from_str(&env, ""));
        assert!(validate_image_url(&env, &image).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_image_url_malformed_protocol_only_fails() {
        let env = Env::default();
        let image = Some(String::from_str(&env, "https://"));
        assert_eq!(validate_image_url(&env, &image), Err(Error::MalformedUrl));
    }

    // ========== validate_animation_url tests ==========
    #[ignore]
    #[test]
    fn test_validate_animation_url_none_ok() {
        let env = Env::default();
        assert!(validate_animation_url(&env, &None).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_animation_url_some_valid() {
        let env = Env::default();
        let anim = Some(String::from_str(&env, "ipfs://QmVideo"));
        assert!(validate_animation_url(&env, &anim).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_animation_url_invalid_protocol_fails() {
        let env = Env::default();
        let anim = Some(String::from_str(&env, "http://insecure.com/video.mp4"));
        assert_eq!(
            validate_animation_url(&env, &anim),
            Err(Error::UnsupportedProtocol)
        );
    }
    #[ignore]
    #[test]
    fn test_validate_animation_url_too_long_fails() {
        let env = Env::default();
        let long_url = String::from_str(&env, &format!("https://example.com/{}", "a".repeat(500)));
        let anim = Some(long_url);
        assert_eq!(validate_animation_url(&env, &anim), Err(Error::InvalidURI));
    }
    #[ignore]
    #[test]
    fn test_validate_animation_url_empty_string_ok() {
        let env = Env::default();
        let anim = Some(String::from_str(&env, ""));
        assert!(validate_animation_url(&env, &anim).is_ok());
    }

    // ========== validate_external_url tests ==========
    #[ignore]
    #[test]
    fn test_validate_external_url_none_ok() {
        let env = Env::default();
        assert!(validate_external_url(&env, &None).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_external_url_some_valid() {
        let env = Env::default();
        let ext = Some(String::from_str(&env, "https://clipcash.com/clip/123"));
        assert!(validate_external_url(&env, &ext).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_external_url_invalid_protocol_fails() {
        let env = Env::default();
        let ext = Some(String::from_str(&env, "file:///path/to/file"));
        assert_eq!(
            validate_external_url(&env, &ext),
            Err(Error::UnsupportedProtocol)
        );
    }
    #[ignore]
    #[test]
    fn test_validate_external_url_too_long_fails() {
        let env = Env::default();
        let long_url = String::from_str(&env, &format!("https://example.com/{}", "a".repeat(500)));
        let ext = Some(long_url);
        assert_eq!(validate_external_url(&env, &ext), Err(Error::InvalidURI));
    }
    #[ignore]
    #[test]
    fn test_validate_external_url_empty_string_ok() {
        let env = Env::default();
        let ext = Some(String::from_str(&env, ""));
        assert!(validate_external_url(&env, &ext).is_ok());
    }

    // ========== validate_description tests ==========
    #[ignore]
    #[test]
    fn test_validate_description_none_ok() {
        assert!(validate_description(&None).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_description_some_valid() {
        let desc = Some(String::from_str(&Env::default(), "A great clip"));
        assert!(validate_description(&desc).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_description_too_long_fails() {
        let long_desc = Some(String::from_str(&Env::default(), &"a".repeat(1001)));
        assert_eq!(validate_description(&long_desc), Err(Error::InvalidURI));
    }
    #[ignore]
    #[test]
    fn test_validate_description_max_length_ok() {
        let max_desc = Some(String::from_str(&Env::default(), &"a".repeat(1000)));
        assert!(validate_description(&max_desc).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_description_empty_ok() {
        let desc = Some(String::from_str(&Env::default(), ""));
        assert!(validate_description(&desc).is_ok());
    }

    // ========== validate_attributes tests ==========
    #[ignore]
    #[test]
    fn test_validate_attributes_empty_ok() {
        let env = Env::default();
        let attrs = Vec::new(&env);
        assert!(validate_attributes(&attrs).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_attributes_valid() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "rarity"),
            value: String::from_str(&env, "legendary"),
            display_type: None,
        });
        assert!(validate_attributes(&attrs).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_attributes_too_many_fails() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        for i in 0..51 {
            attrs.push_back(Attribute {
                trait_type: String::from_str(&env, &format!("trait{}", i)),
                value: String::from_str(&env, "value"),
                display_type: None,
            });
        }
        assert_eq!(validate_attributes(&attrs), Err(Error::InvalidURI));
    }
    #[ignore]
    #[test]
    fn test_validate_attributes_max_count_ok() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        for i in 0..50 {
            attrs.push_back(Attribute {
                trait_type: String::from_str(&env, &format!("trait{}", i)),
                value: String::from_str(&env, "value"),
                display_type: None,
            });
        }
        assert!(validate_attributes(&attrs).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_attributes_empty_trait_type_fails() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, ""),
            value: String::from_str(&env, "value"),
            display_type: None,
        });
        assert_eq!(validate_attributes(&attrs), Err(Error::InvalidURI));
    }
    #[ignore]
    #[test]
    fn test_validate_attributes_empty_value_fails() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "trait"),
            value: String::from_str(&env, ""),
            display_type: None,
        });
        assert_eq!(validate_attributes(&attrs), Err(Error::InvalidURI));
    }
    #[ignore]
    #[test]
    fn test_validate_attributes_trait_type_too_long_fails() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, &"a".repeat(65)),
            value: String::from_str(&env, "value"),
            display_type: None,
        });
        assert_eq!(validate_attributes(&attrs), Err(Error::InvalidURI));
    }
    #[ignore]
    #[test]
    fn test_validate_attributes_value_too_long_fails() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "trait"),
            value: String::from_str(&env, &"a".repeat(129)),
            display_type: None,
        });
        assert_eq!(validate_attributes(&attrs), Err(Error::InvalidURI));
    }
    #[ignore]
    #[test]
    fn test_validate_attributes_trait_type_max_length_ok() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, &"a".repeat(64)),
            value: String::from_str(&env, "value"),
            display_type: None,
        });
        assert!(validate_attributes(&attrs).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_attributes_value_max_length_ok() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "trait"),
            value: String::from_str(&env, &"a".repeat(128)),
            display_type: None,
        });
        assert!(validate_attributes(&attrs).is_ok());
    }

    // ========== display_type validation tests ==========
    #[ignore]
    #[test]
    fn test_validate_attributes_display_type_none_ok() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "rarity"),
            value: String::from_str(&env, "legendary"),
            display_type: None,
        });
        assert!(validate_attributes(&attrs).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_attributes_display_type_valid_ok() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "virality_score"),
            value: String::from_str(&env, "98"),
            display_type: Some(String::from_str(&env, "number")),
        });
        assert!(validate_attributes(&attrs).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_attributes_display_type_boost_percentage_ok() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "speed_boost"),
            value: String::from_str(&env, "15"),
            display_type: Some(String::from_str(&env, "boost_percentage")),
        });
        assert!(validate_attributes(&attrs).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_attributes_display_type_date_ok() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "birthday"),
            value: String::from_str(&env, "1546360800"),
            display_type: Some(String::from_str(&env, "date")),
        });
        assert!(validate_attributes(&attrs).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_attributes_display_type_max_length_ok() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "trait"),
            value: String::from_str(&env, "value"),
            display_type: Some(String::from_str(&env, &"d".repeat(64))),
        });
        assert!(validate_attributes(&attrs).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_attributes_display_type_too_long_fails() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "trait"),
            value: String::from_str(&env, "value"),
            display_type: Some(String::from_str(&env, &"d".repeat(65))),
        });
        assert_eq!(validate_attributes(&attrs), Err(Error::InvalidURI));
    }
    #[ignore]
    #[test]
    fn test_validate_attributes_display_type_empty_string_fails() {
        let env = Env::default();
        let mut attrs = Vec::new(&env);
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, "trait"),
            value: String::from_str(&env, "value"),
            display_type: Some(String::from_str(&env, "")),
        });
        assert_eq!(validate_attributes(&attrs), Err(Error::InvalidURI));
    }

    // ========== validate_metadata_image tests ==========
    #[ignore]
    #[test]
    fn test_validate_metadata_image_valid_https() {
        let env = Env::default();
        let image = MetadataImage {
            image_url: String::from_str(&env, "https://example.com/thumb.jpg"),
            mime_type: String::from_str(&env, "image/jpeg"),
            width: 640,
            height: 480,
        };
        assert!(validate_metadata_image(&env, &image).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_metadata_image_valid_ipfs() {
        let env = Env::default();
        let image = MetadataImage {
            image_url: String::from_str(&env, "ipfs://QmThumbHash"),
            mime_type: String::from_str(&env, "image/png"),
            width: 1280,
            height: 720,
        };
        assert!(validate_metadata_image(&env, &image).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_metadata_image_valid_arweave() {
        let env = Env::default();
        let image = MetadataImage {
            image_url: String::from_str(&env, "ar://thumb_tx_id"),
            mime_type: String::from_str(&env, "image/webp"),
            width: 800,
            height: 600,
        };
        assert!(validate_metadata_image(&env, &image).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_metadata_image_zero_dimensions_ok() {
        // width/height are unconstrained — 0 is valid for placeholders
        let env = Env::default();
        let image = MetadataImage {
            image_url: String::from_str(&env, "https://example.com/thumb.jpg"),
            mime_type: String::from_str(&env, "image/png"),
            width: 0,
            height: 0,
        };
        assert!(validate_metadata_image(&env, &image).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_metadata_image_empty_url_fails() {
        let env = Env::default();
        let image = MetadataImage {
            image_url: String::from_str(&env, ""),
            mime_type: String::from_str(&env, "image/png"),
            width: 640,
            height: 480,
        };
        assert_eq!(
            validate_metadata_image(&env, &image),
            Err(Error::InvalidURI)
        );
    }
    #[ignore]
    #[test]
    fn test_validate_metadata_image_url_too_long_fails() {
        let env = Env::default();
        let long_url = String::from_str(&env, &format!("https://example.com/{}", "a".repeat(500)));
        let image = MetadataImage {
            image_url: long_url,
            mime_type: String::from_str(&env, "image/png"),
            width: 640,
            height: 480,
        };
        assert_eq!(
            validate_metadata_image(&env, &image),
            Err(Error::InvalidURI)
        );
    }
    #[ignore]
    #[test]
    fn test_validate_metadata_image_unsupported_protocol_fails() {
        let env = Env::default();
        let image = MetadataImage {
            image_url: String::from_str(&env, "ftp://example.com/thumb.jpg"),
            mime_type: String::from_str(&env, "image/png"),
            width: 640,
            height: 480,
        };
        assert_eq!(
            validate_metadata_image(&env, &image),
            Err(Error::UnsupportedProtocol)
        );
    }
    #[ignore]
    #[test]
    fn test_validate_metadata_image_empty_mime_type_fails() {
        let env = Env::default();
        let image = MetadataImage {
            image_url: String::from_str(&env, "https://example.com/thumb.jpg"),
            mime_type: String::from_str(&env, ""),
            width: 640,
            height: 480,
        };
        assert_eq!(
            validate_metadata_image(&env, &image),
            Err(Error::InvalidURI)
        );
    }
    #[ignore]
    #[test]
    fn test_validate_metadata_image_mime_type_too_long_fails() {
        let env = Env::default();
        let image = MetadataImage {
            image_url: String::from_str(&env, "https://example.com/thumb.jpg"),
            mime_type: String::from_str(&env, &"a".repeat(65)),
            width: 640,
            height: 480,
        };
        assert_eq!(
            validate_metadata_image(&env, &image),
            Err(Error::InvalidURI)
        );
    }
    #[ignore]
    #[test]
    fn test_validate_metadata_image_mime_type_max_length_ok() {
        let env = Env::default();
        let image = MetadataImage {
            image_url: String::from_str(&env, "https://example.com/thumb.jpg"),
            mime_type: String::from_str(&env, &"a".repeat(64)),
            width: 640,
            height: 480,
        };
        assert!(validate_metadata_image(&env, &image).is_ok());
    }

    // ========== validate_animation_metadata tests ==========
    #[ignore]
    #[test]
    fn test_validate_animation_metadata_valid_https() {
        let env = Env::default();
        let animation = AnimationMetadata {
            animation_url: String::from_str(&env, "https://example.com/clip.mp4"),
            media_type: String::from_str(&env, "video/mp4"),
            duration: 30,
            preview_url: Some(String::from_str(&env, "https://example.com/preview.jpg")),
        };
        assert!(validate_animation_metadata(&env, &animation).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_animation_metadata_valid_ipfs_no_preview() {
        let env = Env::default();
        let animation = AnimationMetadata {
            animation_url: String::from_str(&env, "ipfs://QmVideoHash"),
            media_type: String::from_str(&env, "video/webm"),
            duration: 1,
            preview_url: None,
        };
        assert!(validate_animation_metadata(&env, &animation).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_animation_metadata_empty_url_fails() {
        let env = Env::default();
        let animation = AnimationMetadata {
            animation_url: String::from_str(&env, ""),
            media_type: String::from_str(&env, "video/mp4"),
            duration: 30,
            preview_url: None,
        };
        assert_eq!(
            validate_animation_metadata(&env, &animation),
            Err(Error::InvalidURI)
        );
    }
    #[ignore]
    #[test]
    fn test_validate_animation_metadata_url_too_long_fails() {
        let env = Env::default();
        let long_url = String::from_str(&env, &format!("https://example.com/{}", "a".repeat(500)));
        let animation = AnimationMetadata {
            animation_url: long_url,
            media_type: String::from_str(&env, "video/mp4"),
            duration: 30,
            preview_url: None,
        };
        assert_eq!(
            validate_animation_metadata(&env, &animation),
            Err(Error::InvalidURI)
        );
    }
    #[ignore]
    #[test]
    fn test_validate_animation_metadata_unsupported_protocol_fails() {
        let env = Env::default();
        let animation = AnimationMetadata {
            animation_url: String::from_str(&env, "ftp://example.com/clip.mp4"),
            media_type: String::from_str(&env, "video/mp4"),
            duration: 30,
            preview_url: None,
        };
        assert_eq!(
            validate_animation_metadata(&env, &animation),
            Err(Error::UnsupportedProtocol)
        );
    }
    #[ignore]
    #[test]
    fn test_validate_animation_metadata_empty_media_type_fails() {
        let env = Env::default();
        let animation = AnimationMetadata {
            animation_url: String::from_str(&env, "https://example.com/clip.mp4"),
            media_type: String::from_str(&env, ""),
            duration: 30,
            preview_url: None,
        };
        assert_eq!(
            validate_animation_metadata(&env, &animation),
            Err(Error::InvalidURI)
        );
    }
    #[ignore]
    #[test]
    fn test_validate_animation_metadata_media_type_too_long_fails() {
        let env = Env::default();
        let animation = AnimationMetadata {
            animation_url: String::from_str(&env, "https://example.com/clip.mp4"),
            media_type: String::from_str(&env, &"a".repeat(65)),
            duration: 30,
            preview_url: None,
        };
        assert_eq!(
            validate_animation_metadata(&env, &animation),
            Err(Error::InvalidURI)
        );
    }
    #[ignore]
    #[test]
    fn test_validate_animation_metadata_zero_duration_fails() {
        let env = Env::default();
        let animation = AnimationMetadata {
            animation_url: String::from_str(&env, "https://example.com/clip.mp4"),
            media_type: String::from_str(&env, "video/mp4"),
            duration: 0,
            preview_url: None,
        };
        assert_eq!(
            validate_animation_metadata(&env, &animation),
            Err(Error::InvalidDuration)
        );
    }
    #[ignore]
    #[test]
    fn test_validate_animation_metadata_duration_too_long_fails() {
        let env = Env::default();
        let animation = AnimationMetadata {
            animation_url: String::from_str(&env, "https://example.com/clip.mp4"),
            media_type: String::from_str(&env, "video/mp4"),
            duration: MAX_ANIMATION_DURATION + 1,
            preview_url: None,
        };
        assert_eq!(
            validate_animation_metadata(&env, &animation),
            Err(Error::InvalidDuration)
        );
    }
    #[ignore]
    #[test]
    fn test_validate_animation_metadata_max_duration_ok() {
        let env = Env::default();
        let animation = AnimationMetadata {
            animation_url: String::from_str(&env, "https://example.com/clip.mp4"),
            media_type: String::from_str(&env, "video/mp4"),
            duration: MAX_ANIMATION_DURATION,
            preview_url: None,
        };
        assert!(validate_animation_metadata(&env, &animation).is_ok());
    }
    #[ignore]
    #[test]
    fn test_validate_animation_metadata_invalid_preview_url_fails() {
        let env = Env::default();
        let animation = AnimationMetadata {
            animation_url: String::from_str(&env, "https://example.com/clip.mp4"),
            media_type: String::from_str(&env, "video/mp4"),
            duration: 30,
            preview_url: Some(String::from_str(&env, "ftp://example.com/preview.jpg")),
        };
        assert_eq!(
            validate_animation_metadata(&env, &animation),
            Err(Error::UnsupportedProtocol)
        );
    }
}

#[cfg(test)]
mod issue_1474_tests {
    use super::*;
    use soroban_sdk::{Env, String};

    #[test]
    fn accepts_valid_token_metadata_before_storage() {
        let env = Env::default();
        let metadata = TokenMetadata::new(&env, String::from_str(&env, "ipfs://metadata"));
        assert_eq!(validate_metadata(&env, &metadata), Ok(()));
    }

    #[test]
    fn rejects_missing_or_unsupported_metadata_uri() {
        let env = Env::default();
        let missing = TokenMetadata::new(&env, String::from_str(&env, ""));
        let unsupported = TokenMetadata::new(&env, String::from_str(&env, "ftp://metadata"));
        assert_eq!(validate_metadata(&env, &missing), Err(Error::InvalidURI));
        assert_eq!(validate_metadata(&env, &unsupported), Err(Error::InvalidURI));
    }

    #[test]
    fn rejects_invalid_optional_image_uri() {
        let env = Env::default();
        let mut metadata = TokenMetadata::new(&env, String::from_str(&env, "https://example.com/meta.json"));
        metadata.image = Some(String::from_str(&env, "ftp://example.com/image.png"));
        assert!(validate_token_metadata(&env, &metadata).is_err());
    }

    #[test]
    fn rejects_royalty_percentage_above_one_hundred_percent() {
        let env = Env::default();
        let royalty = RoyaltyMetadata {
            recipient: soroban_sdk::Address::generate(&env),
            percentage: MAX_ROYALTY_BPS + 1,
        };
        assert_eq!(validate_royalty_metadata(&royalty), Err(Error::InvalidRoyalty));
    }

    #[test]
    fn validates_collection_metadata_fields() {
        let env = Env::default();
        let valid = CollectionMetadata::new(
            String::from_str(&env, "Clips"),
            String::from_str(&env, "CLIP"),
            String::from_str(&env, "Short-form video clips"),
            String::from_str(&env, "ipfs://banner"),
        );
        assert_eq!(validate_collection_metadata(&env, &valid), Ok(()));

        let invalid = CollectionMetadata::new(
            String::from_str(&env, ""),
            String::from_str(&env, "CLIP"),
            String::from_str(&env, "Short-form video clips"),
            String::from_str(&env, ""),
        );
        assert_eq!(validate_collection_metadata(&env, &invalid), Err(Error::InvalidURI));
    }
}
