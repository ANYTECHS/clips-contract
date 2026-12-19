# Storage Architecture

This document describes the contract storage architecture of the `clips_nft` contract: how data is organized, which keys are used, how storage modules relate to one another, and how to safely migrate storage in future upgrades.

> **Related documentation**
> - [Metadata Architecture](../clips_nft/src/metadata/ARCHITECTURE.md)
> - [Metadata Guide](./METADATA.md)
> - [Migration source](../clips_nft/src/migration.rs)
> - [Upgrade migration tests](../clips_nft/tests/upgrade_migration.rs)

---

## 1. Overview

The contract uses Soroban's two storage tiers:

| Tier | Soroban API | Lifetime | Cost profile | Used for |
|------|-------------|----------|--------------|----------|
| **Instance** | `env.storage().instance()` | Lives as long as the contract instance; loaded with every invocation | Cheapest per read, but the whole instance map is loaded together | Small, frequently-read global state: config, counters, admin, version |
| **Persistent** | `env.storage().persistent()` | Survives indefinitely until explicitly removed or TTL expires | Per-key TTL management required | Per-entity data: owners, tokens, metadata, royalties, listings, collections |

All keys are defined as `#[contracttype]` enums so they are serialized deterministically and can be matched exhaustively in code.

### 1.1 Key namespaces

```
┌──────────────────────────────────────────────────────────────────────┐
│                         CONTRACT STORAGE                             │
├──────────────────────────────────────────────────────────────────────┤
│                                                                      │
│  INSTANCE STORAGE  (env.storage().instance())                        │
│  ┌────────────────────────────────────────────────────────────────┐  │
│  │ StorageKey::Admin                 → Address                    │  │
│  │ StorageKey::TokenCounter          → u32                        │  │
│  │ StorageKey::CollectionCounter     → u32                        │  │
│  │ StorageKey::Paused                → bool                       │  │
│  │ StorageKey::Version               → u32                        │  │
│  │ ConfigKey::*  (chain_config/keys.rs)                           │  │
│  │   ├─ ConfigKey::Network           → NetworkConfig              │  │
│  │   ├─ ConfigKey::FeeRecipient      → Address                    │  │
│  │   ├─ ConfigKey::PlatformFeeBps    → u32                        │  │
│  │   ├─ ConfigKey::RoyaltyCapBps     → u32                        │  │
│  │   ├─ ConfigKey::MaxSupply         → u32                        │  │
│  │   ├─ ConfigKey::MintEnabled       → bool                       │  │
│  │   ├─ ConfigKey::TransferEnabled   → bool                       │  │
│  │   ├─ ConfigKey::BurnEnabled       → bool                       │  │
│  │   ├─ ConfigKey::MarketplaceFeeBps → u32                        │  │
│  │   └─ ConfigKey::ContractVersion   → u32                        │  │
│  └────────────────────────────────────────────────────────────────┘  │
│                                                                      │
│  PERSISTENT STORAGE  (env.storage().persistent())                    │
│  ┌────────────────────────────────────────────────────────────────┐  │
│  │ DataKey::Administrator(address)   → bool (multi-admin status)  │  │
│  │ StorageKey::Owner(token_id)          → Address                 │  │
│  │ StorageKey::TokenData(token_id)      → TokenData               │  │
│  │ StorageKey::TokenApproval(token_id)  → Address                 │  │
│  │ StorageKey::OperatorApproval(owner)  → Map<Address, u64>       │  │
│  │ StorageKey::TokenMetadata(token_id)  → TokenMetadata           │  │
│  │ StorageKey::TokenRoyalty(token_id)   → RoyaltyInfo             │  │
│  │ StorageKey::Listing(token_id)        → Listing                 │  │
│  │ StorageKey::Offer(token_id, offer_id)→ Offer                   │  │
│  │ StorageKey::Collection(collection_id)→ Collection              │  │
│  │ StorageKey::CollectionMetadata(id)   → CollectionMetadata      │  │
│  │ StorageKey::CreatorProfile(creator)  → CreatorProfile          │  │
│  │ StorageKey::CreatorEarnings(creator) → CreatorEarnings         │  │
│  │ StorageKey::Balance(owner)           → u32                     │  │
│  │ StorageKey::TokenByIndex(index)      → u32                     │  │
│  │ StorageKey::MetadataKey(token_id, k) → MetadataValue           │  │
│  │ StorageKey::DataKey::*  (per-module DataKey enums)             │  │
│  └────────────────────────────────────────────────────────────────┘  │
│                                                                      │
└──────────────────────────────────────────────────────────────────────┘
```

