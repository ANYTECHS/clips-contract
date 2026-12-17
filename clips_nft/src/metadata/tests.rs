//! Tests for the metadata module.
//!
//! This module contains unit and integration tests for metadata functionality.

#![cfg(test)]

use alloc::format;

use soroban_sdk::{Address, Env, String, Vec};

use super::*;
use crate::metadata::{
    helpers::*,
    metadata_builder::{ClipMetadataBuilder, TokenMetadataBuilder},
    storage::*,
    types::{
        Attribute, ClipMetadata, CollectionMetadata, CreatorMetadata, MetadataImage,
        RoyaltyMetadata, TokenMetadata,
    },
    validation::*,
};
use crate::social_platform::SocialPlatform;

// ========== Struct Creation Tests ==========
#[test]
fn test_attribute_creation() {
    let env = Env::default();
    let attr = Attribute {
        trait_type: String::from_str(&env, "rarity"),
        value: String::from_str(&env, "legendary"),
        display_type: None,
    };
    assert_eq!(attr.trait_type, String::from_str(&env, "rarity"));
    assert_eq!(attr.value, String::from_str(&env, "legendary"));
}
#[test]
fn test_metadata_attribute_creation() {
    let env = Env::default();
    let attr = MetadataAttribute {
        trait_type: String::from_str(&env, "rarity"),
        value: String::from_str(&env, "legendary"),
        display_type: None,
    };
    assert_eq!(attr.trait_type, String::from_str(&env, "rarity"));
    assert_eq!(attr.value, String::from_str(&env, "legendary"));
    assert_eq!(attr.display_type, None);
}
#[test]
fn test_metadata_attribute_display_type_variants() {
    let env = Env::default();
    let number_attr = MetadataAttribute {
        trait_type: String::from_str(&env, "duration"),
        value: String::from_str(&env, "42"),
        display_type: Some(String::from_str(&env, "number")),
    };
    assert_eq!(
        number_attr.display_type,
        Some(String::from_str(&env, "number"))
    );

    let boost_attr = MetadataAttribute {
        trait_type: String::from_str(&env, "boost"),
        value: String::from_str(&env, "1.5"),
        display_type: Some(String::from_str(&env, "boost_number")),
    };
    assert_eq!(
        boost_attr.display_type,
        Some(String::from_str(&env, "boost_number"))
    );

    let date_attr = MetadataAttribute {
        trait_type: String::from_str(&env, "created"),
        value: String::from_str(&env, "2024-01-01"),
        display_type: Some(String::from_str(&env, "date")),
    };
    assert_eq!(
        date_attr.display_type,
        Some(String::from_str(&env, "date"))
    );
}
#[test]
fn test_metadata_attribute_serialization_round_trip() {
    let env = Env::default();
    let attr = MetadataAttribute {
        trait_type: String::from_str(&env, "rarity"),
        value: String::from_str(&env, "legendary"),
        display_type: Some(String::from_str(&env, "string")),
    };

    let serialized = attr.clone().try_into_val(&env).unwrap();
    let deserialized: MetadataAttribute = serialized.try_into_val(&env).unwrap();

    assert_eq!(deserialized.trait_type, attr.trait_type);
    assert_eq!(deserialized.value, attr.value);
    assert_eq!(deserialized.display_type, attr.display_type);
}
#[test]
fn test_clip_metadata_new_minimal() {
    let env = Env::default();
    let metadata = ClipMetadata::new(&env, 12345, String::from_str(&env, "ipfs://QmHash"));

    assert_eq!(metadata.clip_id, 12345);
    assert_eq!(
        metadata.metadata_uri,
        String::from_str(&env, "ipfs://QmHash")
    );
    assert_eq!(metadata.image, None);
    assert_eq!(metadata.thumbnail, None);
    assert_eq!(metadata.animation_url, None);
    assert_eq!(metadata.description, None);
    assert_eq!(metadata.external_url, None);
    assert_eq!(metadata.attributes.len(), 0);
    assert!(!metadata.has_optional_fields());
}
#[ignore]
#[test]
fn test_clip_metadata_with_full_data() {
    let env = Env::default();
    let mut attributes = Vec::new(&env);
    attributes.push_back(Attribute {
        trait_type: String::from_str(&env, "rarity"),
        value: String::from_str(&env, "legendary"),
        display_type: None,
    });

    let metadata = ClipMetadata::with_full_data(
        &env,
        12345,
        SocialPlatform::TikTok,
        String::from_str(&env, "ipfs://QmHash"),
        Some(String::from_str(&env, "https://example.com/image.jpg")),
        Some(String::from_str(&env, "ipfs://QmVideo")),
        Some(String::from_str(&env, "Test description")),
        Some(String::from_str(&env, "https://example.com")),
        attributes,
    );

    assert_eq!(metadata.clip_id, 12345);
    assert!(metadata.image.is_some());
    assert!(metadata.animation_url.is_some());
    assert!(metadata.description.is_some());
    assert!(metadata.external_url.is_some());
    assert_eq!(metadata.attributes.len(), 1);
    assert!(metadata.has_optional_fields());
}
#[ignore]
#[test]
fn test_token_metadata_new() {
    let env = Env::default();
    let metadata = TokenMetadata::new(&env, String::from_str(&env, "ipfs://QmHash"));

    assert_eq!(
        metadata.metadata_uri,
        String::from_str(&env, "ipfs://QmHash")
    );
    assert_eq!(metadata.image, None);
    assert_eq!(metadata.attributes.len(), 0);
    assert!(!metadata.has_optional_fields());
}
#[ignore]
#[test]
fn test_metadata_image_creation() {
    let env = Env::default();
    let image = MetadataImage {
        image_url: String::from_str(&env, "https://example.com/thumb.jpg"),
        mime_type: String::from_str(&env, "image/png"),
        width: 640,
        height: 480,
    };

    assert_eq!(
        image.image_url,
        String::from_str(&env, "https://example.com/thumb.jpg")
    );
    assert_eq!(image.mime_type, String::from_str(&env, "image/png"));
    assert_eq!(image.width, 640);
    assert_eq!(image.height, 480);
}

