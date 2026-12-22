use soroban_sdk::{contracterror, contracttype, Address, BytesN, String, Vec};

pub type TokenId = u32;
pub type ListingId = u32;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TokenData {
    pub owner: Address,
    pub clip_id: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Royalty {
    pub recipients: Vec<RoyaltyRecipient>,
    pub asset_address: Option<Address>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoyaltyRecipient {
    pub recipient: Address,
    pub basis_points: u32,
}

/// Result returned after a successful royalty payment.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoyaltyPaymentResult {
    pub total_royalty: i128,
    pub platform_fee: i128,
    pub payments: Vec<RoyaltyPayment>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoyaltyInfo {
    pub receiver: Address,
    pub royalty_amount: i128,
    pub asset_address: Option<Address>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoyaltyPayment {
    pub token_id: TokenId,
    pub recipient: Address,
    pub amount: i128,
    pub timestamp: u64,
}

/// Minimal contract-wide config stored by the storage sub-module.
#[contracttype]
#[derive(Clone)]
pub struct Config {
    pub admin: Address,
    pub max_royalty_bps: u32,
    pub mint_cooldown_secs: u64,
    pub platform_fee_bps: u32,
}

#[contracttype]
#[derive(Clone)]
pub struct MintEvent {
    pub to: Address,
    pub clip_id: u32,
    pub token_id: TokenId,
    pub metadata_uri: String,
}

/// Rich event emitted immediately after a successful NFT mint.
///
/// Carries every field an indexer, wallet, or marketplace needs to track
/// a newly created ClipCash NFT without any additional storage reads.
///
/// # Fields
/// - `token_id`     — On-chain token identifier assigned during this mint.
/// - `clip_id`      — Off-chain video-clip identifier linked to the token.
/// - `creator`      — Address of the clip creator (may differ from owner on
///                    secondary mints or gifted tokens).
/// - `owner`        — Address that received ownership of the token.
/// - `metadata_uri` — URI pointing to the token's metadata JSON.
/// - `timestamp`    — Ledger timestamp (seconds since Unix epoch) at mint time.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NFTMintedEvent {
    /// Newly assigned on-chain token ID.
    pub token_id: TokenId,
    /// Off-chain clip identifier (unique per collection).
    pub clip_id: u32,
    /// Address of the original clip creator.
    pub creator: Address,
    /// Address of the initial token owner.
    pub owner: Address,
    /// Metadata URI stored for this token (IPFS, Arweave, or HTTPS).
    pub metadata_uri: String,
    /// Ledger timestamp in seconds since the Unix epoch.
    pub timestamp: u64,
}

#[contracttype]
#[derive(Clone)]
pub struct BurnEvent {
    pub owner: Address,
    pub token_id: TokenId,
}

/// Rich event emitted when an NFT is permanently burned (issue #916).
///
/// Carries every field indexers and explorers need to record a burn
/// without additional storage reads.
///
/// # Fields
/// - `token_id`       — On-chain token identifier that was burned.
/// - `previous_owner` — Address that owned the token before it was burned.
/// - `caller`         — Address that initiated the burn call.
/// - `timestamp`      — Ledger timestamp (seconds since Unix epoch) at burn time.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NFTBurnedEvent {
    /// On-chain token ID that was permanently destroyed.
    pub token_id: TokenId,
    /// Address that owned the token immediately before the burn.
    pub previous_owner: Address,
    /// Address of the caller that triggered the burn.
    pub caller: Address,
    /// Ledger timestamp in seconds since the Unix epoch.
    pub timestamp: u64,
}

/// Event emitted when NFT metadata is updated (Issue #563, #961).
///
/// Includes the token ID, previous metadata reference, new metadata reference,
/// updater address and timestamp so off-chain indexers can track every metadata change.
///
/// # Fields (issue #961 acceptance)
/// - `token_id`     — On-chain token identifier whose metadata changed.
/// - `previous_uri` — Previous metadata reference (URI) before the update.
/// - `new_uri`      — New metadata reference (URI) after the update.
/// - `updater`      — Address that performed the update.
/// - `timestamp`    — Ledger timestamp (seconds since Unix epoch) at update time.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MetadataUpdatedEvent {
    pub token_id: TokenId,
    pub previous_uri: String,
    pub new_uri: String,
    pub updater: Address,
    pub timestamp: u64,
}

