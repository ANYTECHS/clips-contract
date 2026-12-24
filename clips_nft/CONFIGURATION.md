# Contract configuration

Developer reference for the global `Config` snapshot and related operator
settings in `clips_nft`. This page describes the current implementation; in
particular, not every field in `Config` is currently connected to the live
setting with a similar name.

## Overview

Configuration in `clips_nft` is split across three layers:

1. **The `Config` snapshot** (`DataKey::Config`) — a single `Config` struct
   written atomically by `set_config`. It records owner, version, fees,
   royalty, pause flag, and batch/collection limits.
2. **Standalone operator settings** — individual instance-storage keys
   (`DataKey::DefaultRoyaltyBps`, `DataKey::PlatformFee`,
   `DataKey::MaximumRoyaltyBps`, `DataKey::MaxMetadataSize`,
   `DataKey::Paused`, `DataKey::SupportedCurrencies`, `DataKey::Treasury`)
   each with their own getter/setter entry points.
3. **The `chain_config` module** — a dedicated global configuration record
   (`ConfigKey::GlobalConfig` → `GlobalConfiguration`) plus the reusable
   configuration service and error types used by the other layers.

### Configuration service

The configuration service follows a consistent four-step flow for every
parameter:

- **Read** — load the current value from its storage key. Getters return the
  documented default when the key is absent, so callers never observe an
  uninitialized value.
- **Update** — authorize the caller (contract administrator or registered
  administrator), validate the proposed value, then write it to storage.
- **Validate** — range, format, and cross-field checks (for example, combined
  platform fee and default royalty must not exceed 10,000 bps). Validation
  failures return a typed `Error` and leave storage untouched.
- **Emit** — when a value actually changes, emit a `cfg_updt` event carrying
  the previous value, the new value, the updating administrator, and the
  ledger timestamp. Pause/unpause use their lifecycle events instead.

### Configuration error types

Reusable error variants returned by configuration operations:

| Error | Meaning |
|---|---|
| `Error::InvalidFee` | A fee value is outside its accepted range (for example, a platform or marketplace fee above 1,000 bps). |
| `Error::InvalidAddress` | An address argument is invalid or unusable (for example, a zero/placeholder treasury or currency address). |
| `Error::InvalidURI` | A URI or base-URI string is malformed or exceeds the accepted format/length. |
| `Error::InvalidLimit` | A size or count limit is outside its accepted range (batch sizes, collection size, metadata size). |
| `Error::UnauthorizedConfigurationUpdate` | The caller is neither the initialized administrator nor a registered administrator, or did not authorize the invocation. |

Related variants used by the same paths include `Error::InvalidBasisPoints`,
`Error::TotalDeductionsExceedSalePrice`, `Error::InvalidConfig`,
`Error::NotInitialized`, `Error::ContractPaused`, and `Error::NotPaused`.

## Contract version

The deployed release is stored during initialization:

- `DataKey::ContractVersion` records the migration/interface version and the
  latest upgrade timestamp.
- `DataKey::ContractSemanticVersion` records the package semantic version as a
  Soroban `String`.
- `ClipsNftContract::get_contract_version()` returns the stored semantic
  version string, such as `"0.1.0"`.
- Contracts initialized before semantic-version storage exist receive the
  package fallback version until an explicit semantic version is saved.

`Config` is a contract type stored as one value under `DataKey::Config` in
instance storage. `ClipsNftContract::get_config` returns `None` until a
configuration snapshot has been saved. Initializing the contract sets the
administrator and counters, but does not create a `Config` value.

The public snapshot update entry point is:

```text
set_config(updater, config) -> Result<(), Error>
```

The `updater` must be an authorized administrator and must authorize the
invocation. The stored administrator is the address at `DataKey::Admin`;
registered administrators are also accepted. The `owner` field inside
`Config` is data in the snapshot, not the access-control source. Changing it
does not change `DataKey::Admin` or grant the new address administrator
privileges.

### Config fields

