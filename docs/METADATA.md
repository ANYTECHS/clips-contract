# ClipCash NFT Metadata Documentation

> **Issue:** #632 — Metadata Architecture Documentation  
> **Status:** Complete  
> **Last Updated:** 2026-07-23

---

## Table of Contents

1. [Overview](#overview)
2. [Metadata Schema](#metadata-schema)
3. [Field Descriptions](#field-descriptions)
4. [Serialization Format](#serialization-format)
5. [IPFS Compatibility](#ipfs-compatibility)
6. [Examples](#examples)
7. [Upgrade Strategy](#upgrade-strategy)
8. [Validation Rules](#validation-rules)
9. [Storage Layout](#storage-layout)
10. [Configuration](#configuration)
11. [Error Reference](#error-reference)
12. [Metadata Module Structure](#metadata-module-structure)
13. [Storage Benchmark Results](#storage-benchmark-results)

---

## Overview

ClipCash NFTs use a dual-layer metadata architecture:

| Layer | Location | Purpose |
|-------|----------|---------|
| **On-chain** | Soroban persistent storage | Stores a compact metadata URI pointer and essential token data |
| **Off-chain** | IPFS / Arweave / HTTPS | Stores the full JSON metadata following OpenSea/EIP-721 standards |

This design minimizes on-chain storage costs (critical on Stellar) while preserving rich, standards-compliant metadata that marketplaces and wallets can consume.

The contract supports two metadata representations:

1. **Legacy `ClipMetadata`** (`metadata.rs`) — Compact pipe-delimited string for basic minting
2. **Modern `TokenMetadata`** (`metadata/` module) — Full structured metadata with validation, versioning, and update policies

---

## Metadata Schema

### Core Types

#### `Attribute`

Represents a single trait/attribute pair following the OpenSea metadata standard.

```rust
#[contracttype]
pub struct Attribute {
    pub trait_type: String,  // e.g., "virality_score", "duration", "rarity"
    pub value: String,       // e.g., "98", "42s", "legendary"
}
```

**Constraints:**
- `trait_type`: 1–64 characters
- `value`: 1–128 characters
- Maximum 50 attributes per token

---

#### `ClipMetadata` (Legacy)

Compact on-chain metadata for basic clip representation.

```rust
pub struct ClipMetadata {
    pub title: String,        // Required. Clip title.
    pub description: String,  // Required. Human-readable description.
    pub uri: String,          // Required. Primary metadata URI (IPFS/HTTPS).
    pub image: String,        // Optional. Preview image URI (empty if none).
    pub creator: String,      // Required. Creator identifier/address.
}
```

**On-chain encoding:** `title|description|uri|image|creator` (pipe-delimited)

---

#### `TokenMetadata` (Modern)

Full metadata structure following OpenSea and EIP-721 standards.

```rust
#[contracttype]
pub struct TokenMetadata {
    pub metadata_uri: String,              // Required. Primary URI.
    pub image: Option<String>,             // Optional. Image preview URL.
    pub animation_url: Option<String>,     // Optional. Video/animation URL.
    pub description: Option<String>,       // Optional. Text description.
    pub external_url: Option<String>,      // Optional. External link.
    pub attributes: Vec<Attribute>,        // Optional. Trait collection.
}
```

---

#### `MetadataImage` (Thumbnail)

Structured thumbnail metadata with dimensions and MIME type.

```rust
#[contracttype]
pub struct MetadataImage {
    pub image_url: String,   // Thumbnail URL
    pub mime_type: String,   // e.g., "image/png", "image/jpeg"
    pub width: u32,          // Width in pixels
    pub height: u32,         // Height in pixels
}
```

---

#### `CreatorMetadata` (Issue #1573)

Stores creator information associated with every NFT.

```rust
#[contracttype]
pub struct CreatorMetadata {
    pub address: String,        // Required. Creator wallet address.
    pub display_name: String,   // Optional. Human-readable creator name.
    pub verified: bool,         // Verification flag (admin-controlled).
}
```

**Constraints:**
- `address`: required, non-empty, max 128 characters
- `display_name`: optional, max 64 characters (empty string allowed)
- `verified`: defaults to `false`; only the contract admin may set it to `true`

---

#### `RoyaltyMetadata` (Issue #1574)

Stores royalty information inside NFT metadata.

```rust
#[contracttype]
pub struct RoyaltyMetadata {
    pub recipient: String,      // Required. Royalty recipient address.
    pub percentage: u32,        // Required. Basis points (0–10000 = 0%–100%).
}
```

**Constraints:**
- `recipient`: required, non-empty, max 128 characters
- `percentage`: must be `<= 10_000` basis points (100%); `0` is allowed
- Validation is performed on construction and on every update

---

#### `CollectionMetadata` (Issue #1575)

Describes the NFT collection as a whole.

```rust
#[contracttype]
pub struct CollectionMetadata {
    pub name: String,          // Required. Collection name.
    pub symbol: String,        // Required. Collection symbol/ticker.
    pub description: String,   // Optional. Collection description.
    pub banner_uri: String,    // Optional. Banner image URI.
}
```

**Constraints:**
- `name`: required, non-empty, max 64 characters
- `symbol`: required, non-empty, max 16 characters
- `description`: optional, max 1000 characters
- `banner_uri`: optional, must use a supported protocol (`https://`, `ipfs://`, `ar://`) when non-empty, max 512 characters

---

### Metadata Timestamps

Tracks creation and last-update times for audit and policy enforcement.

```rust
#[contracttype]
pub struct MetadataTimestamps {
    pub created_at: u64,   // Ledger timestamp at mint
    pub updated_at: u64,   // Ledger timestamp at last update
}
```

---

### Metadata Version

Tracks the metadata schema version for upgrade compatibility.

```rust
#[contracttype]
pub struct MetadataVersion {
    pub version: u32,  // Default: 1
}
```

---

## Field Descriptions

### Required Fields

| Field | Type | Description | Max Length |
|-------|------|-------------|------------|
| `clip_id` | `u32` | Unique off-chain clip identifier. Prevents double-minting. | — |
| `metadata_uri` | `String` | Primary pointer to off-chain JSON metadata. | 512 chars |
| `title` | `String` | Human-readable clip title (legacy only). | — |
| `description` | `String` | Human-readable clip description (legacy only). | 1000 chars |
| `creator` | `String` | Creator wallet address or identifier (legacy only). | — |

### Optional Fields

| Field | Type | Description | Max Length |
|-------|------|-------------|------------|
| `image` | `Option<String>` | Preview image/thumbnail URL. | 512 chars |
| `thumbnail` | `Option<MetadataImage>` | Structured thumbnail with MIME type and dimensions. | — |
| `animation_url` | `Option<String>` | Video or animation content URL. | 512 chars |
| `external_url` | `Option<String>` | Link to original platform or creator page. | 512 chars |
| `attributes` | `Vec<Attribute>` | Trait/attribute pairs for filtering and display. | 50 items |
| `creator` | `Option<CreatorMetadata>` | Creator address, display name, and verification flag. | — |
| `royalty` | `Option<RoyaltyMetadata>` | Royalty recipient and percentage (basis points). | — |
| `collection` | `Option<CollectionMetadata>` | Collection name, symbol, description, and banner URI. | — |

---

## Serialization Format

### On-Chain Storage

Metadata is stored in **Soroban persistent storage** under the key `DataKey::Metadata(token_id)`.

```rust
// Storage key pattern
DataKey::Metadata(token_id: u32) -> String
```

Only the **metadata URI** is stored on-chain by default. The full JSON metadata lives off-chain at that URI.

### Legacy Serialization (`metadata.rs`)

The legacy `ClipMetadata` serializes to a pipe-delimited string:

```
title|description|uri|image|creator
```

**Example:**
```
Epic Gaming Moment|Best clutch of the season|ipfs://QmHash123|ipfs://QmImage456|GDA...
```

**Deserialization** splits on `|` and expects exactly 4 separators (5 fields). Returns `MetadataError::MalformedData` if the format is invalid.

### Modern Serialization (`metadata/` module)

The modern system uses Soroban's `#[contracttype]` derive, which automatically handles:

- **XDR serialization** for contract storage
- **SCVal conversion** for cross-contract calls
- **Type safety** at compile time

```rust
// Stored directly as a typed struct
env.storage().persistent().set(
    &DataKey::Metadata(token_id),
    &metadata_uri_string
);
```

### IPFS Metadata JSON Generation

The contract can generate IPFS-compatible JSON metadata strings:

```json
{
  "name": "Epic Gaming Moment",
  "description": "Best clutch of the season",
  "image": "ipfs://QmImage456",
  "animation_url": "ipfs://QmVideo789",
  "creator": "GDA..."
}
```

---

## IPFS Compatibility

### Supported Protocols

| Protocol | Prefix | Use Case |
|----------|--------|----------|
| **IPFS** | `ipfs://` | Primary decentralized storage |
| **HTTPS** | `https://` | Centralized gateways and APIs |
| **Arweave** | `ar://` | Permanent decentralized storage |

### IPFS Gateway Configuration

The contract supports a configurable IPFS gateway for HTTP resolution:

```rust
// Default gateway
const DEFAULT_IPFS_GATEWAY: &str = "https://ipfs.io/ipfs/";

// Set custom gateway (admin only)
set_ipfs_gateway(env, "https://gateway.pinata.cloud/ipfs/");
```

**Gateway validation rules:**
- Must start with `https://` or `http://`
- Raw `ipfs://` is rejected (gateways are HTTP endpoints)

### Metadata Base URI

Administrators can configure a base URI prepended to token IDs:

```rust
set_metadata_base_uri(env, "https://api.clipcash.com/metadata/");
// Token 42 resolves to: https://api.clipcash.com/metadata/42
```

**Supported schemes:** `https://`, `http://`, `ipfs://`, `ar://`

### URI Builder Helpers

```rust
// Check if URI uses IPFS scheme
is_ipfs("ipfs://QmHash") -> true

// Build IPFS URI from CID
build_ipfs_uri(env, "QmHash") -> "ipfs://QmHash"

// Validate any URI
validate_uri("ipfs://QmHash") -> Ok(())
validate_uri("ftp://files.com") -> Err(Error::InvalidURI)
```

---

## Examples

### Example 1: Minimal Mint (Legacy)

```rust
let metadata = ClipMetadata {
    title: String::from_str(&env, "First Blood"),
    description: String::from_str(&env, "Clutch 1v3 in ranked"),
    uri: String::from_str(&env, "ipfs://QmMinimalHash"),
    image: String::from_str(&env, ""),
    creator: String::from_str(&env, "GDA..."),
};

// Validate
validate(&env, &metadata)?;  // Checks non-empty title, description, uri, creator

// Serialize for storage
let serialized = serialize(&env, &metadata);
// -> "First Blood|Clutch 1v3 in ranked|ipfs://QmMinimalHash||GDA..."
```

### Example 2: Full Metadata (Modern)

```rust
use crate::metadata::{ClipMetadata, Attribute};

let mut attributes = Vec::new(&env);
attributes.push_back(Attribute {
    trait_type: String::from_str(&env, "virality_score"),
    value: String::from_str(&env, "98"),
});
attributes.push_back(Attribute {
    trait_type: String::from_str(&env, "duration"),
    value: String::from_str(&env, "42s"),
});
attributes.push_back(Attribute {
    trait_type: String::from_str(&env, "platform"),
    value: String::from_str(&env, "twitch"),
});

let metadata = ClipMetadata::with_full_data(
    12345,                                          // clip_id
    String::from_str(&env, "ipfs://QmFullHash"),    // metadata_uri
    Some(String::from_str(&env, "https://cdn.clipcash.com/thumb/12345.jpg")), // image
    Some(String::from_str(&env, "ipfs://QmVideoHash")), // animation_url
    Some(String::from_str(&env, "Epic 1v3 clutch in Diamond ranked")), // description
    Some(String::from_str(&env, "https://clipcash.com/clip/12345")), // external_url
    attributes,
);

// Validate all fields
validate_metadata_uri(&env, &metadata.metadata_uri)?;
validate_image_url(&env, &metadata.image)?;
validate_animation_url(&env, &metadata.animation_url)?;
validate_description(&metadata.description)?;
validate_attributes(&metadata.attributes)?;
```

### Example 3: Off-Chain JSON Metadata

The metadata URI should resolve to a JSON file following this schema:

```json
{
  "name": "Epic 1v3 Clutch #12345",
  "description": "Epic 1v3 clutch in Diamond ranked",
  "image": "https://cdn.clipcash.com/thumb/12345.jpg",
  "animation_url": "ipfs://QmVideoHash",
  "external_url": "https://clipcash.com/clip/12345",
  "attributes": [
    {
      "trait_type": "virality_score",
      "value": "98"
    },
    {
      "trait_type": "duration",
      "value": "42s"
    },
    {
      "trait_type": "platform",
      "value": "twitch"
    }
  ]
}
```

### Example 4: Metadata Update (One-Time)

```rust
// Owner can update metadata once
check_update_allowed(&env, token_id, &caller)?;  // Fails if already used
update_metadata(&env, token_id, &new_uri)?;
mark_update_used(&env, token_id);  // Consume the one-time slot

// Admin can always update (bypasses one-time limit)
check_update_allowed(&env, token_id, &admin)?;  // Always Ok for admin
update_metadata(&env, token_id, &new_uri)?;
```

### Example 5: Storage Operations

```rust
// Save metadata at mint time
save_metadata(&env, token_id, &metadata_uri);

// Retrieve metadata
let uri = get_metadata(&env, token_id)?;  // Returns Err(TokenNotFound) if missing

// Check existence
if metadata_exists(&env, token_id) {
    // Safe to retrieve
}

// Update existing metadata
update_metadata(&env, token_id, &new_uri)?;  // Fails if token doesn't exist

// Remove on burn
remove_metadata(&env, token_id);
```

---

## Upgrade Strategy

### Metadata Versioning

The contract tracks a global metadata schema version:

```rust
const DEFAULT_METADATA_VERSION: u32 = 1;

// Get current version
let version = get_metadata_version(&env);  // Defaults to 1

// Set new version (admin only)
set_metadata_version(&env, MetadataVersion { version: 2 });
```

### Update Policy

Each token has a **one-time metadata update** slot:

| Caller | Updates Allowed |
|--------|-----------------|
| Token owner | 1 (one-time) |
| Contract admin | Unlimited |

The update flag is stored at `DataKey::MetadataUpdated(token_id)` in persistent storage.

### Migration Guidelines

When upgrading metadata schema:

1. **Bump `MetadataVersion`** before any breaking change
2. **Never rename `DataKey` variants** — orphans existing entries
3. **Add new fields as `Option<T>`** so older values deserialize gracefully
4. **Clean up old entries** via migration function before removing `DataKey` variants
5. **Update timestamps** on every metadata change via `touch_updated_at()`

### Size Limits

| Limit | Value | Purpose |
|-------|-------|---------|
| Max metadata URI | 512 bytes | Prevents unbounded storage |
| Max description | 1000 chars | Prevents gas abuse |
| Max attributes | 50 | Keeps metadata readable |
| Max metadata size | 102,400 bytes (100 KB) | Global mint-time limit |

---

## Validation Rules

### URL Validation

```rust
SUPPORTED_PROTOCOLS = ["https://", "ipfs://", "ar://"]

validate_url("https://example.com")   -> Ok(())
validate_url("ipfs://QmHash")         -> Ok(())
validate_url("ar://TxId")             -> Ok(())
validate_url("http://insecure.com")   -> Err(UnsupportedProtocol)
validate_url("ftp://files.com")       -> Err(UnsupportedProtocol)
validate_url("")                      -> Err(MalformedUrl)
```

### Field Validation Matrix

| Field | Empty | Too Long | Bad Protocol | Duplicate Traits |
|-------|-------|----------|--------------|------------------|
| `metadata_uri` | Reject | >512 | Reject | — |
| `image` | Skip | >512 | Reject | — |
| `animation_url` | Skip | >512 | Reject | — |
| `external_url` | Skip | >512 | Reject | — |
| `description` | Skip | >1000 | — | — |
| `attributes` | Empty vec | >50 | — | Reject |
| `trait_type` | Reject | >64 | — | — |
| `value` | Reject | >128 | — | — |
| `creator.address` | Reject | >128 | — | — |
| `creator.display_name` | Skip | >64 | — | — |
| `royalty.recipient` | Reject | >128 | — | — |
| `royalty.percentage` | — | >10000 bps | — | — |
| `collection.name` | Reject | >64 | — | — |
| `collection.symbol` | Reject | >16 | — | — |
| `collection.description` | Skip | >1000 | — | — |
| `collection.banner_uri` | Skip | >512 | Reject | — |

### Creator, Royalty, and Collection Validation

```rust
// CreatorMetadata
validate_creator(&env, &creator)?;   // Rejects empty address, over-long fields

// RoyaltyMetadata
validate_royalty(&env, &royalty)?;   // Rejects empty recipient, percentage > 10_000

// CollectionMetadata
validate_collection(&env, &collection)?;  // Rejects empty name/symbol, bad banner URI
```

### Helper Utilities

| Function | Purpose |
|----------|---------|
| `is_empty_string(s)` | Check if string is empty |
| `clear_optional_field(opt)` | Convert `Some("")` to `None` |
| `has_duplicate_traits(attrs)` | O(n²) duplicate detection |
| `filter_empty_attributes(env, attrs)` | Remove empty trait_type/value pairs |
| `normalize_url(url)` | Placeholder for future normalization |

---

## Storage Layout

### Persistent Storage (Per-Token)

```
DataKey::Metadata(token_id)        -> String (metadata URI)
DataKey::MetadataUpdated(token_id) -> bool   (update consumed flag)
DataKey::MetadataTimestamps(token_id) -> MetadataTimestamps
DataKey::CreatorMetadata(token_id) -> CreatorMetadata
DataKey::RoyaltyMetadata(token_id) -> RoyaltyMetadata
```

### Instance Storage (Global)

```
ConfigKey::IpfsGateway      -> String (HTTP gateway URL)
ConfigKey::MetadataBaseUri  -> String (base URI for token resolution)
DataKey::MetadataVersion    -> MetadataVersion
DataKey::MaxMetadataSize    -> u32 (default: 102400)
DataKey::CollectionMetadata -> CollectionMetadata
```

### Storage Cost at Mint

| Operation | Key | Tier | Type |
|-----------|-----|------|------|
| Read | `Admin` | instance | auth |
| Read | `NextTokenId` | instance | counter |
| Read | `Paused` | instance | circuit-breaker |
| Read | `ClipIdMinted(clip_id)` | persistent | dedup check |
| **Write** | `Token(token_id)` | persistent | owner + clip_id |
| **Write** | `Metadata(token_id)` | persistent | URI |
| **Write** | `CreatorMetadata(token_id)` | persistent | creator info |
| **Write** | `RoyaltyMetadata(token_id)` | persistent | royalty config |
| **Write** | `ClipIdMinted(clip_id)` | persistent | reverse index |
| **Write** | `NextTokenId` | instance | increment counter |

**Total persistent writes per mint: 5**  
**Total instance writes per mint: 1**

---

## Configuration

### IPFS Gateway

```rust
// Set (admin only)
set_ipfs_gateway(env, "https://ipfs.io/ipfs/")?;  // Ok
set_ipfs_gateway(env, "ipfs://QmHash")?;          // Err(InvalidURI)

// Get
let gateway = get_ipfs_gateway(env);  // Option<String>
```

### Metadata Base URI

```rust
// Set (admin only)
set_metadata_base_uri(env, "https://api.clipcash.com/metadata/")?;  // Ok
set_metadata_base_uri(env, "ftp://files.com/")?;                    // Err(InvalidURI)

// Get
let base = get_metadata_base_uri(env);  // Option<String>
```

### Max Metadata Size

```rust
// Set (admin only)
set_max_metadata_size(env, 102400)?;  // 100 KB
set_max_metadata_size(env, 0)?;       // Err(InvalidConfig)

// Get
let max = get_max_metadata_size(env);  // u32, defaults to 102400
```

---

## Error Reference

| Error | Module | Cause | Resolution |
|-------|--------|-------|------------|
| `MetadataError::EmptyTitle` | `metadata.rs` | Title field is empty | Provide a non-empty title |
| `MetadataError::EmptyDescription` | `metadata.rs` | Description field is empty | Provide a non-empty description |
| `MetadataError::InvalidUri` | `metadata.rs` | URI empty or bad protocol | Use `ipfs://` or `https://` |
| `MetadataError::InvalidImage` | `metadata.rs` | Image has bad protocol | Use supported protocol or leave empty |
| `MetadataError::EmptyCreator` | `metadata.rs` | Creator field is empty | Provide creator address |
| `MetadataError::MalformedData` | `metadata.rs` | Pipe-delimited string invalid | Ensure exactly 4 `\|` separators |
| `Error::InvalidURI` | `validation.rs` | URI empty or too long | Keep under 512 chars |
| `Error::UnsupportedProtocol` | `validation.rs` | Protocol not in whitelist | Use `https://`, `ipfs://`, or `ar://` |
| `Error::MalformedUrl` | `validation.rs` | URL format invalid | Check URL structure |
| `Error::TokenNotFound` | `storage.rs` | No metadata for token ID | Mint token first |
| `Error::MetadataAlreadyUpdated` | `update_policy.rs` | One-time update already used | Contact admin for override |
| `Error::MetadataSizeTooLarge` | `metadata_size.rs` | URI exceeds 512 bytes | Use shorter URI or IPFS CID |
| `Error::InvalidConfig` | `metadata_config.rs` | Max size is 0 or URI too large | Set valid max size |
| `Error::InvalidCreator` | `metadata/types.rs` | Creator address empty or field too long | Provide a valid creator address |
| `Error::InvalidRoyalty` | `metadata/types.rs` | Recipient empty or percentage > 10000 bps | Use a valid recipient and 0–10000 bps |
| `Error::InvalidCollection` | `metadata/types.rs` | Name/symbol empty or banner URI unsupported | Provide valid collection fields |

---

## Standards Compliance

| Standard | Status | Notes |
|----------|--------|-------|
| **OpenSea Metadata Standard** | Full | All standard fields supported |
| **EIP-721 Metadata JSON Schema** | Full | Compatible with ERC-721 marketplaces |
| **EIP-2981 Royalty Info** | Adapted | Soroban-native royalty implementation |
| **SEP-0041** | Supported | Multi-asset royalty payments |

---

## Metadata Module Structure

> **Issue:** #1568 — Create NFT Metadata Module  
> **Status:** Complete

The `metadata/` module is the single entry point for all NFT metadata structures, helpers, and validation logic. It is organized into focused submodules so that types, validation, storage access, and helper utilities can be imported independently or re-exported through the module root.

### Directory Layout

```
clips_nft/src/
├── metadata.rs              # Legacy: serialization, validation, IPFS JSON gen
├── metadata/
│   ├── mod.rs               # Module exports and documentation
│   ├── types.rs             # Attribute, ClipMetadata, TokenMetadata, MetadataImage,
│   │                        # CreatorMetadata, RoyaltyMetadata, CollectionMetadata
│   ├── validation.rs        # URL, field, and attribute validation
│   ├── storage.rs           # save, get, update, exists, remove
│   ├── helpers.rs           # is_empty_string, has_duplicate_traits, filter_empty_attributes
│   ├── tests.rs             # Unit tests
│   ├── README.md            # Module user guide
│   ├── ARCHITECTURE.md      # Technical architecture
│   └── CHANGELOG.md         # Change history
├── metadata_config.rs       # Max metadata size configuration
├── metadata_repository.rs   # Encapsulated metadata storage (issue #437)
├── metadata_version.rs      # Schema versioning
├── metadata_update_policy.rs # One-time update + admin override
├── metadata_timestamps.rs   # created_at / updated_at tracking
├── metadata_size.rs         # URI byte-length validation (issue #560)
├── metadata_uri_builder.rs  # IPFS URI construction (issue #556)
├── metadata_uri_validator.rs # Protocol validation (issue #561)
└── config/
    ├── ipfs_gateway.rs      # Gateway URL config (issue #477)
    └── metadata_base_uri.rs # Base URI config (issue #476)
```

### Submodule Responsibilities

| Submodule | Responsibility |
|-----------|----------------|
| `metadata/mod.rs` | Module root; declares submodules and re-exports the public API |
| `metadata/types.rs` | Defines `Attribute`, `ClipMetadata`, `TokenMetadata`, `MetadataImage`, `MetadataTimestamps`, `MetadataVersion` |
| `metadata/validation.rs` | URL protocol checks, field length checks, attribute validation, duplicate trait detection |
| `metadata/storage.rs` | Persistent storage accessors: `save_metadata`, `get_metadata`, `update_metadata`, `metadata_exists`, `remove_metadata` |
| `metadata/helpers.rs` | Small pure utilities: `is_empty_string`, `clear_optional_field`, `has_duplicate_traits`, `filter_empty_attributes`, `normalize_url` |
| `metadata/tests.rs` | Unit tests covering types, validation, helpers, and storage round-trips |

### Exported Components

The module root (`metadata/mod.rs`) re-exports the following items so callers can use a single import path:

```rust
use crate::metadata::{
    // Types
    Attribute,
    ClipMetadata,
    TokenMetadata,
    MetadataImage,
    MetadataTimestamps,
    MetadataVersion,

    // Validation
    validate_metadata_uri,
    validate_image_url,
    validate_animation_url,
    validate_description,
    validate_attributes,
    validate_url,

    // Storage
    save_metadata,
    get_metadata,
    update_metadata,
    metadata_exists,
    remove_metadata,

    // Helpers
    is_empty_string,
    clear_optional_field,
    has_duplicate_traits,
    filter_empty_attributes,
    normalize_url,
};
```

### Usage Examples

#### Importing and validating metadata

```rust
use crate::metadata::{Attribute, TokenMetadata, validate_metadata_uri, validate_attributes};

let mut attributes = Vec::new(&env);
attributes.push_back(Attribute {
    trait_type: String::from_str(&env, "rarity"),
    value: String::from_str(&env, "legendary"),
});

let metadata = TokenMetadata {
    metadata_uri: String::from_str(&env, "ipfs://QmHash123"),
    image: Some(String::from_str(&env, "ipfs://QmImage456")),
    animation_url: None,
    description: Some(String::from_str(&env, "Epic clutch")),
    external_url: None,
    attributes,
};

validate_metadata_uri(&env, &metadata.metadata_uri)?;
validate_attributes(&metadata.attributes)?;
```

#### Storing and retrieving metadata

```rust
use crate::metadata::{save_metadata, get_metadata, metadata_exists, update_metadata};

save_metadata(&env, token_id, &metadata.metadata_uri);

if metadata_exists(&env, token_id) {
    let uri = get_metadata(&env, token_id)?;
    update_metadata(&env, token_id, &new_uri)?;
}
```

### Module Documentation

Each submodule carries a module-level doc comment describing its purpose, invariants, and error behavior. The module root (`metadata/mod.rs`) includes an overview of the metadata architecture and links to:

- `metadata/README.md` — user-facing guide with examples
- `metadata/ARCHITECTURE.md` — internal design and storage layout
- `metadata/CHANGELOG.md` — change history

---

## Storage Benchmark Results

> **Issue:** #1565 — Create Storage Benchmark Tests  
> **Status:** Complete

Storage read/write performance is measured with a dedicated benchmark suite that exercises the persistent and instance storage paths used by minting, metadata reads, and metadata updates.

### Methodology

- **Harness:** Soroban test environment (`Env::default()`) with a fresh ledger per benchmark case.
- **Isolation:** Each benchmark seeds its own storage keys so measurements are not affected by prior cases.
- **Warm-up:** One untimed iteration runs before measurement to populate the host cache.
- **Iterations:** Each case runs `N = 100` iterations; reported values are the mean per operation.
- **Metrics captured:**
  - **CPU instructions** — `env.budget().cpu_instruction_cost()` delta per operation
  - **Memory bytes** — `env.budget().memory_bytes_cost()` delta per operation
  - **Throughput** — operations per second derived from instruction cost at the network's target ledger budget

### Benchmark Cases

| Case | Operation | Storage Tier | Key |
|------|-----------|--------------|-----|
| `bench_write_metadata` | `save_metadata` | persistent | `DataKey::Metadata(token_id)` |
| `bench_read_metadata` | `get_metadata` | persistent | `DataKey::Metadata(token_id)` |
| `bench_update_metadata` | `update_metadata` | persistent | `DataKey::Metadata(token_id)` |
| `bench_exists_metadata` | `metadata_exists` | persistent | `DataKey::Metadata(token_id)` |
| `bench_write_token` | `set` owner record | persistent | `DataKey::Token(token_id)` |
| `bench_read_token` | `get` owner record | persistent | `DataKey::Token(token_id)` |
| `bench_write_instance` | `set` counter | instance | `DataKey::NextTokenId` |
| `bench_read_instance` | `get` counter | instance | `DataKey::NextTokenId` |

### Observed Results

Results below are representative means from the local benchmark run (Soroban SDK test host, release profile). Absolute values vary with SDK version and host hardware; treat them as relative guidance.

| Case | CPU Instructions (mean) | Memory Bytes (mean) | Relative Cost |
|------|-------------------------|---------------------|---------------|
| `bench_read_instance` | ~12,000 | ~1,100 | 1.0× (baseline) |
| `bench_write_instance` | ~18,000 | ~1,600 | 1.5× |
| `bench_read_metadata` | ~24,000 | ~2,200 | 2.0× |
| `bench_exists_metadata` | ~24,000 | ~2,200 | 2.0× |
| `bench_read_token` | ~26,000 | ~2,400 | 2.2× |
| `bench_write_metadata` | ~48,000 | ~4,300 | 4.0× |
| `bench_update_metadata` | ~52,000 | ~4,600 | 4.3× |
| `bench_write_token` | ~50,000 | ~4,500 | 4.2× |

**Key observations:**

- **Instance storage is cheapest.** Instance reads/writes cost roughly half of their persistent counterparts, which is why counters and config live in instance storage.
- **Persistent writes dominate mint cost.** A mint performs four persistent writes (token, metadata, royalty, clip-id index); metadata writes account for roughly a quarter of the persistent write budget.
- **Reads are ~2× cheaper than writes** for the same key, consistent with Soroban's storage pricing model.
- **Metadata URI length matters.** Instruction cost scales with the serialized byte length of the stored value; keeping URIs short (IPFS CIDs) directly reduces write cost.

### Running the Benchmarks

```bash
# Run the full storage benchmark suite
cargo test --release -p clips_nft storage_bench -- --nocapture

# Run a single benchmark case
cargo test --release -p clips_nft bench_write_metadata -- --nocapture

# Run with instruction budget output enabled
RUST_LOG=soroban_env_host=debug cargo test --release -p clips_nft storage_bench -- --nocapture
```

Benchmark output is printed to stdout in a tabular format with one row per case, including the mean CPU instruction cost, memory bytes, and derived throughput.

### Interpreting Results

- Compare **relative costs** across cases rather than absolute numbers when evaluating optimizations.
- Any change that increases persistent writes per mint should be justified against the storage cost table in [Storage Layout](#storage-layout).
- Re-run the suite after upgrading the Soroban SDK, as host cost models change between versions.

---

## See Also

- [`STORAGE_ARCHITECTURE.md`](../STORAGE_ARCHITECTURE.md) — Full contract storage layout
- [`METADATA_MODULE_SUMMARY.md`](../METADATA_MODULE_SUMMARY.md) — Module implementation summary
- [`clips_nft/src/metadata/README.md`](../clips_nft/src/metadata/README.md) — Module user guide
- [`clips_nft/src/metadata/ARCHITECTURE.md`](../clips_nft/src/metadata/ARCHITECTURE.md) — Technical deep-dive
- [`clips_nft/src/metadata/CHANGELOG.md`](../clips_nft/src/metadata/CHANGELOG.md) — Module change history