#[contracttype]
#[derive(Clone)]
pub struct TransferEvent {
    pub from: Address,
    pub to: Address,
    pub token_id: TokenId,
}

/// Rich event emitted whenever NFT ownership changes (issue #915).
///
/// Carries every field indexers, wallets, and marketplaces need to track
/// an ownership transfer without additional storage reads.
///
/// # Fields
/// - `token_id`        — On-chain token identifier that changed hands.
/// - `previous_owner`  — Address that owned the token before the transfer.
/// - `new_owner`       — Address that received ownership.
/// - `timestamp`       — Ledger timestamp (seconds since Unix epoch) at transfer time.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NFTTransferredEvent {
    /// On-chain token ID whose ownership changed.
    pub token_id: TokenId,
    /// Address that owned the token before the transfer.
    pub previous_owner: Address,
    /// Address that received the token.
    pub new_owner: Address,
    /// Ledger timestamp in seconds since the Unix epoch.
    pub timestamp: u64,
}

#[contracttype]
#[derive(Clone)]
pub struct RoyaltyPaidEvent {
    pub token_id: TokenId,
    pub payer: Address,
    pub receiver: Address,
    pub amount: i128,
    pub asset_address: Option<Address>,
    /// Reference linking this royalty payment to the originating sale
    /// (e.g. listing id or offer id) — issue #928 acceptance criteria.
    pub sale_reference: String,
    pub timestamp: u64,
}

/// Event emitted when royalty information is successfully assigned during minting (issue #695).
///
/// Carries every field an indexer needs to track royalty configuration at
/// mint time, without requiring additional storage reads.
///
/// # Fields
/// - `token_id`     — On-chain token identifier the royalty is assigned to.
/// - `recipient`    — Address that will receive royalty payments.
/// - `basis_points` — Royalty percentage in basis points (100 bps = 1 %).
/// - `timestamp`    — Ledger timestamp (seconds since Unix epoch) when assigned.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoyaltyAssignedEvent {
    /// On-chain token ID the royalty is assigned to.
    pub token_id: TokenId,
    /// Address that will receive royalty payments on secondary sales.
    pub recipient: Address,
    /// Royalty percentage in basis points (0–10 000).
    pub basis_points: u32,
    /// Ledger timestamp in seconds since the Unix epoch.
    pub timestamp: u64,
}

/// Event emitted when a token's royalty configuration is permanently frozen.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoyaltyFrozenEvent {
    pub token_id: TokenId,
    pub caller: Address,
    pub timestamp: u64,
}

/// Event emitted when an NFT is frozen.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NFTFrozenEvent {
    pub token_id: TokenId,
    pub caller: Address,
    pub reason: Option<String>,
    pub timestamp: u64,
}

/// Event emitted when an NFT is unfrozen.
/// Event emitted when an NFT's frozen state is removed.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NFTUnfrozenEvent {
    pub token_id: TokenId,
    pub caller: Address,
    pub timestamp: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoyaltyPaymentsDisabledEvent {
    pub disabled: bool,
    pub caller: Address,
    pub timestamp: u64,
}

/// Event emitted when royalty configuration is updated for an existing token.
///
/// Carries every field an indexer needs to track royalty changes post-mint,
/// without requiring additional storage reads.
///
/// # Fields
/// - `token_id`     — On-chain token identifier the royalty is updated for.
/// - `recipients`   — Updated list of royalty recipients.
/// - `asset_address` — Asset used for royalty payments.
/// - `timestamp`    — Ledger timestamp (seconds since Unix epoch) when updated.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoyaltyUpdatedEvent {
    /// On-chain token ID the royalty is updated for.
    pub token_id: TokenId,
    /// Updated list of royalty recipients.
    pub recipients: Vec<RoyaltyRecipient>,
    /// Asset used for royalty payments.
    pub asset_address: Option<Address>,
    /// Ledger timestamp in seconds since the Unix epoch.
    pub timestamp: u64,
}

/// Event emitted when a token or operator approval is granted.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ApprovalGrantedEvent {
    /// Owner who granted the approval.
    pub owner: Address,
    /// Account receiving the approval.
    pub approved: Address,
    /// Token covered by a single-token approval, or all owner tokens.
    pub scope: ApprovalScope,
    /// Ledger timestamp in seconds since the Unix epoch.
    pub timestamp: u64,
}

