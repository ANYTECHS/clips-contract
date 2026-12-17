#![cfg(test)]

use clips_nft::metadata::{ClipMetadata, MetadataAttribute};
use clips_nft::storage::StorageSerializer;

#[test]
fn test_clip_metadata_field_presence() {
    let metadata = ClipMetadata {
        name: String::from("ClipCash #1"),
        description: String::from("A ClipCash NFT"),
        image: String::from("ipfs://image"),
        external_url: Some(String::from("https://example.com")),
        attributes: vec![],
    };

    assert_eq!(metadata.name, "ClipCash #1");
    assert_eq!(metadata.description, "A ClipCash NFT");
    assert_eq!(metadata.image, "ipfs://image");
    assert_eq!(metadata.external_url, Some(String::from("https://example.com")));
    assert!(metadata.attributes.is_empty());
}

#[test]
fn test_clip_metadata_constructor() {
    let metadata = ClipMetadata::new(
        String::from("ClipCash #2"),
        String::from("Another ClipCash NFT"),
        String::from("ipfs://image2"),
    );

    assert_eq!(metadata.name, "ClipCash #2");
    assert_eq!(metadata.description, "Another ClipCash NFT");
    assert_eq!(metadata.image, "ipfs://image2");
    assert_eq!(metadata.external_url, None);
    assert!(metadata.attributes.is_empty());
}

#[test]
fn test_clip_metadata_optional_fields() {
    let mut metadata = ClipMetadata::new(
        String::from("ClipCash #3"),
        String::from("Description"),
        String::from("ipfs://image3"),
    );

    assert!(metadata.external_url.is_none());

    metadata.external_url = Some(String::from("https://example.com/3"));
    assert_eq!(metadata.external_url, Some(String::from("https://example.com/3")));

    metadata.external_url = None;
    assert!(metadata.external_url.is_none());
}

#[test]
fn test_metadata_attribute_handling() {
    let attribute = MetadataAttribute::new(
        String::from("trait_type"),
        String::from("value"),
        String::from("display_type"),
    );

    assert_eq!(attribute.trait_type, "trait_type");
    assert_eq!(attribute.value, "value");
    assert_eq!(attribute.display_type, "display_type");

    let mut metadata = ClipMetadata::new(
        String::from("ClipCash #4"),
        String::from("Description"),
        String::from("ipfs://image4"),
    );

    metadata.attributes.push(attribute.clone());
    assert_eq!(metadata.attributes.len(), 1);
    assert_eq!(metadata.attributes[0], attribute);
}

#[test]
fn test_clip_metadata_serialization_round_trip() {
    let mut metadata = ClipMetadata::new(
        String::from("ClipCash #5"),
        String::from("Serialized ClipCash NFT"),
        String::from("ipfs://image5"),
    );
    metadata.external_url = Some(String::from("https://example.com/5"));
    metadata.attributes.push(MetadataAttribute::new(
        String::from("rarity"),
        String::from("legendary"),
        String::from("string"),
    ));

    let serialized = StorageSerializer::serialize(&metadata);
    let deserialized: ClipMetadata = StorageSerializer::deserialize(&serialized);

    assert_eq!(deserialized, metadata);
    assert_eq!(deserialized.name, "ClipCash #5");
    assert_eq!(deserialized.description, "Serialized ClipCash NFT");
    assert_eq!(deserialized.image, "ipfs://image5");
    assert_eq!(deserialized.external_url, Some(String::from("https://example.com/5")));
    assert_eq!(deserialized.attributes.len(), 1);
    assert_eq!(deserialized.attributes[0].trait_type, "rarity");
    assert_eq!(deserialized.attributes[0].value, "legendary");
    assert_eq!(deserialized.attributes[0].display_type, "string");
}

#[test]
fn test_metadata_attribute_serialization_round_trip() {
    let attribute = MetadataAttribute::new(
        String::from("level"),
        String::from("42"),
        String::from("number"),
    );

    let serialized = StorageSerializer::serialize(&attribute);
    let deserialized: MetadataAttribute = StorageSerializer::deserialize(&serialized);

    assert_eq!(deserialized, attribute);
    assert_eq!(deserialized.trait_type, "level");
    assert_eq!(deserialized.value, "42");
    assert_eq!(deserialized.display_type, "number");
}