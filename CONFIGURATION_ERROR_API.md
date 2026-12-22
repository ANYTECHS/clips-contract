# Configuration Error API Reference

## Overview

The configuration error module (`error_infrastructure::configuration`) provides standardized errors and validation helpers for contract configuration operations.

## Error Types

### ConfigurationError Enum

```rust
#[contracterror]
pub enum ConfigurationError {
    InvalidFee = 210,
    InvalidRoyaltyLimit = 211,
    InvalidBatchSize = 212,
    UnsupportedAsset = 213,
    InvalidConfigurationValue = 214,
    InvalidAddress = 215,
    InvalidURI = 216,
    InvalidLimit = 217,
    UnauthorizedConfigurationUpdate = 218,
}
```

#### Error Codes

| Variant | Code | Description |
|---------|------|-------------|
| `InvalidFee` | 210 | A configured fee is outside the allowed range |
| `InvalidRoyaltyLimit` | 211 | The configured royalty limit is outside the allowed range |
| `InvalidBatchSize` | 212 | The configured batch size exceeds the allowed maximum |
| `UnsupportedAsset` | 213 | The referenced asset is not supported by the contract |
| `InvalidConfigurationValue` | 214 | A configuration value is structurally invalid or out of range |
| `InvalidAddress` | 215 | A configured address is invalid (e.g. contract address or blacklisted) |
| `InvalidURI` | 216 | A configured URI is empty or uses an unsupported protocol |
| `InvalidLimit` | 217 | A configured limit (e.g. collection limit or version) is out of range |
| `UnauthorizedConfigurationUpdate` | 218 | Caller is not authorized to update contract configuration |

## Validation Helper Functions

### ensure_valid_fee

```rust
pub fn ensure_valid_fee(valid: bool) -> Result<(), ConfigurationError>
```

Validates that a fee is acceptable (e.g. within bounds and not excessive).

**Parameters:**
- `valid` — bool indicating whether the fee passes validation

**Returns:**
- `Ok(())` when `valid` is true
- `Err(ConfigurationError::InvalidFee)` when `valid` is false

**Example:**
```rust
use crate::error_infrastructure::ensure_valid_fee;

fn set_mint_fee(fee: i128) -> Result<(), ConfigurationError> {
    ensure_valid_fee(fee >= 0 && fee <= 1_000_000)?;
    // Store fee
    Ok(())
}
```

---

### ensure_valid_royalty_limit

```rust
pub fn ensure_valid_royalty_limit(valid: bool) -> Result<(), ConfigurationError>
```

Validates that a royalty limit is acceptable (e.g. within bounds and not exceeded by configured royalty percentages).

**Parameters:**
- `valid` — bool indicating whether the royalty limit passes validation

**Returns:**
- `Ok(())` when `valid` is true
- `Err(ConfigurationError::InvalidRoyaltyLimit)` when `valid` is false

**Example:**
```rust
use crate::error_infrastructure::ensure_valid_royalty_limit;

fn set_max_royalty(bps: u32) -> Result<(), ConfigurationError> {
    ensure_valid_royalty_limit(bps <= 10_000)?;  // 100%
    // Store royalty limit
    Ok(())
}
```

---

### ensure_valid_batch_size

```rust
pub fn ensure_valid_batch_size(valid: bool) -> Result<(), ConfigurationError>
```

Validates that a batch size is acceptable (e.g. does not exceed the maximum allowed batch transfer size).

**Parameters:**
- `valid` — bool indicating whether the batch size passes validation

**Returns:**
- `Ok(())` when `valid` is true
- `Err(ConfigurationError::InvalidBatchSize)` when `valid` is false

**Example:**
```rust
use crate::error_infrastructure::ensure_valid_batch_size;

fn set_max_batch_size(size: u32) -> Result<(), ConfigurationError> {
    ensure_valid_batch_size(size > 0 && size <= 100)?;
    // Store batch size
    Ok(())
}
```

---

### ensure_supported_asset

```rust
pub fn ensure_supported_asset(
    is_supported: bool,
    _asset: &soroban_sdk::Address,
) -> Result<(), ConfigurationError>
```