| Field | Meaning | Accepted values |
|---|---|---|
| `owner: Address` | Address recorded in the configuration snapshot. It does not rotate the administrator. | Any Soroban `Address` value |
| `version: u32` | Version value recorded in the snapshot. The update path does not enforce monotonic increases or require a non-zero value. | Any `u32` |
| `platform_fee_bps: u32` | Platform-fee value in basis points. | `0..=1_000` |
| `default_royalty_bps: u32` | Default-royalty value in basis points. | `0..=10_000`, and combined with the platform fee must not exceed `10_000` |
| `paused: bool` | Pause value recorded in the snapshot. | `true` or `false` |
| `max_batch_mint_size: u32` | Maximum number of mints accepted in one batch. | `1..=100` |
| `max_batch_transfer_size: u32` | Maximum number of transfers accepted in one batch. | `1..=100` |
| `max_collection_size: u32` | Collection-size limit recorded in the snapshot. | `1..=100_000` |

When an existing snapshot is updated, each changed field emits its own
`cfg_updt` event with the previous and new values, the updating administrator,
and the ledger timestamp. This includes the pause flag recorded in the
snapshot; it does not change the separate live pause state.

Basis points use a 10,000-point scale: 100 bps is 1%, 500 bps is 5%, and
1,000 bps is 10%.

`Config` has no `Default` implementation, and initialization does not save
default field values. If no snapshot exists, batch mint and batch transfer
validation fall back to 50 items. The separate default royalty getter falls
back to 500 bps, the separate platform-fee getter falls back to 0 bps, and
the pause state falls back to `false`.

### Related operator settings

These settings are independently stored and must not be confused with
same-named fields in the `Config` snapshot:

| Setting | Public contract operations | Storage and behavior |
|---|---|---|
| Default royalty | `set_default_royalty_bps(admin, bps)`, `get_default_royalty_bps()` | `DataKey::DefaultRoyaltyBps` in instance storage; defaults to 500 bps; setter accepts `0..=10_000` (and respects the configured maximum royalty ceiling) and emits `cfg_updt` when changed. |
| Platform fee | `set_platform_fee(admin, fee_bps)`, `get_platform_fee()` | `DataKey::PlatformFee` in instance storage; defaults to 0 bps; setter accepts `0..=1_000` (0%–10%) and emits `cfg_updt` when changed. |
| Marketplace fee | `set_marketplace_fee(admin, fee_bps)`, `get_marketplace_fee()` | `DataKey::MarketplaceFee` in instance storage; stored separately from royalty fees and platform fees; defaults to 0 bps; setter accepts `0..=1_000` (0%–10%) and emits `cfg_updt` when changed. |
| Maximum royalty | `set_max_royalty_bps(admin, bps)`, `get_max_royalty_bps()` | `DataKey::MaximumRoyaltyBps` in instance storage; defaults to 10,000 bps; setter accepts `0..=10_000`, requires the contract administrator, rejects invalid values with `Error::InvalidBasisPoints`, and emits `cfg_updt` when changed. Bounds the highest royalty percentage a creator may assign. |
| Metadata-size limit | `set_max_metadata_size(admin, size)` | `DataKey::MaxMetadataSize` in instance storage; defaults to 102,400 bytes; setter requires a positive size and emits `cfg_updt` when changed. |
| Pause state | `pause(admin, reason)`, `unpause(admin)`, `is_paused()` | `DataKey::Paused` in instance storage; defaults to `false`; pause and unpause reject redundant state changes. |
| Supported payment currencies | `add_currency(admin, currency)`, `remove_currency(admin, currency)`, `get_currencies()` | `DataKey::SupportedCurrencies` in instance storage; defaults to an empty list; duplicates and removal of absent currencies are rejected; successful changes emit `cfg_updt`. |
| Treasury wallet | `set_treasury_wallet` / `get_treasury_wallet` crate helpers | `DataKey::Treasury` in instance storage; unset until written. These helpers are not `ClipsNftContract` entry points, and the setter helper does not perform authorization. |