/// Event emitted when a creator is assigned to a newly minted NFT.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CreatorAssignedEvent {
    pub token_id: TokenId,
    pub creator: Address,
    pub clip_id: u32,
    pub timestamp: u64,
}

/// Event emitted after the contract has been successfully initialized.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractInitializedEvent {
    pub owner: Address,
    pub timestamp: u64,
    pub version: u32,
}

/// Status of a mint transaction returned to callers.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TransactionStatus {
    Success,
    Failed,
}

/// Status of a marketplace listing.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ListingStatus {
    /// Listing is active and can be bought.
    Active,
    /// NFT has been sold.
    Sold,
    /// Listing was cancelled by the seller.
    Cancelled,
    /// Listing has expired.
    Expired,
}

/// Standardized response returned after a successful NFT mint.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MintSuccessResponse {
    pub token_id: TokenId,
    pub owner: Address,
    pub metadata_uri: String,
    pub clip_id: u32,
    pub mint_timestamp: u64,
    pub status: TransactionStatus,
}

/// Standardized response returned after a successful NFT transfer.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransferResult {
    pub token_id: TokenId,
    pub previous_owner: Address,
    pub new_owner: Address,
    pub transfer_timestamp: u64,
    pub status: TransactionStatus,
}

/// Represents a marketplace listing for an NFT.
///
/// # Fields
/// - `token_id`      — On-chain token identifier being listed.
/// - `seller`        — Address of the seller.
/// - `price`         — Listing price in the asset's smallest unit.
/// - `asset_address` — Payment token address.
/// - `status`        — Current listing status.
/// - `created_at`    — Ledger timestamp (seconds since Unix epoch) when listed.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Listing {
    /// On-chain token identifier being listed.
    pub token_id: TokenId,
    /// Address of the seller.
    pub seller: Address,
    /// Listing price in the asset's smallest unit.
    pub price: i128,
    /// Payment token address.
    pub asset_address: Address,
    /// Current listing status.
    pub status: ListingStatus,
    /// Ledger timestamp in seconds since the Unix epoch when listed.
    pub created_at: u64,
}

/// Event emitted when an NFT is listed in the marketplace (issue #873).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NftListedEvent {
    pub listing_id: ListingId,
    pub token_id: TokenId,
    pub seller: Address,
    pub price: i128,
    pub asset: Address,
    pub timestamp: u64,
}

/// Event emitted when an active NFT listing is cancelled (issue #874).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ListingCancelledEvent {
    pub listing_id: ListingId,
    pub token_id: TokenId,
    pub seller: Address,
    pub timestamp: u64,
}

pub use crate::purchase_request::PurchaseRequest;

/// Type alias used for batch identifiers — monotonically increasing counter
/// assigned to every invocation of `execute_batch_mint`.  Batch IDs are
/// never re-used even across failed batches.
pub type BatchId = u64;

/// Event emitted once after a fully successful batch mint operation (issue #697).
///
/// Summarises the outcome of an `execute_batch_mint` call into a single,
/// indexed event so off-chain systems can track batch completions without
/// scanning individual per-token mint events.
///
/// # Fields
/// - `batch_id`      — Monotonically increasing identifier for the batch.
/// - `minted_count`  — Number of NFTs successfully created in this batch.
/// - `recipient`     — Address that received ownership of all minted tokens.
/// - `timestamp`     — Ledger timestamp (seconds since Unix epoch) when the
///                     batch completed.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BatchMintCompletedEvent {
    /// Monotonically increasing identifier assigned to this batch.
    pub batch_id: BatchId,
    /// Number of NFTs minted in this batch.
    pub minted_count: u32,
    /// Address that received ownership of all minted tokens.
    pub recipient: Address,
    /// Ledger timestamp in seconds since the Unix epoch.
    pub timestamp: u64,
}

