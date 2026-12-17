//! Metadata-specific error types.
//!
//! This module defines reusable error types for metadata operations,
//! providing clear and specific error messages for different failure scenarios.

use soroban_sdk::contracterror;

/// Metadata-related errors that can occur during validation, storage, and manipulation.
///
/// These errors cover common failure scenarios when working with NFT metadata:
/// - Invalid metadata structure or content
/// - URI validation failures
/// - Size limit violations
/// - Missing required fields
/// - Version incompatibilities
///
/// # Error Codes
///
/// Error codes start at 100 to avoid conflicts with contract-level errors.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum MetadataError {
    /// Metadata structure or content is invalid.
    ///
    /// This is a generic error for metadata validation failures that don't
    /// fall into more specific categories.
    InvalidMetadata = 100,

    /// URI is invalid or malformed.
    ///
    /// Returned when a metadata URI fails validation due to:
    /// - Empty URI
    /// - Unsupported protocol
    /// - Malformed URL structure
    InvalidURI = 101,

    /// Metadata size exceeds the maximum allowed limit.
    ///
    /// Returned when the serialized metadata exceeds the configured
    /// maximum size (default: 100 KB).
    MetadataTooLarge = 102,

    /// Required image field is missing.
    ///
    /// Returned when an image is required but not provided.
    /// This is typically used during metadata validation when
    /// image presence is mandatory.
    MissingImage = 103,

    /// Metadata version is not supported.
    ///
    /// Returned when attempting to process metadata with a version
    /// that the contract does not recognize or support.
    UnsupportedVersion = 104,

    /// Metadata was not found in storage.
    ///
    /// Returned when attempting to retrieve metadata for a token ID
    /// that has no associated metadata stored.
    MetadataNotFound = 105,

    /// Metadata already exists in storage.
    ///
    /// Returned when attempting to store metadata for a token ID
    /// that already has metadata associated with it.
    MetadataAlreadyExists = 106,

    /// Metadata field is invalid or malformed.
    ///
    /// Returned when a specific metadata field (such as name, description,
    /// or attributes) fails validation.
    InvalidField = 107,

    /// Metadata attribute is invalid.
    ///
    /// Returned when an attribute entry is malformed, such as a missing
    /// trait type or an invalid value representation.
    InvalidAttribute = 108,

    /// Metadata serialization or deserialization failed.
    ///
    /// Returned when metadata cannot be encoded or decoded, for example
    /// due to corrupt or incompatible stored data.
    SerializationError = 109,
    /// Creator metadata is invalid.
    ///
    /// Returned when creator information fails validation due to:
    /// - Missing or malformed creator address
    /// - Invalid display name
    InvalidCreator = 105,

    /// Royalty metadata is invalid.
    ///
    /// Returned when royalty information fails validation due to:
    /// - Missing or malformed royalty recipient address
    /// - Royalty percentage out of the valid range (0-10000 basis points)
    InvalidRoyalty = 106,

    /// Collection metadata is invalid.
    ///
    /// Returned when collection information fails validation due to:
    /// - Empty or oversized collection name
    /// - Invalid symbol
    /// - Invalid description or banner URI
    InvalidCollection = 107,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[ignore]
    #[test]
    fn test_error_codes_are_unique() {
        let errors = [
            MetadataError::InvalidMetadata as u32,
            MetadataError::InvalidURI as u32,
            MetadataError::MetadataTooLarge as u32,
            MetadataError::MissingImage as u32,
            MetadataError::UnsupportedVersion as u32,
            MetadataError::MetadataNotFound as u32,
            MetadataError::MetadataAlreadyExists as u32,
            MetadataError::InvalidField as u32,
            MetadataError::InvalidAttribute as u32,
            MetadataError::SerializationError as u32,
        ];

        assert_eq!(errors.len(), 10, "All error codes should be unique");
        for i in 0..errors.len() {
            for j in (i + 1)..errors.len() {
                assert_ne!(
                    errors[i], errors[j],
                    "Error codes at index {} and {} should be unique",
                    i, j
                );
            MetadataError::InvalidCreator as u32,
            MetadataError::InvalidRoyalty as u32,
            MetadataError::InvalidCollection as u32,
        ];

        assert_eq!(errors.len(), 8, "All error codes should be unique");
        for i in 0..errors.len() {
            for j in (i + 1)..errors.len() {
                assert_ne!(errors[i], errors[j]);
            }
        }
    }
    #[ignore]
    #[test]
    fn test_error_codes_start_at_100() {
        assert_eq!(MetadataError::InvalidMetadata as u32, 100);
        assert_eq!(MetadataError::InvalidURI as u32, 101);
        assert_eq!(MetadataError::MetadataTooLarge as u32, 102);
        assert_eq!(MetadataError::MissingImage as u32, 103);
        assert_eq!(MetadataError::UnsupportedVersion as u32, 104);
        assert_eq!(MetadataError::MetadataNotFound as u32, 105);
        assert_eq!(MetadataError::MetadataAlreadyExists as u32, 106);
        assert_eq!(MetadataError::InvalidField as u32, 107);
        assert_eq!(MetadataError::InvalidAttribute as u32, 108);
        assert_eq!(MetadataError::SerializationError as u32, 109);
        assert_eq!(MetadataError::InvalidCreator as u32, 105);
        assert_eq!(MetadataError::InvalidRoyalty as u32, 106);
        assert_eq!(MetadataError::InvalidCollection as u32, 107);
    }
    #[ignore]
    #[test]
    fn test_errors_are_cloneable() {
        let error1 = MetadataError::InvalidMetadata;
        let error2 = error1;
        assert_eq!(error1, error2);
    }
    #[ignore]
    #[test]
    fn test_errors_are_comparable() {
        assert_eq!(
            MetadataError::InvalidMetadata,
            MetadataError::InvalidMetadata
        );
        assert_ne!(MetadataError::InvalidMetadata, MetadataError::InvalidURI);
        assert!(MetadataError::InvalidURI < MetadataError::MetadataTooLarge);
        assert!(MetadataError::MetadataNotFound < MetadataError::SerializationError);
    }
    #[ignore]
    #[test]
    fn test_errors_are_copyable() {
        let error = MetadataError::MetadataNotFound;
        let copied = error;
        assert_eq!(error, copied);
        assert_eq!(copied as u32, 105);
    }
    #[ignore]
    #[test]
    fn test_errors_are_ordered() {
        let mut errors = [
            MetadataError::SerializationError,
            MetadataError::InvalidMetadata,
            MetadataError::MetadataNotFound,
        ];
        errors.sort();
        assert_eq!(errors[0], MetadataError::InvalidMetadata);
        assert_eq!(errors[1], MetadataError::MetadataNotFound);
        assert_eq!(errors[2], MetadataError::SerializationError);
    }
}
