use soroban_sdk::{contracttype, Address, BytesN, String};

use crate::storage_constants::{
    KEY_PREFIX_ADMIN, KEY_PREFIX_APPROVAL, KEY_PREFIX_BLACKLIST, KEY_PREFIX_CLIP,
    KEY_PREFIX_COLLECTION, KEY_PREFIX_CREATOR, KEY_PREFIX_FROZEN, KEY_PREFIX_LISTING,
    KEY_PREFIX_METADATA, KEY_PREFIX_NONCE, KEY_PREFIX_OFFER, KEY_PREFIX_OWNER, KEY_PREFIX_ROYALTY,
    KEY_PREFIX_SALE_HISTORY, KEY_PREFIX_SIGNATURE, KEY_PREFIX_TOKEN, KEY_PREFIX_WALLET,
};

/// All persistent/instance storage keys for the contract.
///
/// Compact enum variants keep key sizes minimal on-chain.
/// Centralizes all storage keys used throughout the contract to prevent duplicate keys.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StorageKey {
    // ── instance ───────────────────────────────────────────
    /// Global contract administrator/owner address.
    Admin,
    /// Auto-increment counter for the next token ID.
    NextTokenId,
    /// Monotonically increasing batch identifier bumped on every batch mint.
    NextBatchId,
    /// Total number of active tokens in circulation.
    TotalSupply,
    /// Pause state of the contract (boolean flag).
    Paused,
    /// Authorized backend signature public key (Ed25519 32-byte array).
    Signer,
    /// Global contract configuration parameters (fees, limits, cool downs).
    Config,
    /// List of supported payment currencies.
    SupportedCurrencies,
    /// Contract platform fee configuration.
    PlatformFee,
    /// Marketplace transaction fee configuration (separate from royalty fees).
    MarketplaceFee,
    /// Recipient address for platform fees.
    PlatformRecipient,
    /// Default royalty basis points (applied when no per-token override is set).
    DefaultRoyaltyBps,
    /// Configurable maximum royalty basis points ceiling.
    MaximumRoyaltyBps,
    /// Total platform revenue accumulated (in smallest unit).
    PlatformRevenue,
    /// Configurable maximum allowed size in bytes for a metadata URI.
    MaxMetadataSize,
    /// Configurable maximum number of NFTs that can be minted in a single transaction.
    MaxBatchMintSize,
    /// Global metadata schema version used for migrations.
    MetadataVersion,
    /// Total count of tokens minted across all time (independent counter).
    TokenCounter,
    /// Persisted contract version record (version + upgrade timestamp).
    ContractVersion,
    /// Human-readable name of the collection (e.g. "ClipCash Clips").
    Name,
    /// Ticker symbol of the collection (e.g. "CLIP").
    Symbol,
    /// Structured collection-level metadata blob.
    CollectionMetadata,
    /// Marketplace listing counter.
    ListingCounter,
    /// Global marketplace configuration.
    MarketplaceConfig,

    // ── persistent ─────────────────────────────────────────
    /// Marketplace listing keyed by listing ID (prefix: `KEY_PREFIX_LISTING`).
    Listings(u32),
    /// Marketplace offers keyed by listing ID (prefix: `KEY_PREFIX_OFFER`).
    Offers(u32),
    /// Sale history keyed by token ID (prefix: `KEY_PREFIX_SALE_HISTORY`).
    SaleHistory(u32),
    /// Owner + clip_id data for a token (prefix: `KEY_PREFIX_TOKEN`).
    Token(u32),
    /// Canonical metadata URI linked to a token (prefix: `KEY_PREFIX_METADATA`).
    Metadata(u32),
    /// Royalty configurations for a token (prefix: `KEY_PREFIX_ROYALTY`).
    Royalty(u32),
    /// Per-NFT royalty record keyed by token ID (prefix: `KEY_PREFIX_ROYALTY`).
    /// Distinct from `Royalty(u32)` so per-token royalty info can be stored
    /// independently of the legacy royalty configuration entry.
    NftRoyalty(u32),
    /// Maps clip_id to token_id to prevent double-minting (prefix: `KEY_PREFIX_CLIP`).
    ClipIdMinted(u32),
    /// Reverse mapping: clip_id to token_id (prefix: `KEY_PREFIX_CLIP`).
    ClipIdToToken(u32),
    /// Blacklisted status for an address (prefix: `KEY_PREFIX_BLACKLIST`).
    Blacklisted(Address),
    /// Single-token approval: address approved to transfer token_id (prefix: `KEY_PREFIX_APPROVAL`).
    Approval(u32),
    /// Operator approval mapping: (owner, operator) to approval status.
    OperatorApproval(Address, Address),
    /// Total supply count of a specific collection (prefix: `KEY_PREFIX_COLLECTION`).
    CollectionSupply(u32),
    /// Maps token_id to clip_id (reverse mapping of ClipIdMinted).
    TokenClipId(u32),
    /// Existence marker for clip_id (boolean flag).
    ClipMinted(u32),
    /// AI-generated virality score for a token.
    ViralityScore(u32),
    /// Originating social platform indicator for a token.
    SocialPlatform(u32),
    /// Original video source identifier.
    VideoSourceId(u32),
    /// Original video source web URL.
    VideoSourceUrl(u32),
    /// Uniqueness check index mapping metadata URI string to token ID.
    MetadataIndex(String),
    /// Approved minter address (single minter role).
    ApprovedMinter(Address),
    /// Ordered list of token IDs owned by a wallet address (prefix: `KEY_PREFIX_WALLET`).
    WalletTokens(Address),
    /// Original creator address for a token (prefix: `KEY_PREFIX_CREATOR`).
    Creator(u32),
    /// Soulbound / frozen status of a token (marks it non-transferable; prefix: `KEY_PREFIX_FROZEN`).
    FrozenToken(u32),
    /// Historical logs of royalty payments for a token.
    RoyaltyHistory(u32),
    /// Historical logs of royalty payments received by a recipient address.
    RoyaltyPaymentHistory(Address),
    /// Global counter for royalty payments recorded.
    RoyaltyPaymentCounter,
    /// Direct address of the royalty recipient.
    RoyaltyRecipient(u32),
    /// Dedicated royalty recipient address record (prefix: `KEY_PREFIX_ROYALTY`).
    RoyaltyRecipientAddress(u32),
    /// Metadata URI stored separately from the core token record.
    TokenUri(u32),
    /// Structured details about a clip (clip title, description, etc.).
    ClipInfo(u32),
    /// Timestamps for metadata updates (creation + last update epoch seconds).
    MetadataTimestamps(u32),
    /// Flag indicating that the per-token metadata has been updated at least once.
    MetadataUpdated(u32),
    /// Marks a backend signature hash as consumed to prevent replay (prefix: `KEY_PREFIX_SIGNATURE`).
    UsedSignature(BytesN<32>),
    /// Address transaction nonce for signature replay prevention (prefix: `KEY_PREFIX_NONCE`).
    Nonce(Address),
    /// Media thumbnail URI associated with a minted NFT.
    ThumbnailUri(u32),
    /// Media preview video URI associated with a minted NFT.
    PreviewVideoUri(u32),
    /// Legacy thumbnail key alias.
    Thumbnail(u32),
    /// Legacy preview key alias.
    PreviewUri(u32),
    /// Per-token royalty percentage in basis points.
    RoyaltyPercentage(u32),
    /// Portfolio index of creator's tokens (prefix: `KEY_PREFIX_CREATOR`).
    CreatorTokens(Address),
    /// Portfolio index of owner's tokens (prefix: `KEY_PREFIX_OWNER`).
    OwnerTokens(Address),
    /// Collection ID linked to a token (prefix: `KEY_PREFIX_COLLECTION`).
    TokenCollection(u32),
    /// Registered status of a collection (prefix: `KEY_PREFIX_COLLECTION`).
    CollectionRegistered(u32),
    /// List of tokens belonging to a collection (prefix: `KEY_PREFIX_COLLECTION`).
    CollectionMembers(u32),
    /// Registered metadata record presence key (URI -> boolean; prefix: `KEY_PREFIX_METADATA`).
    MetadataRecord(String),
    /// Direct token owner address record (prefix: `KEY_PREFIX_OWNER`).
    TokenOwner(u32),
    /// Administrator accounts status (prefix: `KEY_PREFIX_ADMIN`).
    Administrator(Address),
    /// Treasury wallet address responsible for receiving platform fees.
    TreasuryWallet,
}