/// Reusable response object returned after every batch mint operation.
///
/// Aggregates the outcome of a `BatchMintRequest` into a single struct with
/// enough information for off-chain indexers and clients to reconcile state
/// without re-scanning storage.
///
/// # Fields (per acceptance criteria)
/// * `batch_id`          — monotonically increasing identifier for this invocation
/// * `minted_token_ids`  — on-chain token IDs of every successfully minted NFT
/// * `success_count`     — number of NFTs created (matches `minted_token_ids.len()`)
/// * `failure_count`     — number of NFTs that failed (0 on atomic-all-or-nothing
///                         current implementation; reserved for future partial modes)
/// * `processed_at`      — ledger timestamp when the batch completed
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BatchMintResponse {
    pub batch_id: BatchId,
    pub minted_token_ids: Vec<TokenId>,
    pub success_count: u32,
    pub failure_count: u32,
    pub processed_at: u64,
}

#[contracttype]
pub enum DataKey {
    Admin,
    PendingOwner,
    /// Contract owner recorded during initialization (issue #1467).
    ContractOwner,
    NextTokenId,
    /// Auto-increment counter for the next marketplace listing ID.
    NextListingId,
    /// Monotonically increasing batch identifier bumped on every
    /// `execute_batch_mint` invocation (even failed ones).
    NextBatchId,
    TotalSupply,
    Paused,
    Signer,
    Token(TokenId),
    Metadata(TokenId),
    Royalty(TokenId),
    /// Maps clip_id → token_id; also used as existence marker for a minted clip.
    ClipIdMinted(u32),
    PlatformFee,
    /// Marketplace transaction fee in basis points, stored separately from royalty fees.
    MarketplaceFee,
    /// Treasury wallet that receives platform fees.
    PlatformRecipient,
    DefaultRoyaltyBps,
    Config,
    SupportedCurrencies,
    CollectionInfo,
    TokenOwner(TokenId),
    TokenCounter,
    Treasury,
    Blacklisted(Address),
    /// Blocked clip ID (blacklisted clip storage, issue #1176).
    BlacklistedClip(u32),
    /// Single-token approval: address approved to transfer token_id.
    Approval(TokenId),
    /// Operator approval: (owner, operator) → approved.
    OperatorApproval(Address, Address),
    CollectionSupply(u32),
    /// Maps token_id → clip_id (reverse of ClipIdMinted).
    TokenClipId(TokenId),
    /// Existence marker for the minted-clip index (bool).
    ClipMinted(u32),
    /// AI-generated virality score for a token (issue #552).
    ViralityScore(u32),
    /// Originating social platform for a token (issue #553).
    SocialPlatform(u32),
    /// Original video source ID for a token (issue #554).
    VideoSourceId(u32),
    /// Original video source URL for a token (issue #554).
    VideoSourceUrl(u32),
    /// Maps metadata URI to token ID to prevent duplicate metadata.
    MetadataIndex(String),
    /// Approved minter address (single minter role).
    ApprovedMinter(Address),

    // ── Per-wallet index ──────────────────────────────────────────────────────
    /// Ordered list of token IDs owned by a wallet address.
    WalletTokens(Address),

    // ── Per-token auxiliary records ───────────────────────────────────────────
    /// Original creator address for a token.
    Creator(TokenId),
    /// Marks a token as non-transferable (soulbound / frozen).
    FrozenToken(TokenId),
    /// Marks a token as permanently destroyed.
    BurnedToken(TokenId),
    /// Historical royalty payment log for a token.
    RoyaltyHistory(TokenId),
    /// Standalone royalty recipient address (lightweight alternative to full Royalty struct).
    RoyaltyRecipient(TokenId),
    /// Metadata URI stored separately from the core token record.
    TokenUri(TokenId),
    /// Structured clip info metadata (clip title, description, etc.).
    ClipInfo(TokenId),
    /// Metadata refresh timestamps (creation + last update epoch seconds).
    MetadataTimestamps(TokenId),
    /// Flag indicating that the per-token metadata has been updated at least once.
    MetadataUpdated(TokenId),

    // ── Collection-level records ──────────────────────────────────────────────
    /// Human-readable collection name (e.g. "ClipCash Clips").
    Name,
    /// Collection ticker symbol (e.g. "CLIP").
    Symbol,
    /// Structured collection-level metadata blob.
    CollectionMetadata,

    // ── Contract-level bookkeeping ────────────────────────────────────────────
    /// Persisted contract version record (version + upgrade timestamp).
    ContractVersion,
    /// Semantic version string for the deployed contract.
    ContractSemanticVersion,
    /// Per-event-type emission counter used for analytics.
    EventCounter(u32),
    /// Configurable maximum allowed size in bytes for a metadata URI.
    MaxMetadataSize,
    /// Global metadata schema version; bumped on schema migrations.
    MetadataVersion,
    /// Accumulated platform revenue (in the smallest asset unit).
    PlatformRevenue,
    /// Marks a backend signature hash as consumed to prevent replay.
    UsedSignature(BytesN<32>),
    /// Per-address nonce counter for signature replay prevention.
    Nonce(Address),