Validates that a payment asset is supported by the contract for marketplace and royalty operations.

**Parameters:**
- `is_supported` — bool indicating whether the asset is in the supported list
- `_asset` — the Address of the asset (used for diagnostics and call-site clarity)

**Returns:**
- `Ok(())` when `is_supported` is true
- `Err(ConfigurationError::UnsupportedAsset)` when `is_supported` is false

**Notes:**
- The `_asset` address is not included in the error (which carries no payload)
- Indexers can lookup the error code and surface the asset address from call context
- Improves debugging by making the asset explicit at the call site

**Example:**
```rust
use crate::error_infrastructure::ensure_supported_asset;

fn add_payment_asset(asset: Address) -> Result<(), ConfigurationError> {
    let is_supported = supported_currencies.contains(&asset);
    ensure_supported_asset(is_supported, &asset)?;
    // Register asset for payments
    Ok(())
}
```

---

### ensure_valid_configuration_value

```rust
pub fn ensure_valid_configuration_value(valid: bool) -> Result<(), ConfigurationError>
```

Validates that a configuration value is structurally valid and within range.

This is a catch-all validation function for any configuration parameter that does not fit into the more specific validation categories (fee, royalty limit, batch size, asset).

**Parameters:**
- `valid` — bool indicating whether the configuration value passes validation

**Returns:**
- `Ok(())` when `valid` is true
- `Err(ConfigurationError::InvalidConfigurationValue)` when `valid` is false

**Example:**
```rust
use crate::error_infrastructure::ensure_valid_configuration_value;

fn set_collection_name(name: &str) -> Result<(), ConfigurationError> {
    ensure_valid_configuration_value(!name.is_empty() && name.len() <= 256)?;
    // Store collection name
    Ok(())
}
```

---

## Error Constructors

Each `ConfigurationError` variant has a const constructor for consistency:

```rust
impl ConfigurationError {
    pub const fn invalid_fee() -> Self { ConfigurationError::InvalidFee }
    pub const fn invalid_royalty_limit() -> Self { ConfigurationError::InvalidRoyaltyLimit }
    pub const fn invalid_batch_size() -> Self { ConfigurationError::InvalidBatchSize }
    pub const fn unsupported_asset() -> Self { ConfigurationError::UnsupportedAsset }
    pub const fn invalid_configuration_value() -> Self { ConfigurationError::InvalidConfigurationValue }
}
```

## Helper Methods

### code()

```rust
pub const fn code(self) -> u32
```

Returns the unique numeric error code (210–218).

**Example:**
```rust
let error = ConfigurationError::InvalidFee;
assert_eq!(error.code(), 210);
```

### name()

```rust
pub const fn name(self) -> &'static str
```

Returns the machine-readable error name.

**Example:**
```rust
let error = ConfigurationError::InvalidFee;
assert_eq!(error.name(), "InvalidFee");
```

### from_code()

```rust
pub const fn from_code(code: u32) -> Option<Self>
```

Decodes a `ConfigurationError` from a numeric code. Used for roundtrip serialization.

**Example:**
```rust
let error = ConfigurationError::from_code(210);
assert_eq!(error, Some(ConfigurationError::InvalidFee));

let error = ConfigurationError::from_code(999);
assert_eq!(error, None);
```

## Type Conversions

### Into crate::types::Error

Configuration errors automatically convert to the top-level contract `Error` type:

```rust
impl From<ConfigurationError> for crate::types::Error {
    fn from(err: ConfigurationError) -> Self {
        err.to_error()
    }
}
```

**Conversion Mapping:**

| ConfigurationError | Maps to crate::types::Error |
|-------------------|---------------------------|
| InvalidFee | InvalidFee |
| InvalidRoyaltyLimit | InvalidBasisPoints |
| InvalidBatchSize | InvalidConfig |
| UnsupportedAsset | UnsupportedAsset |
| InvalidConfigurationValue | InvalidConfig |
| InvalidAddress | InvalidAddress |
| InvalidURI | InvalidURI |
| InvalidLimit | InvalidLimit |
| UnauthorizedConfigurationUpdate | UnauthorizedConfigurationUpdate |