---

## 2. Key Reference

### 2.1 `clips_nft/src/storage/keys.rs` — `StorageKey`

The canonical key enum for the contract. Variants are grouped by domain.

| Variant | Payload | Tier | Value type | Description |
|---------|---------|------|------------|-------------|
| `Admin` | — | Instance | `Address` | Contract administrator address. |
| `TokenCounter` | — | Instance | `u32` | Monotonic counter used to allocate new token IDs. |
| `CollectionCounter` | — | Instance | `u32` | Monotonic counter used to allocate new collection IDs. |
| `Paused` | — | Instance | `bool` | Global pause flag; when `true`, state-changing entry points revert. |
| `Version` | — | Instance | `u32` | Storage schema version, bumped by migrations. |
| `Owner(u32)` | `token_id` | Persistent | `Address` | Current owner of a token. |
| `TokenData(u32)` | `token_id` | Persistent | `TokenData` | Core token record (creator, collection, mint time, supply, flags). |
| `TokenApproval(u32)` | `token_id` | Persistent | `Address` | Single-token approval target. |
| `OperatorApproval(Address)` | `owner` | Persistent | `Map<Address, u64>` | Operator approvals granted by an owner, with expiry ledger. |
| `TokenMetadata(u32)` | `token_id` | Persistent | `TokenMetadata` | Structured metadata record for a token. |
| `TokenRoyalty(u32)` | `token_id` | Persistent | `RoyaltyInfo` | Royalty configuration for a token. |
| `Listing(u32)` | `token_id` | Persistent | `Listing` | Active marketplace listing for a token. |
| `Offer(u32, u64)` | `token_id`, `offer_id` | Persistent | `Offer` | Individual offer against a token. |
| `Collection(u32)` | `collection_id` | Persistent | `Collection` | Collection record. |
| `CollectionMetadata(u32)` | `collection_id` | Persistent | `CollectionMetadata` | Metadata for a collection. |
| `CreatorProfile(Address)` | `creator` | Persistent | `CreatorProfile` | Creator profile and settings. |
| `CreatorEarnings(Address)` | `creator` | Persistent | `CreatorEarnings` | Accumulated earnings for a creator. |
| `Balance(Address)` | `owner` | Persistent | `u32` | Number of tokens held by an address. |
| `TokenByIndex(u32)` | `index` | Persistent | `u32` | Enumeration index → token ID. |
| `MetadataKey(u32, Symbol)` | `token_id`, `key` | Persistent | `MetadataValue` | Arbitrary key/value metadata attached to a token. |

> **Note:** `MetadataKey` is the low-level escape hatch used by the metadata module. Structured metadata lives under `TokenMetadata`; see [Metadata Architecture](../clips_nft/src/metadata/ARCHITECTURE.md) for the full metadata model.

### 2.2 `clips_nft/src/chain_config/keys.rs` — `ConfigKey`

Chain-level configuration, stored in **instance** storage because it is read on nearly every invocation.

| Variant | Tier | Value type | Description |
|---------|------|------------|-------------|
| `Network` | Instance | `NetworkConfig` | Network identifier and chain parameters. |
| `FeeRecipient` | Instance | `Address` | Address receiving platform fees. |
| `PlatformFeeBps` | Instance | `u32` | Platform fee in basis points (0–10 000). |
| `RoyaltyCapBps` | Instance | `u32` | Maximum royalty allowed, in basis points. |
| `MaxSupply` | Instance | `u32` | Maximum total token supply. |
| `MintEnabled` | Instance | `bool` | Whether minting is currently allowed. |
| `TransferEnabled` | Instance | `bool` | Whether transfers are currently allowed. |
| `BurnEnabled` | Instance | `bool` | Whether burning is currently allowed. |
| `MarketplaceFeeBps` | Instance | `u32` | Marketplace fee in basis points. |
| `ContractVersion` | Instance | `u32` | Configuration schema version. |

### 2.3 Module `DataKey` enums

Several modules define their own `DataKey` enum to keep their key space isolated and to allow independent evolution. All `DataKey` variants are stored in **persistent** storage.