    // ── Minting fields (issues #665, #668, #669, #672) ────────────────────────
    /// Thumbnail image URI associated with a minted NFT (issue #668).
    ThumbnailUri(TokenId),
    /// Preview video URI associated with a minted NFT (issue #669).
    PreviewVideoUri(TokenId),
    /// Legacy thumbnail URI key alias.
    Thumbnail(TokenId),
    /// Legacy preview URI key alias.
    PreviewUri(TokenId),

    // ── Minting storage tasks (issues #673–#676) ───────────────────────────────
    /// Per-token royalty percentage in basis points (issue #673).
    RoyaltyPercentage(TokenId),
    /// Permanently frozen royalty configuration marker.
    RoyaltyFrozen(TokenId),
    /// Contract-wide emergency royalty payment disable flag.
    RoyaltyPaymentsDisabled,
    /// Portfolio index of tokens created by a creator (issue #674).
    CreatorTokens(Address),
    /// Per-creator royalty configuration (maps creator address → `RoyaltyConfig`).
    CreatorRoyalty(Address),
    /// Portfolio index of tokens owned by an address (issue #675).
    OwnerTokens(Address),
    /// Collection a token is associated with (issue #676).
    TokenCollection(TokenId),
    /// Existence marker for a registered collection (issue #676).
    CollectionRegistered(u32),
    /// Membership list of tokens in a collection (issue #676).
    CollectionMembers(u32),

    // ── Minting royalty / metadata tasks (issues #666, #667, #670, #671) ───────
    /// Registered metadata record existence marker keyed by URI (issue #666).
    MetadataRecord(String),

    /// Persistent storage key for checking multiple administrators (issue #494).
    Administrator(Address),
    /// Replay protection identifier for processed royalty payments.
    UsedPayment(BytesN<32>),
    /// Cumulative royalty earnings generated by a token.
    RoyaltyEarnings(TokenId),
    /// Cumulative royalty earnings accrued by a creator / recipient address.
    CreatorEarnings(Address),

    /// Active marketplace listing for a token.
    ActiveListing(TokenId),

    // ── Royalty recipient index (issue #785) ──────────────────────────────────
    /// Ordered list of token IDs whose royalty is assigned to this recipient.
    RecipientTokens(Address),

    // ── Marketplace listings ──────────────────────────────────────────────────
    /// Active listing for a token (issue: marketplace listing struct).
    Listing(TokenId),
    // ── Configurable maximum royalty (issue #782) ─────────────────────────────
    /// Contract-wide configurable maximum royalty limit in basis points.
    MaximumRoyaltyBps,

    // ── Per-token royalty configuration storage (issue #783) ──────────────────
    /// Maps token ID to its royalty configuration (recipient + basis points).
    NftRoyaltyConfig(TokenId),
    // ── Marketplace (issues #843, #847, #851, #862) ──────────────────────────
    /// Open buy offer for a token.
    Offer(TokenId),
    /// Index of all token IDs that currently have an open offer (#886).
    OfferIndex,

    // ── Creator authorization (issue #1249) ───────────────────────────────────
    /// Explicitly authorized delegate account for creator-specific operations
    /// on a given token. Set by the creator or an admin; cleared on revocation.
    CreatorAuthorized(TokenId),
}

// ── Administrative / lifecycle events (issues #931–#934) ─────────────────────

/// Event emitted whenever an administrator pauses the contract (issue #933).
///
/// # Fields
/// - `admin`     — Administrator that performed the pause.
/// - `reason`    — Optional free-text reason recorded with the pause.
/// - `timestamp` — Ledger timestamp (seconds since Unix epoch).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractPausedEvent {
    /// Administrator that performed the pause.
    pub admin: Address,
    /// Optional free-text reason recorded with the pause.
    pub reason: Option<String>,
    /// Ledger timestamp in seconds since the Unix epoch.
    pub timestamp: u64,
}

