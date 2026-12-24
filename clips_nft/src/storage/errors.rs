//! Storage-specific error definitions — resolves issues #534 and #1560.
//!
//! Provides the canonical error type for storage layer operations.
//! Separating storage errors from contract-level errors allows callers to
//! distinguish infrastructure failures from business-logic rejections.

use soroban_sdk::contracterror;

/// Canonical errors that may arise from storage read / write operations.
///
/// These are distinct from the top-level [`crate::types::Error`] variants, which
/// represent contract-level business-logic failures. All storage-layer code
/// should return [`StorageError`] so callers can reliably distinguish
/// infrastructure failures from business-logic rejections.
///
/// Numeric codes are stable and must not be renumbered.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum StorageError {
    /// Requested key does not exist in storage.
    StorageNotFound = 1,
    /// A write would conflict with an existing entry (e.g. duplicate key).
    StorageConflict = 2,
    /// The storage key is malformed or uses an unexpected variant.
    InvalidStorageKey = 3,
    /// An attempt was made to insert a record that already exists.
    DuplicateRecord = 4,
    /// A supplied value failed validation (e.g. malformed URI or address).
    InvalidValue = 5,
}

impl StorageError {
    /// Returns the stable numeric code for this error.
    pub const fn code(self) -> u32 {
        self as u32
    }

    /// Convenience constructor for [`StorageError::StorageNotFound`].
    pub const fn not_found() -> Self {
        Self::StorageNotFound
    }

    /// Convenience constructor for [`StorageError::StorageConflict`].
    pub const fn conflict() -> Self {
        Self::StorageConflict
    }

    /// Convenience constructor for [`StorageError::InvalidStorageKey`].
    pub const fn invalid_key() -> Self {
        Self::InvalidStorageKey
    }

    /// Convenience constructor for [`StorageError::DuplicateRecord`].
    pub const fn duplicate_record() -> Self {
        Self::DuplicateRecord
    }

    /// Convenience constructor for [`StorageError::InvalidValue`].
    pub const fn invalid_value() -> Self {
        Self::InvalidValue
    }
}