The standalone default royalty, platform fee, maximum royalty, metadata-size,
pause, and currency operations use the contract administrator guard. In
contrast, `Config.platform_fee_bps`, `Config.default_royalty_bps`, and
`Config.paused` are only written to the snapshot by `set_config`; that method
does not update the separate live fee, royalty, or pause storage keys. The
same is true of `owner`: it does not update administrator storage. Only the
configured batch mint and transfer limits are read by their respective
request validators. Treat the other snapshot fields as recorded configuration
data unless their runtime integration is added.

## Configurable parameters

Each parameter below lists its purpose, type, default, valid range/format,
validation error, storage key, and the authority required to update it.

### Platform fee

- **Purpose:** Percentage of each sale routed to the platform treasury.
- **Type:** `u32` (basis points, 10,000 = 100%).
- **Default:** `0` bps.
- **Valid range:** `0..=1_000` (0%–10%).
- **Validation error:** `Error::InvalidBasisPoints` (or `Error::InvalidFee`
  via the configuration service).
- **Storage key:** `DataKey::PlatformFee` (instance); also recorded in
  `Config.platform_fee_bps` and `GlobalConfiguration`.
- **Authorized updater:** Contract administrator or registered administrator
  via `set_platform_fee(admin, fee_bps)` or `set_config`.

### Marketplace fee

- **Purpose:** Fee applied to secondary-marketplace sales.
- **Type:** `u32` (basis points).
- **Default:** `0` bps.
- **Valid range:** `0..=1_000`.
- **Validation error:** `Error::InvalidFee` / `Error::InvalidBasisPoints`.
- **Storage key:** `GlobalConfiguration` under `ConfigKey::GlobalConfig`
  (persistent).
- **Authorized updater:** Contract administrator via the `chain_config`
  global-configuration update path.

### Minting fee

- **Purpose:** Fee charged when minting a clip.
- **Type:** `u32` (basis points or stroop amount, per the `chain_config`
  definition).
- **Default:** `0`.
- **Valid range:** `0..=1_000` bps.
- **Validation error:** `Error::InvalidFee`.
- **Storage key:** `GlobalConfiguration` under `ConfigKey::GlobalConfig`
  (persistent).
- **Authorized updater:** Contract administrator.

### Burning fee

- **Purpose:** Fee charged when burning a clip.
- **Type:** `u32`.
- **Default:** `0`.
- **Valid range:** `0..=1_000` bps.
- **Validation error:** `Error::InvalidFee`.
- **Storage key:** `GlobalConfiguration` under `ConfigKey::GlobalConfig`
  (persistent).
- **Authorized updater:** Contract administrator.

### Metadata base URI

- **Purpose:** Prefix prepended to token metadata paths when resolving
  metadata.
- **Type:** `String`.
- **Default:** Empty string (no base URI configured).
- **Valid range/format:** Non-empty, well-formed URI string within the
  accepted length bound.
- **Validation error:** `Error::InvalidURI`.
- **Storage key:** `GlobalConfiguration` under `ConfigKey::GlobalConfig`
  (persistent).
- **Authorized updater:** Contract administrator.

### IPFS gateway

- **Purpose:** Gateway URL used to resolve `ipfs://` metadata references.
- **Type:** `String`.
- **Default:** Empty string (gateway resolution disabled).
- **Valid range/format:** Well-formed `https://` gateway URL.
- **Validation error:** `Error::InvalidURI`.
- **Storage key:** `GlobalConfiguration` under `ConfigKey::GlobalConfig`
  (persistent).
- **Authorized updater:** Contract administrator.

### Treasury wallet

- **Purpose:** Recipient address for platform and marketplace fees.
- **Type:** `Address`.
- **Default:** Unset — no value is returned until written.
- **Valid range/format:** Any valid Soroban `Address`.
- **Validation error:** `Error::InvalidAddress`.
- **Storage key:** `DataKey::Treasury` (instance).
- **Authorized updater:** Contract administrator. The crate-level
  `set_treasury_wallet` helper does not perform authorization itself and is
  not a `ClipsNftContract` entry point.