/// Event emitted whenever a paused contract is resumed (issue #934, #1372).
///
/// Carries the administrator that lifted the pause and the ledger timestamp
/// so off-chain indexers can track contract lifecycle transitions without
/// additional storage reads.
///
/// # Fields
/// - `admin`     — Administrator that lifted the pause.
/// - `timestamp` — Ledger timestamp (seconds since Unix epoch).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractUnpausedEvent {
    /// Administrator that lifted the pause.
    pub admin: Address,
    /// Ledger timestamp in seconds since the Unix epoch.
    pub timestamp: u64,
}

/// Contract setting covered by [`ConfigUpdatedEvent`] (issue #932).
///
/// One variant per configurable value so indexers can filter on the setting
/// that changed without parsing a free-text field.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConfigField {
    /// Marketplace platform fee, in basis points.
    PlatformFee,
    /// Marketplace transaction fee, in basis points (separate from royalty fees).
    MarketplaceFee,
    /// Contract-wide maximum royalty, in basis points.
    MaxRoyalty,
    /// Legacy generic batch-size field.
    BatchSize,
    /// Payment asset accepted by the contract.
    SupportedAsset,
    /// Minimum interval between mints by the same account, in seconds.
    MintCooldown,
    /// Administrator address recorded in [`Config`].
    Admin,
    /// Any other contract limit (collection size, metadata size, …).
    ContractLimit,
    /// Contract-wide default royalty, in basis points.
    DefaultRoyalty,
    /// Maximum number of tokens accepted by a single batch mint.
    BatchMintSize,
    /// Maximum number of tokens accepted by a single batch transfer.
    BatchTransferSize,
    /// Pause flag recorded in the configuration snapshot.
    Paused,
    /// Maximum number of NFTs in a collection.
    MaxCollectionSize,
    /// Contract version.
    ContractVersion,
    /// Maximum metadata size in bytes.
    MaxMetadataSize,
    /// Base URI used to construct token metadata URLs.
    MetadataBaseUri,
    /// Maximum number of tokens accepted by a single batch transfer.
    MaxBatchTransferSize,
    /// Contract configuration schema version.
    Version,
}

/// Previous or new value carried by [`ConfigUpdatedEvent`] (issue #932).
///
/// Configuration values are a mix of numbers, addresses, strings, and booleans,
/// so all shapes share one event rather than one event type per setting.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConfigValue {
    /// The setting was previously unset, or is being cleared.
    Unset,
    /// A numeric setting (basis points, sizes, durations).
    Number(u64),
    /// An address setting (admin, supported asset).
    Address(Address),
    /// A boolean setting.
    Boolean(bool),
    /// A string setting (metadata base URI).
    String(String),
    /// A boolean setting (paused flag).
    Bool(bool),
}

/// Event emitted whenever a contract configuration value is modified (issue #932).
///
/// Carries both the previous and the new value so an indexer can reconstruct
/// the full configuration history without replaying storage.
///
/// # Fields
/// - `field`          — Setting that changed.
/// - `previous_value` — Value before the update.
/// - `new_value`      — Value after the update.
/// - `admin`          — Account that performed the update.
/// - `timestamp`      — Ledger timestamp (seconds since Unix epoch).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConfigUpdatedEvent {
    /// Setting that changed.
    pub field: ConfigField,
    /// Value before the update.
    pub previous_value: ConfigValue,
    /// Value after the update.
    pub new_value: ConfigValue,
    /// Account that performed the update.
    pub admin: Address,
    /// Ledger timestamp in seconds since the Unix epoch.
    pub timestamp: u64,
}

/// Scope of a revoked approval (issue #931).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ApprovalScope {
    /// Single-token approval, as granted by `approve`.
    Token(TokenId),
    /// Operator approval covering every token owned by `owner`, as granted by
    /// `set_approval_for_all`.
    AllTokens,
}