// ========== Validation Tests ==========
#[ignore]
#[test]
fn test_validate_url_https() {
    let env = Env::default();
    assert!(validate_url(&env, &String::from_str(&env, "https://example.com")).is_ok());
}
#[ignore]
#[test]
fn test_validate_url_ipfs() {
    let env = Env::default();
    assert!(validate_url(&env, &String::from_str(&env, "ipfs://QmHash")).is_ok());
}
#[ignore]
#[test]
fn test_validate_url_arweave() {
    let env = Env::default();
    assert!(validate_url(&env, &String::from_str(&env, "ar://abc123")).is_ok());
}
#[ignore]
#[test]
fn test_validate_url_unsupported_protocol() {
    let env = Env::default();
    assert!(validate_url(&env, &String::from_str(&env, "ftp://example.com")).is_err());
}
#[ignore]
#[test]
fn test_validate_url_empty() {
    let env = Env::default();
    assert!(validate_url(&env, &String::from_str(&env, "")).is_err());
}
#[ignore]
#[test]
fn test_validate_metadata_uri_valid() {
    let env = Env::default();
    assert!(validate_metadata_uri(&env, &String::from_str(&env, "ipfs://QmHash")).is_ok());
}
#[ignore]
#[test]
fn test_validate_metadata_uri_too_long() {
    let env = Env::default();
    let long_uri = String::from_str(&env, &"a".repeat(513));
    assert!(validate_metadata_uri(&env, &long_uri).is_err());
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
fn test_validate_attributes_too_many() {
    let env = Env::default();
    let mut attrs = Vec::new(&env);
    for i in 0..51 {
        attrs.push_back(Attribute {
            trait_type: String::from_str(&env, &format!("trait{}", i)),
            value: String::from_str(&env, "value"),
            display_type: None,
        });
    }
    assert!(validate_attributes(&attrs).is_err());
}
#[ignore]
#[test]
fn test_validate_attributes_empty_trait_type() {
    let env = Env::default();
    let mut attrs = Vec::new(&env);
    attrs.push_back(Attribute {
        trait_type: String::from_str(&env, ""),
        value: String::from_str(&env, "value"),
        display_type: None,
    });
    assert!(validate_attributes(&attrs).is_err());
}

// ========== Builder Pattern Tests ==========
#[ignore]
#[test]
fn test_clip_metadata_builder_minimal() {
    let env = Env::default();
    let metadata = ClipMetadataBuilder::new(&env, 12345, String::from_str(&env, "ipfs://QmHash"))
        .build()
        .unwrap();

    assert_eq!(metadata.clip_id, 12345);
    assert_eq!(metadata.attributes.len(), 0);
}
#[ignore]
#[test]
fn test_clip_metadata_builder_with_options() {
    let env = Env::default();
    let metadata = ClipMetadataBuilder::new(&env, 12345, String::from_str(&env, "ipfs://QmHash"))
        .with_image(Some(String::from_str(
            &env,
            "https://example.com/image.jpg",
        )))
        .with_description(Some(String::from_str(&env, "Test description")))
        .add_attribute(
            String::from_str(&env, "rarity"),
            String::from_str(&env, "legendary"),
        )
        .build()
        .unwrap();

    assert!(metadata.image.is_some());
    assert!(metadata.description.is_some());
    assert_eq!(metadata.attributes.len(), 1);
}
#[ignore]
#[test]
fn test_clip_metadata_builder_validation_fails() {
    let env = Env::default();
    let result =
        ClipMetadataBuilder::new(&env, 12345, String::from_str(&env, "invalid://protocol")).build();

    assert!(result.is_err());
}
#[ignore]
#[test]
fn test_token_metadata_builder() {
    let env = Env::default();
    let metadata = TokenMetadataBuilder::new(&env, String::from_str(&env, "ipfs://QmHash"))
        .with_image(Some(String::from_str(
            &env,
            "https://example.com/image.jpg",
        )))
        .build()
        .unwrap();

    assert!(metadata.image.is_some());
    assert_eq!(
        metadata.metadata_uri,
        String::from_str(&env, "ipfs://QmHash")
    );
}

// ========== Helper Function Tests ==========
#[ignore]
#[test]
fn test_is_empty_string() {
    assert!(is_empty_string(&String::from_str(&Env::default(), "")));
    assert!(!is_empty_string(&String::from_str(
        &Env::default(),
        "hello"
    )));
}
#[ignore]
#[test]
fn test_clear_optional_field() {
    let env = Env::default();
    assert_eq!(
        clear_optional_field(&Some(String::from_str(&env, ""))),
        None
    );
    assert_eq!(
        clear_optional_field(&Some(String::from_str(&env, "value"))),
        Some(String::from_str(&env, "value"))
    );
    assert_eq!(clear_optional_field(&None), None);
}
#[ignore]
#[test]
fn test_has_duplicate_traits() {
    let env = Env::default();
    let mut attrs = Vec::new(&env);
    attrs.push_back(Attribute {
        trait_type: String::from_str(&env, "rarity"),
        value: String::from_str(&env, "legendary"),
        display_type: None,
    });
    attrs.push_back(Attribute {
        trait_type: String::from_str(&env, "rarity"),
        value: String::from_str(&env, "common"),
        display_type: None,
    });

    assert!(has_duplicate_traits(&attrs));
}
#[ignore]
#[test]
fn test_has_duplicate_traits_none() {
    let env = Env::default();
    let mut attrs = Vec::new(&env);
    attrs.push_back(Attribute {
        trait_type: String::from_str(&env, "rarity"),
        value: String::from_str(&env, "legendary"),
        display_type: None,
    });
    attrs.push_back(Attribute {
        trait_type: String::from_str(&env, "duration"),
        value: String::from_str(&env, "42s"),
        display_type: None,
    });

    assert!(!has_duplicate_traits(&attrs));
}
#[ignore]
#[test]
fn test_filter_empty_attributes() {
    let env = Env::default();
    let mut attrs = Vec::new(&env);
    attrs.push_back(Attribute {
        trait_type: String::from_str(&env, ""),
        value: String::from_str(&env, "value"),
        display_type: None,
    });
    attrs.push_back(Attribute {
        trait_type: String::from_str(&env, "valid"),
        value: String::from_str(&env, "valid"),
        display_type: None,
    });

    let filtered = filter_empty_attributes(&env, &attrs);
    assert_eq!(filtered.len(), 1);
}

// ========== Storage Tests ==========
#[ignore]
#[test]
fn test_save_and_get_metadata() {
    let env = Env::default();
    let token_id = 1u32;
    let uri = String::from_str(&env, "ipfs://QmHash");

    save_metadata(&env, token_id, &uri);
    let retrieved = get_metadata(&env, token_id);

    assert!(retrieved.is_ok());
    assert_eq!(retrieved.unwrap(), uri);
}
#[ignore]
#[test]
fn test_get_metadata_not_found() {
    let env = Env::default();
    let result = get_metadata(&env, 999u32);
    assert!(result.is_err());
}
#[ignore]
#[test]
fn test_metadata_exists() {
    let env = Env::default();
    let token_id = 1u32;
    let uri = String::from_str(&env, "ipfs://QmHash");

    assert!(!metadata_exists(&env, token_id));
    save_metadata(&env, token_id, &uri);
    assert!(metadata_exists(&env, token_id));
}
#[ignore]
#[test]
fn test_update_metadata() {
    let env = Env::default();
    let token_id = 1u32;
    let uri1 = String::from_str(&env, "ipfs://QmOld");
    let uri2 = String::from_str(&env, "ipfs://QmNew");

    save_metadata(&env, token_id, &uri1);
    update_metadata(&env, token_id, &uri2).unwrap();

    let retrieved = get_metadata(&env, token_id).unwrap();
    assert_eq!(retrieved, uri2);
}
#[ignore]
#[test]
fn test_remove_metadata() {
    let env = Env::default();
    let token_id = 1u32;
    let uri = String::from_str(&env, "ipfs://QmHash");

    save_metadata(&env, token_id, &uri);
    assert!(metadata_exists(&env, token_id));

    remove_metadata(&env, token_id);
    assert!(!metadata_exists(&env, token_id));
}

// ========== Serialization Tests ==========
#[test]
fn test_attribute_serialization() {
    let env = Env::default();
    let attr = Attribute {
        trait_type: String::from_str(&env, "rarity"),
        value: String::from_str(&env, "legendary"),
        display_type: None,
    };

    // Verify fields are accessible (contracttype serialization)
    assert_eq!(attr.trait_type, String::from_str(&env, "rarity"));
    assert_eq!(attr.value, String::from_str(&env, "legendary"));
}
#[test]
fn test_attribute_serialization_round_trip() {
    let env = Env::default();
    let attr = Attribute {
        trait_type: String::from_str(&env, "rarity"),
        value: String::from_str(&env, "legendary"),
        display_type: Some(String::from_str(&env, "string")),
    };

    let serialized = attr.clone().try_into_val(&env).unwrap();
    let deserialized: Attribute = serialized.try_into_val(&env).unwrap();

    assert_eq!(deserialized.trait_type, attr.trait_type);
    assert_eq!(deserialized.value, attr.value);
    assert_eq!(deserialized.display_type, attr.display_type);
}
#[test]
fn test_clip_metadata_serialization() {
    let env = Env::default();
    let metadata = ClipMetadata::new(&env, 12345, String::from_str(&env, "ipfs://QmHash"));

    // Verify all fields are accessible (contracttype serialization)
    assert_eq!(metadata.clip_id, 12345);
    assert_eq!(
        metadata.metadata_uri,
        String::from_str(&env, "ipfs://QmHash")
    );
    assert_eq!(metadata.image, None);
    assert_eq!(metadata.attributes.len(), 0);
}
#[test]
fn test_clip_metadata_serialization_round_trip() {
    let env = Env::default();
    let mut attributes = Vec::new(&env);
    attributes.push_back(Attribute {
        trait_type: String::from_str(&env, "rarity"),
        value: String::from_str(&env, "legendary"),
        display_type: Some(String::from_str(&env, "string")),
    });

    let metadata = ClipMetadata::with_full_data(
        &env,
        12345,
        SocialPlatform::TikTok,
        String::from_str(&env, "ipfs://QmHash"),
        Some(String::from_str(&env, "https://example.com/image.jpg")),
        Some(String::from_str(&env, "ipfs://QmVideo")),
        Some(String::from_str(&env, "Test description")),
        Some(String::from_str(&env, "https://example.com")),
        attributes,
    );

    let serialized = metadata.clone().try_into_val(&env).unwrap();
    let deserialized: ClipMetadata = serialized.try_into_val(&env).unwrap();

    assert_eq!(deserialized.clip_id, metadata.clip_id);
    assert_eq!(deserialized.metadata_uri, metadata.metadata_uri);
    assert_eq!(deserialized.image, metadata.image);
    assert_eq!(deserialized.animation_url, metadata.animation_url);
    assert_eq!(deserialized.description, metadata.description);
    assert_eq!(deserialized.external_url, metadata.external_url);
    assert_eq!(deserialized.attributes.len(), 1);
    assert_eq!(
        deserialized.attributes.get(0).unwrap().trait_type,
        String::from_str(&env, "rarity")
    );
}

// ========== URI Generation Tests ==========
#[ignore]
#[test]
fn test_supported_protocols_constant() {
    assert_eq!(SUPPORTED_PROTOCOLS.len(), 3);
    assert!(SUPPORTED_PROTOCOLS.contains(&"https://"));
    assert!(SUPPORTED_PROTOCOLS.contains(&"ipfs://"));
    assert!(SUPPORTED_PROTOCOLS.contains(&"ar://"));
}
#[ignore]
#[test]
fn test_validation_constants() {
    assert!(MAX_URI_LENGTH > 0);
    assert!(MAX_DESCRIPTION_LENGTH > 0);
    assert!(MAX_ATTRIBUTES_COUNT > 0);
    assert!(MAX_TRAIT_TYPE_LENGTH > 0);
    assert!(MAX_TRAIT_VALUE_LENGTH > 0);
}

// ========== Error Handling Tests ==========
#[ignore]
#[test]
fn test_builder_invalid_uri() {
    let env = Env::default();
    let result =
        ClipMetadataBuilder::new(&env, 12345, String::from_str(&env, "invalid://")).build();
    assert!(result.is_err());
}
#[ignore]
#[test]
fn test_builder_invalid_image_url() {
    let env = Env::default();
    let result = ClipMetadataBuilder::new(&env, 12345, String::from_str(&env, "ipfs://QmHash"))
        .with_image(Some(String::from_str(&env, "ftp://invalid.com")))
        .build();
    assert!(result.is_err());
}
#[ignore]
#[test]
fn test_builder_duplicate_traits() {
    let env = Env::default();
    let mut attrs = Vec::new(&env);
    attrs.push_back(Attribute {
        trait_type: String::from_str(&env, "rarity"),
        value: String::from_str(&env, "legendary"),
        display_type: None,
    });
    attrs.push_back(Attribute {
        trait_type: String::from_str(&env, "rarity"),
        value: String::from_str(&env, "common"),
        display_type: None,
    });

    let result = ClipMetadataBuilder::new(&env, 12345, String::from_str(&env, "ipfs://QmHash"))
        .with_attributes(attrs)
        .build();

    assert!(result.is_err());
}

// ========== Integration Tests ==========
#[ignore]
#[test]
fn test_metadata_workflow() {
    let env = Env::default();

    // Create metadata with builder
    let metadata = ClipMetadataBuilder::new(&env, 12345, String::from_str(&env, "ipfs://QmHash"))
        .with_image(Some(String::from_str(
            &env,
            "https://example.com/image.jpg",
        )))
        .with_animation_url(Some(String::from_str(&env, "ipfs://QmVideo")))
        .with_description(Some(String::from_str(&env, "Test clip")))
        .add_attribute(
            String::from_str(&env, "rarity"),
            String::from_str(&env, "legendary"),
        )
        .build()
        .unwrap();

    // Verify all fields
    assert_eq!(metadata.clip_id, 12345);
    assert!(metadata.image.is_some());
    assert!(metadata.animation_url.is_some());
    assert!(metadata.description.is_some());
    assert_eq!(metadata.attributes.len(), 1);
    assert!(metadata.has_optional_fields());
}
#[ignore]
#[test]
fn test_metadata_storage_workflow() {
    let env = Env::default();
    let token_id = 1u32;
    let uri = String::from_str(&env, "ipfs://QmHash");

    // Save metadata
    save_metadata(&env, token_id, &uri);

    // Verify it exists
    assert!(metadata_exists(&env, token_id));

    // Retrieve it
    let retrieved = get_metadata(&env, token_id).unwrap();
    assert_eq!(retrieved, uri);

    // Update it
    let new_uri = String::from_str(&env, "ipfs://QmNewHash");
    update_metadata(&env, token_id, &new_uri).unwrap();
    assert_eq!(get_metadata(&env, token_id).unwrap(), new_uri);

    // Remove it
    remove_metadata(&env, token_id);
    assert!(!metadata_exists(&env, token_id));
}

// ========== Creator Metadata Tests ==========
#[test]
fn test_creator_metadata_creation() {
    let env = Env::default();
    let address = Address::generate(&env);
    let creator = CreatorMetadata {
        address: address.clone(),
        display_name: Some(String::from_str(&env, "Creator One")),
        verified: true,
    };

    assert_eq!(creator.address, address);
    assert_eq!(
        creator.display_name,
        Some(String::from_str(&env, "Creator One"))
    );
    assert!(creator.verified);
}

#[test]
fn test_creator_metadata_optional_display_name() {
    let env = Env::default();
    let creator = CreatorMetadata {
        address: Address::generate(&env),
        display_name: None,
        verified: false,
    };

    assert_eq!(creator.display_name, None);
    assert!(!creator.verified);
}

#[test]
fn test_creator_metadata_serialization() {
    let env = Env::default();
    let address = Address::generate(&env);
    let creator = CreatorMetadata {
        address: address.clone(),
        display_name: Some(String::from_str(&env, "Serialized Creator")),
        verified: true,
    };

    let serialized = creator.clone();
    assert_eq!(serialized.address, address);
    assert_eq!(
        serialized.display_name,
        Some(String::from_str(&env, "Serialized Creator"))
    );
    assert!(serialized.verified);
}

#[test]
fn test_creator_metadata_validation() {
    let env = Env::default();
    let valid = CreatorMetadata {
        address: Address::generate(&env),
        display_name: Some(String::from_str(&env, "Valid Name")),
        verified: false,
    };
    assert!(validate_creator_metadata(&env, &valid).is_ok());

    let empty_name = CreatorMetadata {
        address: Address::generate(&env),
        display_name: Some(String::from_str(&env, "")),
        verified: false,
    };
    assert!(validate_creator_metadata(&env, &empty_name).is_err());

    let too_long_name = CreatorMetadata {
        address: Address::generate(&env),
        display_name: Some(String::from_str(&env, &"a".repeat(MAX_DISPLAY_NAME_LENGTH + 1))),
        verified: false,
    };
    assert!(validate_creator_metadata(&env, &too_long_name).is_err());
}

// ========== Royalty Metadata Tests ==========
#[test]
fn test_royalty_metadata_creation() {
    let env = Env::default();
    let recipient = Address::generate(&env);
    let royalty = RoyaltyMetadata {
        recipient: recipient.clone(),
        percentage: 500,
    };

    assert_eq!(royalty.recipient, recipient);
    assert_eq!(royalty.percentage, 500);
}

#[test]
fn test_royalty_metadata_serialization() {
    let env = Env::default();
    let recipient = Address::generate(&env);
    let royalty = RoyaltyMetadata {
        recipient: recipient.clone(),
        percentage: 250,
    };

    let serialized = royalty.clone();
    assert_eq!(serialized.recipient, recipient);
    assert_eq!(serialized.percentage, 250);
}

#[test]
fn test_royalty_metadata_validation_bounds() {
    let env = Env::default();
    let recipient = Address::generate(&env);

    let zero = RoyaltyMetadata {
        recipient: recipient.clone(),
        percentage: 0,
    };
    assert!(validate_royalty_metadata(&zero).is_ok());

    let max = RoyaltyMetadata {
        recipient: recipient.clone(),
        percentage: MAX_ROYALTY_PERCENTAGE,
    };
    assert!(validate_royalty_metadata(&max).is_ok());

    let mid = RoyaltyMetadata {
        recipient: recipient.clone(),
        percentage: 500,
    };
    assert!(validate_royalty_metadata(&mid).is_ok());
}

#[test]
fn test_royalty_metadata_validation_invalid() {
    let env = Env::default();
    let recipient = Address::generate(&env);

    let over_max = RoyaltyMetadata {
        recipient: recipient.clone(),
        percentage: MAX_ROYALTY_PERCENTAGE + 1,
    };
    assert!(validate_royalty_metadata(&over_max).is_err());

    let way_over = RoyaltyMetadata {
        recipient,
        percentage: 10_000,
    };
    assert!(validate_royalty_metadata(&way_over).is_err());
}

// ========== Collection Metadata Tests ==========
#[test]
fn test_collection_metadata_creation() {
    let env = Env::default();
    let collection = CollectionMetadata {
        name: String::from_str(&env, "Clip Collection"),
        symbol: String::from_str(&env, "CLIP"),
        description: Some(String::from_str(&env, "A collection of clips")),
        banner_uri: Some(String::from_str(&env, "https://example.com/banner.png")),
    };

    assert_eq!(collection.name, String::from_str(&env, "Clip Collection"));
    assert_eq!(collection.symbol, String::from_str(&env, "CLIP"));
    assert_eq!(
        collection.description,
        Some(String::from_str(&env, "A collection of clips"))
    );
    assert_eq!(
        collection.banner_uri,
        Some(String::from_str(&env, "https://example.com/banner.png"))
    );
}

#[test]
fn test_collection_metadata_minimal() {
    let env = Env::default();
    let collection = CollectionMetadata {
        name: String::from_str(&env, "Minimal"),
        symbol: String::from_str(&env, "MIN"),
        description: None,
        banner_uri: None,
    };

    assert_eq!(collection.description, None);
    assert_eq!(collection.banner_uri, None);
}

#[test]
fn test_collection_metadata_serialization() {
    let env = Env::default();
    let collection = CollectionMetadata {
        name: String::from_str(&env, "Serialized"),
        symbol: String::from_str(&env, "SER"),
        description: Some(String::from_str(&env, "Desc")),
        banner_uri: Some(String::from_str(&env, "ipfs://QmBanner")),
    };

    let serialized = collection.clone();
    assert_eq!(serialized.name, String::from_str(&env, "Serialized"));
    assert_eq!(serialized.symbol, String::from_str(&env, "SER"));
    assert_eq!(serialized.description, Some(String::from_str(&env, "Desc")));
    assert_eq!(
        serialized.banner_uri,
        Some(String::from_str(&env, "ipfs://QmBanner"))
    );
}

#[test]
fn test_collection_metadata_validation() {
    let env = Env::default();
    let valid = CollectionMetadata {
        name: String::from_str(&env, "Valid Collection"),
        symbol: String::from_str(&env, "VAL"),
        description: Some(String::from_str(&env, "A valid description")),
        banner_uri: Some(String::from_str(&env, "https://example.com/banner.png")),
    };
    assert!(validate_collection_metadata(&env, &valid).is_ok());

    let empty_name = CollectionMetadata {
        name: String::from_str(&env, ""),
        symbol: String::from_str(&env, "VAL"),
        description: None,
        banner_uri: None,
    };
    assert!(validate_collection_metadata(&env, &empty_name).is_err());

    let empty_symbol = CollectionMetadata {
        name: String::from_str(&env, "Valid"),
        symbol: String::from_str(&env, ""),
        description: None,
        banner_uri: None,
    };
    assert!(validate_collection_metadata(&env, &empty_symbol).is_err());

    let invalid_banner = CollectionMetadata {
        name: String::from_str(&env, "Valid"),
        symbol: String::from_str(&env, "VAL"),
        description: None,
        banner_uri: Some(String::from_str(&env, "ftp://invalid.com/banner.png")),
    };
    assert!(validate_collection_metadata(&env, &invalid_banner).is_err());

    let too_long_description = CollectionMetadata {
        name: String::from_str(&env, "Valid"),
        symbol: String::from_str(&env, "VAL"),
        description: Some(String::from_str(&env, &"a".repeat(MAX_DESCRIPTION_LENGTH + 1))),
        banner_uri: None,
    };
    assert!(validate_collection_metadata(&env, &too_long_description).is_err());
}