### Emergency admin

- **Purpose:** Address permitted to perform emergency actions (for example,
  pausing the contract) when the primary administrator is unavailable.
- **Type:** `Address`.
- **Default:** Unset.
- **Valid range/format:** Any valid Soroban `Address`.
- **Validation error:** `Error::InvalidAddress`.
- **Storage key:** `GlobalConfiguration` under `ConfigKey::GlobalConfig`
  (persistent).
- **Authorized updater:** Contract administrator.

### Max batch mint size

- **Purpose:** Upper bound on mints accepted in a single batch call.
- **Type:** `u32`.
- **Default:** `50` when no `Config` snapshot exists.
- **Valid range:** `1..=100`.
- **Validation error:** `Error::InvalidConfig` (or `Error::InvalidLimit`).
- **Storage key:** `Config.max_batch_mint_size` (instance, `DataKey::Config`);
  also `GlobalConfiguration.max_batch_mint_size`.
- **Authorized updater:** Contract administrator via `set_config`.

### Max collection size

- **Purpose:** Upper bound on the number of tokens in a collection.
- **Type:** `u32`.
- **Default:** No snapshot default; `GlobalConfiguration` carries its own
  recorded value.
- **Valid range:** `1..=100_000`.
- **Validation error:** `Error::InvalidConfig` (or `Error::InvalidLimit`).
- **Storage key:** `Config.max_collection_size` (instance, `DataKey::Config`);
  also `GlobalConfiguration.max_collection_size`.
- **Authorized updater:** Contract administrator via `set_config`.

### Max metadata size

- **Purpose:** Maximum accepted metadata payload size in bytes.
- **Type:** `u32`.
- **Default:** `102_400` bytes (100 KiB).
- **Valid range:** Positive value (`> 0`).
- **Validation error:** `Error::InvalidLimit`.
- **Storage key:** `DataKey::MaxMetadataSize` (instance).
- **Authorized updater:** Contract administrator via
  `set_max_metadata_size(admin, size)`.

### Pause state

- **Purpose:** When `true`, blocks state-changing operations across the
  contract.
- **Type:** `bool`.
- **Default:** `false`.
- **Valid range:** `true` or `false`; redundant transitions are rejected.
- **Validation error:** `Error::ContractPaused` when pausing an already
  paused contract; `Error::NotPaused` when unpausing an unpaused contract.
- **Storage key:** `DataKey::Paused` (instance); also recorded in
  `Config.paused` and `GlobalConfiguration`.
- **Authorized updater:** Contract administrator or registered administrator
  via `pause(admin, reason)` / `unpause(admin)`.

### Supported assets

- **Purpose:** Assets accepted for payments or settlement.
- **Type:** `Vec<Address>`.
- **Default:** Empty list.
- **Valid range/format:** Valid Soroban asset addresses; duplicates and
  removal of absent entries are rejected.
- **Validation error:** `Error::InvalidAddress` (invalid or duplicate entry).
- **Storage key:** `GlobalConfiguration` under `ConfigKey::GlobalConfig`
  (persistent).
- **Authorized updater:** Contract administrator.

### Supported payment currencies

- **Purpose:** Currencies accepted for clip purchases.
- **Type:** `Vec<Address>`.
- **Default:** Empty list.
- **Valid range/format:** Valid Soroban `Address` values; duplicates and
  removal of absent currencies are rejected.
- **Validation error:** `Error::InvalidAddress`.
- **Storage key:** `DataKey::SupportedCurrencies` (instance).
- **Authorized updater:** Contract administrator via
  `add_currency(admin, currency)` / `remove_currency(admin, currency)`.

### Global configuration

- **Purpose:** Single record aggregating contract-wide operator settings
  (admin, platform fee, marketplace fee, maximum batch-mint size, maximum
  collection size, pause state).