#### `creator_storage.rs` — `DataKey`

| Variant | Payload | Value type | Description |
|---------|---------|------------|-------------|
| `Profile(Address)` | `creator` | `CreatorProfile` | Creator profile record. |
| `Earnings(Address)` | `creator` | `CreatorEarnings` | Creator earnings ledger. |
| `PayoutAddress(Address)` | `creator` | `Address` | Configured payout destination. |
| `Verified(Address)` | `creator` | `bool` | Verification flag. |
| `CreatorIndex(u32)` | `index` | `Address` | Enumeration index → creator address. |
| `CreatorCount` | — | `u32` | Number of registered creators. |

#### `royalty_storage.rs` — `DataKey`

| Variant | Payload | Value type | Description |
|---------|---------|------------|-------------|
| `TokenRoyalty(u32)` | `token_id` | `RoyaltyInfo` | Royalty info for a token. |
| `CollectionRoyalty(u32)` | `collection_id` | `RoyaltyInfo` | Default royalty for a collection. |
| `DefaultRoyalty` | — | `RoyaltyInfo` | Contract-wide default royalty. |
| `RoyaltyRecipient(u32)` | `token_id` | `Address` | Resolved royalty recipient. |

#### `collection_metadata.rs` — `DataKey`

| Variant | Payload | Value type | Description |
|---------|---------|------------|-------------|
| `Metadata(u32)` | `collection_id` | `CollectionMetadata` | Collection metadata record. |
| `Attribute(u32, Symbol)` | `collection_id`, `key` | `MetadataValue` | Individual collection attribute. |
| `ImageUri(u32)` | `collection_id` | `String` | Collection image URI. |
| `BannerUri(u32)` | `collection_id` | `String` | Collection banner URI. |
| `MetadataVersion(u32)` | `collection_id` | `u32` | Metadata schema version for the collection. |

#### `marketplace_storage.rs` — `DataKey`

| Variant | Payload | Value type | Description |
|---------|---------|------------|-------------|
| `Listing(u32)` | `token_id` | `Listing` | Active listing. |
| `Offer(u32, u64)` | `token_id`, `offer_id` | `Offer` | Offer record. |
| `OfferCounter(u32)` | `token_id` | `u64` | Next offer ID for a token. |
| `OfferIndex(u32, u32)` | `token_id`, `index` | `u64` | Enumeration index → offer ID. |
| `SalesHistory(u32)` | `token_id` | `Vec<SaleRecord>` | Recent sales for a token. |
| `TotalVolume` | — | `i128` | Cumulative marketplace volume. |

#### Administrator accounts — `types::DataKey`

| Variant | Payload | Value type | Description |
|---------|---------|------------|-------------|
| `Admin` | — | `Address` | Primary contract administrator, stored in **instance** storage during initialization. |
| `Administrator(Address)` | `address` | `bool` | Multi-admin membership marker, stored in **persistent** storage; each address has its own key. |

`administrator_storage::add_admin` sets `Administrator(address)` to `true`;
adding the same address again reuses that key, so an address cannot have
duplicate entries. `remove_admin` removes only that address's key, and
`is_admin` checks the key directly. The multi-admin registry is not an
enumerable list; it supports independent membership checks for any number of
addresses.

> **Consistency rule:** when a key exists in both `StorageKey` and a module `DataKey`, the module `DataKey` is authoritative for that module's reads/writes. `StorageKey` variants are retained for backwards compatibility with earlier schema versions and are migrated forward by `migration.rs`.

---

## 3. Module Relationships