/// Event emitted whenever an NFT approval or operator permission is revoked
/// (issue #931).
///
/// # Fields
/// - `owner`     — Token owner whose approval was revoked.
/// - `approved`  — Account that lost the approval.
/// - `scope`     — Token ID for a single-token approval, or `AllTokens` for an
///                 operator approval.
/// - `timestamp` — Ledger timestamp (seconds since Unix epoch).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ApprovalRevokedEvent {
    /// Token owner whose approval was revoked.
    pub owner: Address,
    /// Account that lost the approval.
    pub approved: Address,
    /// Token ID, or `AllTokens` for an operator approval.
    pub scope: ApprovalScope,
    /// Ledger timestamp in seconds since the Unix epoch.
    pub timestamp: u64,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
    ContractPaused = 4,
    NotPaused = 5,
    TokenNotFound = 230,
    ClipAlreadyMinted = 7,
    SignerNotSet = 8,
    InvalidSignature = 9,
    InvalidBasisPoints = 10,
    /// Fee value is outside the allowed range.
    InvalidFee = 11,
    InvalidAddress = 12,
    InvalidURI = 13,
    InvalidLimit = 14,
    UnauthorizedConfigurationUpdate = 15,
    DuplicateCurrency = 16,
    CurrencyNotFound = 17,
    /// Config values are out of range or structurally invalid.
    InvalidConfig = 18,
    /// Sale price must be positive.
    InvalidSalePrice = 19,
    /// Royalty amount calculation overflowed.
    RoyaltyOverflow = 20,
    /// Royalty basis points exceed the allowed maximum (10 000 = 100 %).
    RoyaltyTooHigh = 21,
    /// Mint cooldown period has not elapsed since the last mint.
    MintCooldown = 22,
    /// Storage record failed deserialization or integrity checks.
    CorruptedStorage = 23,
    /// A storage key is structurally invalid.
    InvalidStorageKey = 24,
    /// A storage conflict was detected (e.g. duplicate key in different namespace).
    StorageConflict = 25,
    /// Expected storage entry is missing.
    StorageNotFound = 26,
    /// Stored data could not be decoded into the expected type.
    MalformedData = 27,
    /// A URL or URI is malformed.
    MalformedUrl = 28,
    /// Record already exists where uniqueness is required.
    DuplicateRecord = 29,
    /// A URL protocol is not supported (e.g. non-IPFS/Arweave URI).
    UnsupportedProtocol = 30,
    /// Metadata title field is empty.
    EmptyTitle = 31,
    /// Metadata description field is empty.
    EmptyDescription = 32,
    /// Metadata image field is empty or invalid.
    InvalidImage = 33,
    /// Creator address is empty or missing.
    EmptyCreator = 34,
    /// Metadata has already been updated and cannot be updated again.
    MetadataAlreadyUpdated = 35,
    /// Metadata URI exceeds the configured maximum size limit.
    MetadataSizeTooLarge = 36,
    /// URI is invalid (alias for InvalidURI; used by some URI-validation modules).
    InvalidUri = 37,
    /// The referenced collection has not been registered (issue #676).
    CollectionNotFound = 40,
    /// Royalty recipient is not a valid Stellar wallet address (issue #671).
    InvalidRecipient = 41,
    /// Referenced metadata record does not exist (issue #666).
    MetadataNotFound = 42,
    /// Caller is not an approved minter.
    UnauthorizedMinter = 43,
    /// Duplicate metadata URI detected.
    DuplicateMetadata = 44,
    /// Duplicate entry in wallet token index.
    DuplicateWalletEntry = 45,
    /// Ed25519 signature has already been used (replay protection).
    SignatureAlreadyUsed = 46,
    /// Number of mint requests in batch exceeds the configured limit.
    BatchLimitExceeded = 47,

    SupplyOverflow = 48,
    /// Total transaction deductions (royalty + platform fee) exceed 100% of sale price.
    TotalDeductionsExceedSalePrice = 49,
    /// The royalty payment asset is not supported by the contract.
    UnsupportedAsset = 50,
    /// Sender and recipient must be different wallets for a transfer.
    SelfTransferNotAllowed = 51,
    /// The specified payment ID has already been processed (replay protection).
    PaymentAlreadyProcessed = 52,
    /// Number of transfer requests in batch exceeds the configured limit.
    BatchTransferLimitExceeded = 53,
    /// Royalty configuration is frozen and cannot be modified.
    RoyaltyFrozen = 54,

    /// The token already has an active marketplace listing.
    DuplicateListing = 55,
    /// No active marketplace listing exists for the token.
    ListingNotFound = 56,
    /// Listing has already been sold and cannot be purchased again (#883).
    ListingAlreadySold = 57,
    /// Offer has expired and is no longer valid (#886).
    OfferExpired = 58,
    /// Listing is not in Active status and cannot be cancelled (#866).
    ListingNotActive = 59,
    /// Listing price exceeds the maximum allowed value (#865).
    PriceOverflow = 60,
    /// Royalty payments are globally disabled by the contract admin.
    RoyaltyPaymentsDisabled = 61,
    /// Listing has expired and is no longer purchasable (#871, #883).
    ListingExpired = 62,
    /// Payment asset does not match the asset required by the listing (#871).
    PaymentAssetMismatch = 63,
    /// Payment amount does not match the listing price (#883).
    IncorrectPaymentAmount = 64,
    /// An active offer already exists for the token (#885).
    OfferAlreadyExists = 65,
    /// Token ID is structurally invalid (e.g. the reserved sentinel value 0).
    InvalidTokenId = 66,
    /// Legacy alias used by pause-aware modules.
    Paused = 67,
    /// Metadata updates are disabled for the token.
    MetadataUpdateNotAllowed = 68,
    /// The token has already been burned.
    AlreadyBurned = 69,
    /// The token is already frozen.
    AlreadyFrozen = 70,
    /// The token is not frozen, so it cannot be unfrozen.
    AlreadyUnfrozen = 71,
    /// The requested lifecycle transition is not valid.
    InvalidLifecycleTransition = 72,
    /// The caller is not authorized to transfer the token.
    UnauthorizedTransfer = 73,
    /// The caller is not an approved operator.
    OperatorNotApproved = 74,
    /// The requested approval does not exist.
    ApprovalNotFound = 75,
    /// An approval already exists for the same token and operator.
    ApprovalAlreadyExists = 76,
    /// The token cannot be transferred in its current state.
    InvalidTransferState = 77,
    /// The token has no owner record.
    MissingOwner = 78,
    /// The supplied ownership information is inconsistent.
    InvalidOwnershipState = 79,
    /// The token is not active.
    InactiveToken = 80,
    /// A batch contains no transfer requests.
    EmptyBatch = 81,
    /// A batch contains more requests than the configured limit.
    BatchTooLarge = 82,
    /// A batch request is malformed.
    InvalidBatchRequest = 83,
    /// A token appears more than once in a batch.
    DuplicateToken = 84,
    /// A batch contains an invalid recipient.
    InvalidBatchRecipient = 85,
    /// A transfer in a batch could not be completed.
    BatchTransferFailed = 86,
    /// Reentrant call detected.
    ReentrantCall = 87,
    /// Buyer does not have sufficient balance to complete the purchase.
    InsufficientBalance = 88,
    /// Collection name is empty or exceeds the configured maximum length.
    InvalidCollectionName = 89,
    /// Collection symbol is empty or exceeds the configured maximum length.
    InvalidCollectionSymbol = 90,
}