- **Type:** `GlobalConfiguration`.
- **Default:** Absent until written.
- **Valid range/format:** Each field validated per its own rules above.
- **Validation error:** The corresponding field error (`InvalidFee`,
  `InvalidLimit`, `InvalidAddress`, `InvalidURI`).
- **Storage key:** `ConfigKey::GlobalConfig` (persistent).
- **Authorized updater:** Contract administrator via the `chain_config`
  global-configuration update path.

### Config snapshot fields

The `Config` struct stored under `DataKey::Config` (instance) is written
atomically by `set_config(updater, config)`. Fields:

| Field | Type | Default | Valid range | Validation error | Authorized updater |
|---|---|---|---|---|---|
| `owner` | `Address` | None (snapshot absent) | Any `Address`; does not rotate `DataKey::Admin` | — | Administrator via `set_config` |
| `version` | `u32` | None | Any `u32`; not enforced monotonic | — | Administrator via `set_config` |
| `platform_fee_bps` | `u32` | None | `0..=1_000` | `Error::InvalidBasisPoints` | Administrator via `set_config` |
| `default_royalty_bps` | `u32` | None | `0..=10_000`, and `+ platform_fee_bps <= 10_000` | `Error::InvalidBasisPoints`, `Error::TotalDeductionsExceedSalePrice` | Administrator via `set_config` |
| `paused` | `bool` | None | `true`/`false`; does not change live pause state | — | Administrator via `set_config` |
| `max_batch_mint_size` | `u32` | `50` (fallback when absent) | `1..=100` | `Error::InvalidConfig` | Administrator via `set_config` |
| `max_batch_transfer_size` | `u32` | `50` (fallback when absent) | `1..=100` | `Error::InvalidConfig` | Administrator via `set_config` |
| `max_collection_size` | `u32` | None | `1..=100_000` | `Error::InvalidConfig` | Administrator via `set_config` |

## Storage layout

| Storage scope | Key | Value | Notes |
|---|---|---|---|
| Instance | `DataKey::Config` | `Config` | Entire global configuration snapshot. Missing until `set_config` is called. |
| Persistent | `ConfigKey::GlobalConfig` | `GlobalConfiguration` | Dedicated global configuration record used by `chain_config::global_config`. Stores admin, platform fee, marketplace fee, maximum batch-mint size, maximum collection size, and pause state. |
| Instance | `DataKey::Admin` | `Address` | Primary administrator used by config authorization; initialized by `init`. |
| Persistent | `DataKey::Administrator(address)` | `bool` | Additional administrator membership. |
| Instance | `DataKey::DefaultRoyaltyBps` | `u32` | Separate live default royalty; getter fallback is 500 bps. |
| Instance | `DataKey::MaximumRoyaltyBps` | `u32` | Separate live maximum royalty ceiling; getter fallback is 10 000 bps. |
| Instance | `DataKey::PlatformFee` | `u32` | Separate live platform fee; getter fallback is 0 bps. |
| Instance | `DataKey::MarketplaceFee` | `u32` | Separate live marketplace transaction fee (independent of royalties and platform fee); getter fallback is 0 bps. |
| Instance | `DataKey::Treasury` | `Address` | Separate treasury-wallet value; no value is returned until written. |
| Instance | `DataKey::Paused` | `bool` | Separate live pause state; getter fallback is `false`. |
| Instance | `DataKey::SupportedCurrencies` | `Vec<Address>` | Separate supported-currency list; getter fallback is empty. |
| Instance | `DataKey::MaxMetadataSize` | `u32` | Separate metadata-size limit; getter fallback is 102,400 bytes. |

Instance storage is appropriate for contract-wide values. Administrator
membership is keyed per address in persistent storage.

## Update flow

For `set_config`, the contract:

1. Reads the primary administrator from `DataKey::Admin` and checks whether
   `updater` is that administrator or a registered administrator.
2. Requires authorization from `updater`.
3. Validates the fee, royalty, combined deductions, batch sizes, and collection
   size.