**Example:**
```rust
use crate::error_infrastructure::ConfigurationError;

fn update_config() -> Result<(), crate::types::Error> {
    // Returns ConfigurationError, converted to crate::types::Error via From
    ensure_valid_fee(false).map_err(Into::into)
}
```

## Usage Patterns

### Single Configuration Check

```rust
use crate::error_infrastructure::ensure_valid_fee;

fn set_fee(fee: i128) -> Result<(), ConfigurationError> {
    ensure_valid_fee(fee > 0 && fee <= MAX_FEE)?;
    // Apply fee
    Ok(())
}
```

### Multiple Configuration Checks

```rust
use crate::error_infrastructure::{
    ensure_valid_fee,
    ensure_valid_royalty_limit,
    ensure_valid_batch_size,
    ConfigurationError,
};

fn update_all_config(
    fee: i128,
    royalty_bps: u32,
    batch_size: u32,
) -> Result<(), ConfigurationError> {
    ensure_valid_fee(fee > 0 && fee <= MAX_FEE)?;
    ensure_valid_royalty_limit(royalty_bps <= 10_000)?;
    ensure_valid_batch_size(batch_size > 0 && batch_size <= 100)?;
    
    // Apply all configuration changes
    Ok(())
}
```

### Conditional Asset Validation

```rust
use crate::error_infrastructure::{ensure_supported_asset, ConfigurationError};

fn add_payment_currency(asset: Address) -> Result<(), ConfigurationError> {
    let is_valid = validate_stellar_asset(&asset);
    let is_in_registry = !supported_assets.contains(&asset);
    
    ensure_supported_asset(is_valid && is_in_registry, &asset)?;
    
    // Register the asset
    supported_assets.insert(asset);
    Ok(())
}
```

### Error Conversion to Top-Level Type

```rust
use crate::error_infrastructure::ConfigurationError;
use crate::types::Error;

fn check_config() -> Result<(), Error> {
    // Explicit conversion using Into trait
    ensure_valid_fee(false).map_err(|e| Error::from(e))?;
    Ok(())
}
```

## Registry Integration

All configuration errors are documented in the centralized error registry:

```rust
// In error_infrastructure/registry.rs
pub static ERROR_CODES: &'static [ErrorCode] = &[
    // ... other errors ...
    
    // ── configuration (210–214) ──────────────────────────────────────────────
    ErrorCode {
        module: "configuration",
        name: "InvalidFee",
        code: 210,
        description: "A configured fee is outside the allowed range.",
    },
    // ... more configuration errors ...
];
```

## Testing

All validation helpers are thoroughly tested:

```rust
#[test]
fn ensure_valid_fee_passes_for_valid_fee() {
    assert!(ensure_valid_fee(true).is_ok());
}

#[test]
fn ensure_valid_fee_returns_standardized_error() {
    assert_eq!(
        ensure_valid_fee(false),
        Err(ConfigurationError::InvalidFee)
    );
}
```

## Module Exports

The helpers are exported from the error infrastructure module:

```rust
// In error_infrastructure/mod.rs
pub use configuration::{
    ensure_supported_asset,
    ensure_valid_batch_size,
    ensure_valid_configuration_value,
    ensure_valid_fee,
    ensure_valid_royalty_limit,
    ConfigurationError,
};
```

**Import Pattern:**
```rust
use crate::error_infrastructure::{
    ConfigurationError,
    ensure_valid_fee,
    ensure_valid_royalty_limit,
    ensure_valid_batch_size,
    ensure_supported_asset,
    ensure_valid_configuration_value,
};
```

## Module Information

- **Module**: `crate::error_infrastructure::configuration`
- **Primary File**: `clips_nft/src/error_infrastructure/configuration.rs`
- **Error Code Block**: 210–218
- **Issue**: #983 (configuration errors)
- **Registry**: `error_infrastructure/registry.rs`

## Related Issues

- **#981**: Centralized error registry (codes_for_module, error_code, name_for)
- **#1379**: Reusable validation error helpers (ensure_* pattern)
- **#983**: Configuration errors (this implementation)
