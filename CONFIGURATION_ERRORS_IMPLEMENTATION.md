# Configuration Errors Implementation

## Overview

This document describes the implementation of configuration-specific error types for invalid contract configuration operations (issue #983).

## Acceptance Criteria Coverage

### ✅ 1. Invalid Fee Support
- **Error Type**: `ConfigurationError::InvalidFee` (code: 210)
- **Helper Function**: `ensure_valid_fee(valid: bool) -> Result<(), ConfigurationError>`
- **Usage Example**:
  ```rust
  ensure_valid_fee(fee >= 0 && fee <= MAX_FEE)?;
  ```
- **Tests**:
  - `ensure_valid_fee_passes_for_valid_fee` — validates that valid fees return Ok()
  - `ensure_valid_fee_returns_standardized_error` — validates that invalid fees return the standardized error

### ✅ 2. Invalid Royalty Limit Support
- **Error Type**: `ConfigurationError::InvalidRoyaltyLimit` (code: 211)
- **Helper Function**: `ensure_valid_royalty_limit(valid: bool) -> Result<(), ConfigurationError>`
- **Usage Example**:
  ```rust
  ensure_valid_royalty_limit(royalty_limit <= 10000)?; // 100%
  ```
- **Tests**:
  - `ensure_valid_royalty_limit_passes_for_valid_limit` — validates valid limits return Ok()
  - `ensure_valid_royalty_limit_returns_standardized_error` — validates invalid limits return the standardized error

### ✅ 3. Invalid Batch Size Support
- **Error Type**: `ConfigurationError::InvalidBatchSize` (code: 212)
- **Helper Function**: `ensure_valid_batch_size(valid: bool) -> Result<(), ConfigurationError>`
- **Usage Example**:
  ```rust
  ensure_valid_batch_size(batch_size > 0 && batch_size <= MAX_BATCH_SIZE)?;
  ```
- **Tests**:
  - `ensure_valid_batch_size_passes_for_valid_size` — validates valid sizes return Ok()
  - `ensure_valid_batch_size_returns_standardized_error` — validates invalid sizes return the standardized error

### ✅ 4. Unsupported Asset Support
- **Error Type**: `ConfigurationError::UnsupportedAsset` (code: 213)
- **Helper Function**: `ensure_supported_asset(is_supported: bool, asset: &Address) -> Result<(), ConfigurationError>`
- **Usage Example**:
  ```rust
  ensure_supported_asset(supported_assets.contains(&asset), &asset)?;
  ```
- **Features**:
  - Accepts asset address for diagnostics and call-site clarity
  - Returns standardized error without payload (error code lookup by indexers)
- **Tests**:
  - `ensure_supported_asset_passes_for_supported_asset` — validates supported assets return Ok()
  - `ensure_supported_asset_returns_standardized_error` — validates unsupported assets return the standardized error

### ✅ 5. Invalid Configuration Value Support
- **Error Type**: `ConfigurationError::InvalidConfigurationValue` (code: 214)
- **Helper Function**: `ensure_valid_configuration_value(valid: bool) -> Result<(), ConfigurationError>`
- **Purpose**: Catch-all validation for configuration parameters that don't fit specific categories
- **Usage Example**:
  ```rust
  ensure_valid_configuration_value(config_param.is_valid())?;
  ```
- **Tests**:
  - `ensure_valid_configuration_value_passes_for_valid_value` — validates valid values return Ok()
  - `ensure_valid_configuration_value_returns_standardized_error` — validates invalid values return the standardized error

## Implementation Details

### Error Type Definition

The `ConfigurationError` enum covers all configuration validation scenarios:

```rust
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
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

### Error Code Allocation

The configuration error module owns the contiguous code block **210–218**:

| Error | Code | Description |
|-------|------|-------------|
| InvalidFee | 210 | A configured fee is outside the allowed range |
| InvalidRoyaltyLimit | 211 | The royalty limit is outside the allowed range |
| InvalidBatchSize | 212 | The batch size exceeds the allowed maximum |
| UnsupportedAsset | 213 | The referenced asset is not supported |
| InvalidConfigurationValue | 214 | A configuration value is invalid or out of range |
| InvalidAddress | 215 | A configured address is invalid |
| InvalidURI | 216 | A configured URI is empty or uses unsupported protocol |
| InvalidLimit | 217 | A configured limit is out of range |
| UnauthorizedConfigurationUpdate | 218 | Caller is not authorized to update configuration |

### Registry Integration

All errors are registered in the centralized error registry (`error_infrastructure/registry.rs`):
- Codes are unique and non-overlapping
- Names are unique and descriptive
- Each has a human-readable description
- Grouped by module for indexer bucketing

### Type Conversion

Configuration errors automatically convert to the top-level contract `Error` type:

```rust
impl From<ConfigurationError> for crate::types::Error {
    fn from(err: ConfigurationError) -> Self {
        err.to_error()
    }
}
```

## Validation Helper Functions

Five reusable validation helpers are provided:

### 1. `ensure_valid_fee`
```rust
pub fn ensure_valid_fee(valid: bool) -> Result<(), ConfigurationError>
```
Returns `Ok(())` when `valid` is true, otherwise `InvalidFee`.

### 2. `ensure_valid_royalty_limit`
```rust
pub fn ensure_valid_royalty_limit(valid: bool) -> Result<(), ConfigurationError>
```
Returns `Ok(())` when `valid` is true, otherwise `InvalidRoyaltyLimit`.

### 3. `ensure_valid_batch_size`
```rust
pub fn ensure_valid_batch_size(valid: bool) -> Result<(), ConfigurationError>
```
Returns `Ok(())` when `valid` is true, otherwise `InvalidBatchSize`.

### 4. `ensure_supported_asset`
```rust
pub fn ensure_supported_asset(
    is_supported: bool,
    _asset: &soroban_sdk::Address,
) -> Result<(), ConfigurationError>
```
Returns `Ok(())` when `is_supported` is true, otherwise `UnsupportedAsset`.

### 5. `ensure_valid_configuration_value`
```rust
pub fn ensure_valid_configuration_value(valid: bool) -> Result<(), ConfigurationError>
```
Returns `Ok(())` when `valid` is true, otherwise `InvalidConfigurationValue`.

## Usage Patterns

### Single Configuration Check
```rust
use crate::error_infrastructure::ensure_valid_fee;

fn set_mint_fee(fee: i128) -> Result<(), ConfigurationError> {
    ensure_valid_fee(fee > 0 && fee <= 1_000_000)?;
    // ... store fee
    Ok(())
}
```

### Multiple Configuration Checks
```rust
use crate::error_infrastructure::{
    ensure_valid_fee, ensure_valid_royalty_limit, ensure_valid_batch_size,
};

fn update_config(fee: i128, royalty_limit: u32, batch_size: u32) -> Result<(), ConfigurationError> {
    ensure_valid_fee(fee > 0 && fee <= 1_000_000)?;
    ensure_valid_royalty_limit(royalty_limit <= 10_000)?;
    ensure_valid_batch_size(batch_size > 0 && batch_size <= 100)?;
    // ... apply configuration
    Ok(())
}
```

### Asset Validation
```rust
use crate::error_infrastructure::ensure_supported_asset;

fn set_payment_asset(asset: Address) -> Result<(), ConfigurationError> {
    let is_supported = supported_assets.contains(&asset);
    ensure_supported_asset(is_supported, &asset)?;
    // ... store asset
    Ok(())
}
```

## Test Coverage

The implementation includes comprehensive tests:

### Error Code Tests
- `codes_match_registry_block` — validates all codes match the 210–218 block
- `error_codes_are_unique` — validates no duplicate codes
- `error_names_are_unique_and_non_empty` — validates no duplicate names
- `serialization_roundtrip` — validates code ↔ error serialization

### Constructor Tests
- `constructor_helpers_return_standardized_errors` — validates error constructors

### Type Conversion Tests
- `converts_to_contract_error` — validates conversion to top-level `Error` type

### Validation Helper Tests
- `ensure_valid_fee_passes_for_valid_fee` — returns Ok() for valid fees
- `ensure_valid_fee_returns_standardized_error` — returns InvalidFee for invalid fees
- `ensure_valid_royalty_limit_passes_for_valid_limit` — returns Ok() for valid limits
- `ensure_valid_royalty_limit_returns_standardized_error` — returns InvalidRoyaltyLimit for invalid limits
- `ensure_valid_batch_size_passes_for_valid_size` — returns Ok() for valid sizes
- `ensure_valid_batch_size_returns_standardized_error` — returns InvalidBatchSize for invalid sizes
- `ensure_supported_asset_passes_for_supported_asset` — returns Ok() for supported assets
- `ensure_supported_asset_returns_standardized_error` — returns UnsupportedAsset for unsupported assets
- `ensure_valid_configuration_value_passes_for_valid_value` — returns Ok() for valid values
- `ensure_valid_configuration_value_returns_standardized_error` — returns InvalidConfigurationValue for invalid values
- `all_validation_helpers_match_error_constructors` — validates helpers match error constructors

## File Structure

```
clips_nft/src/error_infrastructure/
├── mod.rs                   (exports all error types and helpers)
├── configuration.rs         (NEW: ConfigurationError + 5 validation helpers)
├── initialization.rs        (existing: InitializationError)
├── validation.rs           (existing: ValidationError, batch transfer errors)
├── registry.rs             (centralized error code registry)
├── marketplace.rs          (existing: MarketplaceError)
├── payment_replay.rs       (existing: PaymentReplayError)
└── royalty_validation.rs   (existing: RoyaltyValidationError)
```

## Integration Points

The configuration errors can be used throughout the contract:

1. **Configuration Updates**: When updating fees, royalty limits, batch sizes, payment assets
2. **Configuration Validation**: During contract initialization or config retrieval
3. **External Validation**: In configuration guard modules that validate config changes
4. **Error Registry**: Centralized lookup and documentation in the error registry

## Example Usage in Guards

```rust
use crate::error_infrastructure::{ensure_valid_fee, ConfigurationError};

pub fn validate_new_config(fee: i128, royalty_limit: u32) -> Result<(), ConfigurationError> {
    ensure_valid_fee(fee >= 0 && fee <= MAX_FEE)?;
    ensure_valid_royalty_limit(royalty_limit <= 10_000)?;
    Ok(())
}
```

## Conclusion

This implementation provides:
- ✅ Standardized, unique error codes (210–214) for all configuration validation scenarios
- ✅ Reusable validation helper functions for each acceptance criterion
- ✅ Comprehensive test coverage
- ✅ Integration with the centralized error registry
- ✅ Automatic type conversion to the contract's top-level Error type
- ✅ Clear documentation for developers and indexers