/// Returns the centralized key-prefix literal associated with a `StorageKey` variant.
///
/// This keeps prefix strings in a single place (`storage_constants`) while the
/// `StorageKey` enum remains the canonical on-chain key definition.
pub fn key_prefix_for(key: &StorageKey) -> Option<&'static str> {
    match key {
        StorageKey::Listings(_) => Some(KEY_PREFIX_LISTING),
        StorageKey::Offers(_) => Some(KEY_PREFIX_OFFER),
        StorageKey::SaleHistory(_) => Some(KEY_PREFIX_SALE_HISTORY),
        StorageKey::Token(_) | StorageKey::TokenUri(_) => Some(KEY_PREFIX_TOKEN),
        StorageKey::Metadata(_)
        | StorageKey::MetadataIndex(_)
        | StorageKey::MetadataRecord(_)
        | StorageKey::MetadataTimestamps(_)
        | StorageKey::MetadataUpdated(_) => Some(KEY_PREFIX_METADATA),
        StorageKey::Royalty(_)
        | StorageKey::NftRoyalty(_)
        | StorageKey::RoyaltyHistory(_)
        | StorageKey::RoyaltyPaymentHistory(_)
        | StorageKey::RoyaltyPaymentCounter
        | StorageKey::RoyaltyRecipient(_)
        | StorageKey::RoyaltyRecipientAddress(_)
        | StorageKey::RoyaltyPercentage(_) => Some(KEY_PREFIX_ROYALTY),
        StorageKey::ClipIdMinted(_)
        | StorageKey::ClipIdToToken(_)
        | StorageKey::ClipMinted(_)
        | StorageKey::TokenClipId(_) => Some(KEY_PREFIX_CLIP),
        StorageKey::Blacklisted(_) => Some(KEY_PREFIX_BLACKLIST),
        StorageKey::Approval(_) | StorageKey::OperatorApproval(_, _) => Some(KEY_PREFIX_APPROVAL),
        StorageKey::CollectionSupply(_)
        | StorageKey::TokenCollection(_)
        | StorageKey::CollectionRegistered(_)
        | StorageKey::CollectionMembers(_) => Some(KEY_PREFIX_COLLECTION),
        StorageKey::WalletTokens(_) => Some(KEY_PREFIX_WALLET),
        StorageKey::Creator(_) | StorageKey::CreatorTokens(_) => Some(KEY_PREFIX_CREATOR),
        StorageKey::FrozenToken(_) => Some(KEY_PREFIX_FROZEN),
        StorageKey::UsedSignature(_) => Some(KEY_PREFIX_SIGNATURE),
        StorageKey::Nonce(_) => Some(KEY_PREFIX_NONCE),
        StorageKey::TokenOwner(_) | StorageKey::OwnerTokens(_) => Some(KEY_PREFIX_OWNER),
        StorageKey::Administrator(_) => Some(KEY_PREFIX_ADMIN),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env, IntoVal, Val};

    #[test]
    fn test_storage_key_variants_are_unique() {
        let env = Env::default();
        let addr = Address::generate(&env);
        let other = Address::generate(&env);
        let bytes = BytesN::from_array(&env, &[7u8; 32]);
        let s = String::from_str(&env, "sample");

        let keys: Vec<StorageKey> = vec![
            StorageKey::Admin,
            StorageKey::NextTokenId,
            StorageKey::NextBatchId,
            StorageKey::TotalSupply,
            StorageKey::Paused,
            StorageKey::Signer,
            StorageKey::Config,
            StorageKey::SupportedCurrencies,
            StorageKey::PlatformFee,
            StorageKey::PlatformRecipient,
            StorageKey::DefaultRoyaltyBps,
            StorageKey::PlatformRevenue,
            StorageKey::MaxMetadataSize,
            StorageKey::MetadataVersion,
            StorageKey::TokenCounter,
            StorageKey::ContractVersion,
            StorageKey::Name,
            StorageKey::Symbol,
            StorageKey::CollectionMetadata,
            StorageKey::ListingCounter,
            StorageKey::MarketplaceConfig,
            StorageKey::TreasuryWallet,
            StorageKey::Listings(1),
            StorageKey::Offers(1),
            StorageKey::SaleHistory(1),
            StorageKey::Token(1),
            StorageKey::Metadata(1),
            StorageKey::Royalty(1),
            StorageKey::ClipIdMinted(1),
            StorageKey::Blacklisted(addr.clone()),
            StorageKey::Approval(1),
            StorageKey::OperatorApproval(addr.clone(), other.clone()),
            StorageKey::CollectionSupply(1),
            StorageKey::TokenClipId(1),
            StorageKey::ClipMinted(1),
            StorageKey::ViralityScore(1),
            StorageKey::SocialPlatform(1),
            StorageKey::VideoSourceId(1),
            StorageKey::VideoSourceUrl(1),
            StorageKey::MetadataIndex(s.clone()),
            StorageKey::ApprovedMinter(addr.clone()),
            StorageKey::WalletTokens(addr.clone()),
            StorageKey::Creator(1),
            StorageKey::FrozenToken(1),
            StorageKey::RoyaltyHistory(1),
            StorageKey::RoyaltyRecipient(1),
            StorageKey::TokenUri(1),
            StorageKey::ClipInfo(1),
            StorageKey::MetadataTimestamps(1),
            StorageKey::MetadataUpdated(1),
            StorageKey::UsedSignature(bytes),
            StorageKey::Nonce(addr.clone()),
            StorageKey::ThumbnailUri(1),
            StorageKey::PreviewVideoUri(1),
            StorageKey::Thumbnail(1),
            StorageKey::PreviewUri(1),
            StorageKey::RoyaltyPercentage(1),
            StorageKey::CreatorTokens(addr.clone()),
            StorageKey::OwnerTokens(addr.clone()),
            StorageKey::TokenCollection(1),
            StorageKey::CollectionRegistered(1),
            StorageKey::CollectionMembers(1),
            StorageKey::MetadataRecord(s),
            StorageKey::TokenOwner(1),
            StorageKey::Administrator(addr),
        ];

        let mut serialized: Vec<Val> = Vec::new();
        for key in keys.iter() {
            let val: Val = key.clone().into_val(&env);
            assert!(
                !serialized.contains(&val),
                "duplicate storage key detected: {:?}",
                key
            );
            serialized.push(val);
        }
    }

    #[test]
    fn test_key_prefix_for_expected_prefixes() {
        assert_eq!(key_prefix_for(&StorageKey::TreasuryWallet), None);
        assert_eq!(key_prefix_for(&StorageKey::TokenOwner(1)), Some(KEY_PREFIX_OWNER));
        assert_eq!(key_prefix_for(&StorageKey::OwnerTokens(Address::generate(&Env::default()))), Some(KEY_PREFIX_OWNER));
        assert_eq!(key_prefix_for(&StorageKey::Config), None);
        assert_eq!(key_prefix_for(&StorageKey::Admin), None);
    }
}