#[allow(non_upper_case_globals)]
impl Error {
    pub const AlreadyMinted: Self = Self::ClipAlreadyMinted;
    pub const Reentrant: Self = Self::ReentrantCall;
    pub const TokenAlreadyBurned: Self = Self::AlreadyBurned;
    pub const TokenAlreadyFrozen: Self = Self::AlreadyFrozen;
    pub const TokenAlreadyUnfrozen: Self = Self::AlreadyUnfrozen;
    pub const InvalidLifecycle: Self = Self::InvalidLifecycleTransition;
    pub const UnauthorizedOperator: Self = Self::OperatorNotApproved;
    pub const MissingApproval: Self = Self::ApprovalNotFound;
    pub const DuplicateApproval: Self = Self::ApprovalAlreadyExists;
    pub const BurnedToken: Self = Self::AlreadyBurned;
    pub const FrozenToken: Self = Self::InvalidTransferState;
    pub const TokenInactive: Self = Self::InactiveToken;
    pub const InvalidBatch: Self = Self::InvalidBatchRequest;
    pub const EmptyTransferBatch: Self = Self::EmptyBatch;
    pub const BatchTransferTooLarge: Self = Self::BatchTooLarge;
    pub const DuplicateTransferToken: Self = Self::DuplicateToken;
    pub const TransferFailed: Self = Self::BatchTransferFailed;
    // Backwards-compatible aliases used by metadata and royalty validators.
    pub const InvalidRoyalty: Self = Self::InvalidBasisPoints;
    pub const InvalidDuration: Self = Self::InvalidLimit;
}