```
                         ┌───────────────────────┐
                         │        admin          │
                         │  Admin, PendingAdmin  │
                         │  Paused, AuditLog     │
                         └───────────┬───────────┘
                                     │ guards all mutations
                                     ▼
   ┌──────────────┐        ┌───────────────────┐        ┌──────────────────┐
   │  chain_config│◄──────►│      owner        │◄──────►│      token       │
   │  ConfigKey::*│  reads │  Owner, Balance   │  owns  │  TokenData,      │
   │  (instance)  │  fees  │  OperatorApproval │        │  TokenCounter    │
   └──────┬───────┘        └─────────┬─────────┘        └────────┬─────────┘
          │                          │                           │
          │ fee/royalty caps         │ ownership checks          │ token_id
          ▼                          ▼                           ▼
   ┌──────────────┐        ┌───────────────────┐        ┌──────────────────┐
   │   royalty    │◄──────►│    marketplace    │◄──────►│     metadata     │
   │ TokenRoyalty │  split │  Listing, Offer   │  reads │  TokenMetadata,  │
   │ DefaultRoyalty│       │  SalesHistory     │        │  MetadataKey     │
   └──────┬───────┘        └─────────┬─────────┘        └────────┬─────────┘
          │                          │                           │
          │ collection defaults      │ collection scoping        │ collection attrs
          ▼                          ▼                           ▼
   ┌──────────────────────────────────────────────────────────────────────┐
   │                            collection                                │
   │        Collection, CollectionMetadata, CollectionCounter             │
   └──────────────────────────────────┬───────────────────────────────────┘
                                      │ creator attribution
                                      ▼
                         ┌───────────────────────┐
                         │        creator        │
                         │  CreatorProfile       │
                         │  CreatorEarnings      │
                         │  PayoutAddress        │
                         └───────────────────────┘
```

### 3.1 Dependency rules

1. **`admin`** is a leaf dependency: it depends on nothing and is consulted by every mutating entry point.
2. **`chain_config`** is read-only from the perspective of other modules; only `admin` writes it.
3. **`owner`** and **`token`** form the core ownership graph. `token` never writes `Owner`; `owner` never writes `TokenData`.
4. **`metadata`** reads `TokenData` to validate existence but never mutates ownership.
5. **`royalty`** resolves in order: token royalty → collection royalty → default royalty.
6. **`marketplace`** reads `Owner` and `TokenApproval`/`OperatorApproval` before settling a sale, and writes `Owner`, `Balance`, `CreatorEarnings`, and `SalesHistory` atomically.
7. **`collection`** owns collection-scoped metadata and is the parent of `metadata` attributes scoped to a collection.
8. **`creator`** is written by `marketplace` (earnings) and by the creator themselves (profile, payout address).

### 3.2 Data flow: mint → list → sale

```
mint(creator, collection_id)
  │
  ├─► admin: assert not Paused
  ├─► chain_config: assert MintEnabled, supply < MaxSupply
  ├─► token: TokenCounter += 1 → token_id
  │           write TokenData(token_id)
  ├─► owner: write Owner(token_id) = creator
  │           Balance(creator) += 1
  │           TokenByIndex(index) = token_id
  ├─► metadata: write TokenMetadata(token_id)
  ├─► royalty: write TokenRoyalty(token_id) (or inherit collection/default)
  └─► creator: CreatorProfile(creator) upsert

list(token_id, price)
  │
  ├─► owner: assert caller == Owner(token_id)
  └─► marketplace: write Listing(token_id)

buy(token_id, buyer)
  │
  ├─► marketplace: read Listing(token_id)
  ├─► owner: assert approval / operator
  ├─► chain_config: read PlatformFeeBps, MarketplaceFeeBps
  ├─► royalty: read TokenRoyalty → CollectionRoyalty → DefaultRoyalty
  ├─► owner: Owner(token_id) = buyer
  │           Balance(seller) -= 1; Balance(buyer) += 1
  ├─► creator: CreatorEarnings(creator) += creator_share
  ├─► marketplace: remove Listing(token_id)
  │                append SalesHistory(token_id)
  │                TotalVolume += price
  └─► admin: append AuditLog entry
```

---

## 4. Storage Tier Guidelines

### 4.1 When to use instance storage

Use instance storage when **all** of the following hold:

- The value is read on most invocations.
- The value is small (a scalar, `Address`, or small struct).
- The value is global (not per-token or per-user).

Examples: `Admin`, `Paused`, `TokenCounter`, all `ConfigKey` variants.

### 4.2 When to use persistent storage

Use persistent storage for anything keyed by an entity (`token_id`, `collection_id`, `Address`). Persistent entries require explicit TTL extension; the contract extends TTL on every write and on hot reads via the storage helpers.

### 4.3 TTL management

- Every persistent write must be followed by `extend_ttl` on the written key.
- Hot paths (`Owner`, `TokenData`, `Listing`) extend TTL on read as well.
- `migration.rs` extends TTL for all keys it touches.

---

## 5. Migration Guidelines

Storage migrations are executed by `clips_nft/src/migration.rs` and verified by `clips_nft/tests/upgrade_migration.rs`.

