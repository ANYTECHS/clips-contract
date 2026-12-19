//! Clip metadata types (issue #1461).
//!
//! This module provides the primary `ClipMetadata` struct that represents
//! metadata associated with every ClipCash NFT.

use soroban_sdk::{contracttype, String, Vec};

use crate::metadata::types::Attribute;

/// Serialization support for `ClipMetadata`.
///
/// `ClipMetadata` derives `#[contracttype]`, which wires it into Soroban's
/// contract storage serializer (`soroban_sdk::xdr::ScVal` conversion via the
/// generated `TryFromVal`/`IntoVal` implementations). This module-level
/// re-export documents that the struct is storage-serializable and can be
/// persisted directly in contract storage keys.
pub type ClipMetadataSerialized = ClipMetadata;

/// Primary metadata structure for ClipCash NFTs.
///
/// This struct stores all metadata associated with every ClipCash NFT token,
/// providing a comprehensive representation that follows OpenSea metadata
/// conventions.
///
/// # Fields
///
/// ## Required fields
/// - `clip_id`: Unique identifier for the video clip (unique in collection)
/// - `metadata_uri`: Primary URI pointing to the metadata JSON
///   (e.g. `ipfs://...`, `ar://...`, `https://...`)
/// - `created_at`: Ledger timestamp recording when the metadata was created
///
/// ## Optional media fields
/// - `image`: Optional image preview URL (thumbnail or poster frame)
/// - `thumbnail`: Optional thumbnail metadata (URL + MIME type + dimensions)
///
/// ## Optional descriptive fields
/// - `title`: Optional human-readable title of the clip
/// - `description`: Optional human-readable description of the clip
/// - `creator`: Optional creator wallet address
/// - `animation_url`: Optional URL to the animation/video content
/// - `external_url`: Optional external link for more information
///
/// ## Attributes
/// - `attributes`: Collection of trait/attribute pairs for filtering and display
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClipMetadata {
    /// Unique identifier for the video clip.
    pub clip_id: u32,
    /// Primary metadata URI (IPFS, Arweave, or HTTPS).
    pub metadata_uri: String,
    /// Creation timestamp (ledger time).
    pub created_at: u64,

    /// Optional human-readable title of the clip.
    pub title: Option<String>,
    /// Optional creator wallet address.
    pub creator: Option<soroban_sdk::Address>,

    /// Optional image preview URL.
    pub image: Option<String>,
    /// Optional thumbnail metadata URL.
    pub thumbnail: Option<String>,

    /// Optional animation/video content URL.
    pub animation_url: Option<String>,

    /// Optional human-readable description of the clip.
    pub description: Option<String>,

    /// Optional external URL for additional information.
    pub external_url: Option<String>,

    /// Array of attributes/traits.
    pub attributes: Vec<Attribute>,
}

impl ClipMetadata {
    /// Creates a new `ClipMetadata` instance with only the required fields.
    ///
    /// All optional fields are initialized to `None` (and `attributes` to an
    /// empty vector).
    pub fn new(env: &soroban_sdk::Env, clip_id: u32, metadata_uri: String) -> Self {
        Self {
            clip_id,
            metadata_uri,
            created_at: env.ledger().timestamp(),
            title: None,
            creator: None,
            image: None,
            thumbnail: None,
            animation_url: None,
            description: None,
            external_url: None,
            attributes: Vec::new(env),
        }
    }

    /// Creates a `ClipMetadata` instance with the full field set.
    pub fn with_full_data(
        clip_id: u32,
        metadata_uri: String,
        image: Option<String>,
        animation_url: Option<String>,
        description: Option<String>,
        external_url: Option<String>,
        attributes: Vec<Attribute>,
    ) -> Self {
        Self {
            clip_id,
            metadata_uri,
            created_at: 0,
            title: None,
            creator: None,
            image,
            thumbnail: None,
            animation_url,
            description,
            external_url,
            attributes,
        }
    }

    /// Creates a `ClipMetadata` instance with every field explicitly provided.
    #[allow(clippy::too_many_arguments)]
    pub fn with_all_fields(
        clip_id: u32,
        metadata_uri: String,
        image: Option<String>,
        thumbnail: Option<String>,
        animation_url: Option<String>,
        description: Option<String>,
        external_url: Option<String>,
        attributes: Vec<Attribute>,
    ) -> Self {
        Self {
            clip_id,
            metadata_uri,
            created_at: 0,
            title: None,
            creator: None,
            image,
            thumbnail,
            animation_url,
            description,
            external_url,
            attributes,
        }
    }

    /// Sets the optional thumbnail metadata URL and returns the updated struct.
    pub fn set_thumbnail(mut self, thumbnail: Option<String>) -> Self {
        self.thumbnail = thumbnail;
        self
    }

    /// Sets the optional image preview URL and returns the updated struct.
    pub fn set_image(mut self, image: Option<String>) -> Self {
        self.image = image;
        self
    }

    /// Sets the optional clip title and returns the updated struct.
    pub fn set_title(mut self, title: Option<String>) -> Self {
        self.title = title;
        self
    }

    /// Sets the optional creator address and returns the updated struct.
    pub fn set_creator(mut self, creator: Option<soroban_sdk::Address>) -> Self {
        self.creator = creator;
        self
    }

    /// Sets the creation timestamp and returns the updated struct.
    pub fn set_created_at(mut self, created_at: u64) -> Self {
        self.created_at = created_at;
        self
    }

    /// Returns true if any optional fields are populated.
    pub fn has_optional_fields(&self) -> bool {
        self.image.is_some()
            || self.thumbnail.is_some()
            || self.animation_url.is_some()
            || self.description.is_some()
            || self.external_url.is_some()
            || !self.attributes.is_empty()
    }

    /// Returns the number of attributes associated with this metadata.
    pub fn attribute_count(&self) -> u32 {
        self.attributes.len()
    }
}

// ─── Issue #1461 coverage ────────────────────────────────────────────────────

#[cfg(test)]
mod issue_1461_tests {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Address, Env, String};

    #[test]
    fn struct_includes_required_metadata_fields() {
        let env = Env::default();
        let creator = Address::generate(&env);
        let metadata = ClipMetadata::new(&env, 1, String::from_str(&env, "ipfs://QmClip"))
            .set_title(Some(String::from_str(&env, "My Clip")))
            .set_creator(Some(creator.clone()))
            .set_created_at(1_700_000_000);

        assert_eq!(metadata.clip_id, 1);
        assert_eq!(metadata.title, Some(String::from_str(&env, "My Clip")));
        assert_eq!(metadata.creator, Some(creator));
        assert_eq!(metadata.created_at, 1_700_000_000);
        assert_eq!(
            metadata.metadata_uri,
            String::from_str(&env, "ipfs://QmClip")
        );
        assert!(metadata.description.is_none());
        assert!(metadata.thumbnail.is_none());
    }

    #[test]
    fn new_sets_created_at_from_ledger() {
        let env = Env::default();
        let metadata = ClipMetadata::new(&env, 2, String::from_str(&env, "ipfs://QmOther"));
        assert_eq!(metadata.created_at, env.ledger().timestamp());
    }
}
