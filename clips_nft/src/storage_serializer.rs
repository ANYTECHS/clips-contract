//! Storage serializer (Task 4).
//!
//! Provides typed encode/decode wrappers around Soroban's XDR-based
//! serialization (`to_xdr` / `from_xdr`) for the contract's core structs.
//! Using these helpers ensures a single, consistent serialization path and
//! makes future format migrations easier to audit.

use soroban_sdk::{
    xdr::{FromXdr, ToXdr},
    Bytes, Env,
};

use crate::types::{Attribute, ClipMetadata, Error, Royalty, TokenData};

// ─── Generic helpers ─────────────────────────────────────────────────────────

/// Serialize any contract struct implementing [`ToXdr`] to raw XDR bytes.
pub fn serialize<T: ToXdr>(env: &Env, value: &T) -> Bytes {
    value.to_xdr(env)
}

/// Deserialize any contract struct implementing [`FromXdr`] from raw XDR bytes.
///
/// # Errors
/// Returns [`Error::InvalidConfig`] when the bytes cannot be decoded.
pub fn deserialize<T: FromXdr>(env: &Env, bytes: &Bytes) -> Result<T, Error> {
    T::from_xdr(env, bytes).map_err(|_| Error::InvalidConfig)
}

// ─── TokenData ───────────────────────────────────────────────────────────────

/// Serialize [`TokenData`] to raw XDR bytes.
pub fn serialize_token_data(env: &Env, data: &TokenData) -> Bytes {
    data.to_xdr(env)
}

/// Deserialize [`TokenData`] from raw XDR bytes.
///
/// # Errors
/// Returns [`Error::TokenNotFound`] when the bytes cannot be decoded.
pub fn deserialize_token_data(env: &Env, bytes: &Bytes) -> Result<TokenData, Error> {
    TokenData::from_xdr(env, bytes).map_err(|_| Error::InvalidConfig)
}

// ─── Royalty ─────────────────────────────────────────────────────────────────

/// Serialize a [`Royalty`] struct to raw XDR bytes.
pub fn serialize_royalty(env: &Env, royalty: &Royalty) -> Bytes {
    royalty.to_xdr(env)
}

/// Deserialize a [`Royalty`] struct from raw XDR bytes.
///
/// # Errors
/// Returns [`Error::TokenNotFound`] when the bytes cannot be decoded.
pub fn deserialize_royalty(env: &Env, bytes: &Bytes) -> Result<Royalty, Error> {
    Royalty::from_xdr(env, bytes).map_err(|_| Error::InvalidConfig)
}

// ─── ClipMetadata ────────────────────────────────────────────────────────────

/// Serialize a [`ClipMetadata`] struct to raw XDR bytes.
pub fn serialize_clip_metadata(env: &Env, metadata: &ClipMetadata) -> Bytes {
    metadata.to_xdr(env)
}

/// Deserialize a [`ClipMetadata`] struct from raw XDR bytes.
///
/// # Errors
/// Returns [`Error::InvalidConfig`] when the bytes cannot be decoded.
pub fn deserialize_clip_metadata(env: &Env, bytes: &Bytes) -> Result<ClipMetadata, Error> {
    ClipMetadata::from_xdr(env, bytes).map_err(|_| Error::InvalidConfig)
}

// ─── Attribute ───────────────────────────────────────────────────────────────

/// Serialize an [`Attribute`] struct to raw XDR bytes.
pub fn serialize_attribute(env: &Env, attribute: &Attribute) -> Bytes {
    attribute.to_xdr(env)
}