4. Writes the new `Config` to `DataKey::Config`.
5. If an old snapshot exists, emits a `cfg_updt` event for each changed field
   (fees, royalty, pause flag, batch sizes, collection size, version, and
   owner). No field-change events are emitted when creating the first snapshot.

As with other contract calls, a failed invocation does not persist a partial
update. A successful update replaces the entire snapshot; callers should read
the current value and preserve fields they do not intend to change.

The separate public configuration operations authorize the administrator and
then update their own storage. Default royalty, platform fee, maximum royalty,
metadata-size, and supported-currency changes emit `cfg_updt` events after a
successful change; pause and unpause use their lifecycle events instead.
Standalone operations do not use `set_config`.

## Validation rules

| Validation | Failure |
|---|---|
| `platform_fee_bps <= 1_000` | `Error::InvalidBasisPoints` |
| `marketplace_fee_bps <= 1_000` | `Error::InvalidBasisPoints` |
| `default_royalty_bps <= 10_000` | `Error::InvalidBasisPoints` |
| `default_royalty_bps <= get_max_royalty_bps()` (direct setter) | `Error::RoyaltyTooHigh` |
| Maximum royalty setter: `bps <= 10_000` | `Error::InvalidBasisPoints` |
| `default_royalty_bps + platform_fee_bps <= 10_000` | `Error::TotalDeductionsExceedSalePrice` |
| `max_batch_mint_size` is from 1 through 100 | `Error::InvalidConfig` |
| `max_batch_transfer_size` is from 1 through 100 | `Error::InvalidConfig` |
| `max_collection_size` is from 1 through 100,000 | `Error::InvalidConfig` |
| Caller is initialized administrator or registered administrator | `Error::NotInitialized` or `Error::UnauthorizedConfigurationUpdate`; caller authorization is also required |
| Metadata-size setter: `size > 0` | `Error::InvalidLimit` |
| Treasury/currency/asset address is valid | `Error::InvalidAddress` |
| Metadata base URI / IPFS gateway is well-formed | `Error::InvalidURI` |
| Fee setters within their basis-point bounds | `Error::InvalidFee` |

There is no additional validation in `set_config` for `owner`, `version`, or
`paused`. The direct default-royalty setter independently accepts 0 through
10,000 bps and returns `Error::InvalidBasisPoints` above that range. Pause
operations return `Error::ContractPaused` if already paused and
`Error::NotPaused` if already unpaused.

## Examples

The following uses the generated Soroban client methods illustratively.

### Read the snapshot

```rust
let snapshot = client.get_config();
match snapshot {
    Some(config) => {
        // Use the saved configuration.
    }
    None => {
        // No Config snapshot has been written yet.
    }
}
```

### Save a valid snapshot

```rust
let config = Config {
    owner: admin.clone(),
    version: 1,
    platform_fee_bps: 250,       // 2.5%
    default_royalty_bps: 500,    // 5%; combined deductions are 7.5%
    paused: false,
    max_batch_mint_size: 50,
    max_batch_transfer_size: 50,
    max_collection_size: 10_000,
};

client.set_config(&admin, &config);
```

### Change one field and preserve the rest

```rust
if let Some(current) = client.get_config() {
    let updated = Config {
        max_batch_mint_size: 25,
        ..current
    };
    client.set_config(&admin, &updated);
}
```

Use `set_default_royalty_bps` or `pause`/`unpause` to change the corresponding
live settings; changing the similarly named field in `Config` alone does not
change those settings.

## Best practices

- Read the current snapshot before changing it and preserve fields not involved
  in the update.
- Keep the combined platform fee and default royalty at or below 10,000 bps.
- Use the dedicated royalty and pause entry points for their live values;
  do not rely on similarly named `Config` fields to update separate storage.
- Do not use `Config.owner` as an administrator rotation mechanism. Verify
  administrator access separately before relying on a new operator address.
- Treat `version` as informational: `set_config` does not enforce monotonic
  changes or tie it to the compile-time contract version.
- Test proposed settings and downstream behavior on testnet before production
  changes, and record successful updates from `cfg_updt` events where
  available.