### 5.1 Versioning model

- `StorageKey::Version` (instance) holds the **storage schema version**.
- `ConfigKey::ContractVersion` (instance) holds the **configuration schema version**.
- `DataKey::MetadataVersion(collection_id)` holds a **per-collection metadata version**.
- Versions are monotonically increasing `u32` values starting at `1`.

#### Upgrade metadata record

`contract_version.rs` stores a `ContractVersionRecord` under
`DataKey::ContractVersion` in instance storage. The record contains the highest
successfully applied migration version and the ledger timestamp of the most
recent upgrade. Missing records read as the initial migration version and a
zero timestamp. Successful migration steps update both fields together;
`store_migration_version` and `store_upgrade_timestamp` can also update either
field while preserving the other.

### 5.2 Migration entry point

```rust
pub fn migrate(env: &Env) -> Result<(), ContractError> {
    let current = storage::get_version(env);
    let target = CURRENT_STORAGE_VERSION;

    if current == target {
        return Ok(()); // idempotent no-op
    }
    if current > target {
        return Err(ContractError::InvalidMigrationVersion);
    }

    for version in (current + 1)..=target {
        match version {
            2 => migrate_v1_to_v2(env)?,
            3 => migrate_v2_to_v3(env)?,
            _ => return Err(ContractError::MissingMigrationStep),
        }
        storage::set_version(env, version);
    }

    Ok(())
}
```

### 5.3 Rules for writing a migration

1. **One step per version.** Each step migrates exactly `N → N+1`. Never skip versions.
2. **Idempotent.** A step must be safe to re-run if the transaction is retried. Guard with existence checks:
   ```rust
   if !env.storage().persistent().has(&new_key) {
       env.storage().persistent().set(&new_key, &value);
   }
   ```
3. **Additive first.** Prefer adding new keys over mutating existing ones. When a key must change shape, write the new key, then remove the old key in a *later* version so rollbacks remain possible.
4. **Bump the version last.** `storage::set_version` is called only after the step succeeds, so a failed step leaves the version unchanged and the migration can be retried.
5. **Extend TTLs.** Any key written during migration must have its TTL extended.
6. **No external calls.** Migrations must not invoke other contracts or depend on ledger time.
7. **Bounded work.** Migrations must complete within a single invocation's resource budget. For large datasets, use a paged migration with a cursor key and an admin-driven `migrate_page` entry point.
8. **Admin-gated.** `migrate` is callable only by `Admin` (or during `__constructor`/upgrade hooks).
9. **Test every step.** Add a test to `clips_nft/tests/upgrade_migration.rs` that:
   - seeds state at version `N`,
   - runs `migrate`,
   - asserts version is `N+1`,
   - asserts all migrated keys have the expected values,
   - re-runs `migrate` and asserts it is a no-op.

### 5.4 Adding a new migration

1. Increment `CURRENT_STORAGE_VERSION` in `migration.rs`.
2. Add a `migrate_vN_to_vN1` function.
3. Register it in the `match` in `migrate`.
4. Add a test case in `clips_nft/tests/upgrade_migration.rs`.
5. Update the key tables in this document (§2) and, if metadata keys changed, [METADATA.md](./METADATA.md) and [Metadata Architecture](../clips_nft/src/metadata/ARCHITECTURE.md).

### 5.5 Rollback strategy

Soroban upgrades are not automatically reversible. To keep rollback viable:

- Never delete a key in the same version that stops writing it; delete it one version later.
- Keep old `StorageKey` variants in the enum (marked `#[deprecated]` in docs) so deserialization of legacy state never fails.
- Record the pre-migration version in `AuditLog` so operators can identify the last known-good state.

---

## 6. Key Inventory Checklist

Use this checklist when adding a new storage key:

- [ ] Key added to the appropriate enum (`StorageKey`, `ConfigKey`, or a module `DataKey`).
- [ ] Tier chosen deliberately (instance vs persistent) and justified.
- [ ] Value type derives `contracttype` and is documented in §2.
- [ ] TTL extension added for persistent keys.
- [ ] Module relationship diagram in §3 updated if a new dependency is introduced.
- [ ] Migration step added if the key replaces an existing key.
- [ ] Test coverage added in `clips_nft/tests/upgrade_migration.rs` if the key is migration-relevant.