/// Deserialize an [`Attribute`] struct from raw XDR bytes.
///
/// # Errors
/// Returns [`Error::InvalidConfig`] when the bytes cannot be decoded.
pub fn deserialize_attribute(env: &Env, bytes: &Bytes) -> Result<Attribute, Error> {
    Attribute::from_xdr(env, bytes).map_err(|_| Error::InvalidConfig)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{Royalty, RoyaltyRecipient, TokenData};
    use soroban_sdk::{testutils::Address as _, Address, Env};
    #[test]
    fn test_token_data_round_trip() {
        let env = Env::default();
        let owner = Address::generate(&env);
        let original = TokenData { owner, clip_id: 42 };
        let bytes = serialize_token_data(&env, &original);
        let decoded = deserialize_token_data(&env, &bytes).expect("decode failed");
        assert_eq!(decoded.clip_id, original.clip_id);
        assert_eq!(decoded.owner, original.owner);
    }
    #[test]
    fn test_royalty_round_trip() {
        let env = Env::default();
        let recipient = Address::generate(&env);
        let original = Royalty {
            recipients: soroban_sdk::vec![
                &env,
                RoyaltyRecipient {
                    recipient: recipient.clone(),
                    basis_points: 500
                }
            ],
            asset_address: None,
        };
        let bytes = serialize_royalty(&env, &original);
        let decoded = deserialize_royalty(&env, &bytes).expect("decode failed");
        assert_eq!(decoded.recipients.get(0).unwrap().basis_points, 500);
        assert_eq!(decoded.recipients.get(0).unwrap().recipient, recipient);
        assert!(decoded.asset_address.is_none());
    }
    #[test]
    fn test_royalty_round_trip_with_asset() {
        let env = Env::default();
        let recipient = Address::generate(&env);
        let asset = Address::generate(&env);
        let original = Royalty {
            recipients: soroban_sdk::vec![
                &env,
                RoyaltyRecipient {
                    recipient: recipient.clone(),
                    basis_points: 1_000
                }
            ],
            asset_address: Some(asset.clone()),
        };
        let bytes = serialize_royalty(&env, &original);
        let decoded = deserialize_royalty(&env, &bytes).expect("decode failed");
        assert_eq!(decoded.recipients.get(0).unwrap().basis_points, 1_000);
        assert_eq!(decoded.asset_address, Some(asset));
    }
    #[test]
    fn test_deserialize_token_data_invalid_bytes() {
        let env = Env::default();
        let bad = Bytes::from_slice(&env, &[0xde, 0xad, 0xbe, 0xef]);
        assert!(matches!(
            deserialize_token_data(&env, &bad),
            Err(Error::TokenNotFound)
        ));
    }
    #[test]
    fn test_deserialize_royalty_invalid_bytes() {
        let env = Env::default();
        let bad = Bytes::from_slice(&env, &[0xff, 0x00]);
        assert_eq!(deserialize_royalty(&env, &bad), Err(Error::TokenNotFound));
    }

    #[test]
    fn test_generic_serialize_round_trip() {
        let env = Env::default();
        let owner = Address::generate(&env);
        let original = TokenData { owner, clip_id: 7 };
        let bytes = serialize(&env, &original);
        let decoded: TokenData = deserialize(&env, &bytes).expect("decode failed");
        assert_eq!(decoded.clip_id, original.clip_id);
        assert_eq!(decoded.owner, original.owner);
    }

    #[test]
    fn test_generic_deserialize_invalid_bytes() {
        let env = Env::default();
        let bad = Bytes::from_slice(&env, &[0x01, 0x02, 0x03]);
        let result: Result<TokenData, Error> = deserialize(&env, &bad);
        assert_eq!(result, Err(Error::InvalidConfig));
    }

    #[test]
    fn test_clip_metadata_round_trip() {
        let env = Env::default();
        let original = ClipMetadata {
            title: soroban_sdk::String::from_str(&env, "Clip Title"),
            description: soroban_sdk::String::from_str(&env, "A clip description"),
            clip_id: 99,
            creator: Address::generate(&env),
            attributes: soroban_sdk::vec![
                &env,
                Attribute {
                    trait_type: soroban_sdk::String::from_str(&env, "Rarity"),
                    value: soroban_sdk::String::from_str(&env, "Legendary"),
                    display_type: soroban_sdk::String::from_str(&env, "string"),
                }
            ],
        };
        let bytes = serialize_clip_metadata(&env, &original);
        let decoded = deserialize_clip_metadata(&env, &bytes).expect("decode failed");
        assert_eq!(decoded.title, original.title);
        assert_eq!(decoded.description, original.description);
        assert_eq!(decoded.clip_id, original.clip_id);
        assert_eq!(decoded.creator, original.creator);
        assert_eq!(decoded.attributes.len(), 1);
        assert_eq!(
            decoded.attributes.get(0).unwrap().trait_type,
            original.attributes.get(0).unwrap().trait_type
        );
    }

    #[test]
    fn test_attribute_round_trip() {
        let env = Env::default();
        let original = Attribute {
            trait_type: soroban_sdk::String::from_str(&env, "Color"),
            value: soroban_sdk::String::from_str(&env, "Blue"),
            display_type: soroban_sdk::String::from_str(&env, "string"),
        };
        let bytes = serialize_attribute(&env, &original);
        let decoded = deserialize_attribute(&env, &bytes).expect("decode failed");
        assert_eq!(decoded.trait_type, original.trait_type);
        assert_eq!(decoded.value, original.value);
        assert_eq!(decoded.display_type, original.display_type);
    }

    #[test]
    fn test_deserialize_clip_metadata_invalid_bytes() {
        let env = Env::default();
        let bad = Bytes::from_slice(&env, &[0xde, 0xad]);
        assert_eq!(
            deserialize_clip_metadata(&env, &bad),
            Err(Error::InvalidConfig)
        );
    }

    #[test]
    fn test_deserialize_attribute_invalid_bytes() {
        let env = Env::default();
        let bad = Bytes::from_slice(&env, &[0x00, 0xff]);
        assert_eq!(deserialize_attribute(&env, &bad), Err(Error::InvalidConfig));
    }
}
