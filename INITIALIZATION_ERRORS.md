# Contract Initialization Error Definitions

## Overview

This document describes the standardized error types for contract initialization operations in the ClipCash NFT contract. These errors are defined in the centralized error infrastructure and provide consistent, predictable failure modes for initialization workflows.

## Error Variants

### ContractAlreadyInitialized (Code 200)
**When**: Raised when attempting to initialize a contract that has already been initialized.

**Cause**: The contract initialization function (`initialize`) was called on a contract state that already contains valid initialization data.

**Usage**:
```rust
if is_initialized() {
    return Err(InitializationError::ContractAlreadyInitialized);
}
```

**Client Handling**: This error indicates a programming error or attempted replay attack. Clients should:
- Skip initialization if the contract is already initialized
- Log the incident for audit purposes
- Reject the initialization request

---

### ContractNotInitialized (Code 201)
**When**: Raised when attempting to use contract entry points before initialization is complete.

**Cause**: A contract function that requires initialization was called on an uninitialized contract state.

**Usage**:
```rust
if !is_initialized() {
    return Err(InitializationError::ContractNotInitialized);
}
```

**Client Handling**: Clients should:
- Call the initialization function before any other operations
- Catch this error to detect contracts in uninitialized state
- Display a user-friendly message directing the user to initialize first

---

### InvalidInitializationParameters (Code 202)
**When**: Raised when initialization parameters are malformed, out of range, or otherwise invalid.

**Cause**: The initialization parameters (e.g., fee percentages, batch sizes, limits) fall outside acceptable ranges or violate constraints.

**Example Invalid Cases**:
- Fee percentage > 100% or < 0%
- Batch size limit is 0 or exceeds maximum
- Royalty limit is negative or exceeds 100%
- Decimal precision is invalid

**Usage**:
```rust
if fee_percent > 100 || fee_percent < 0 {
    return Err(InitializationError::InvalidInitializationParameters);
}
```

**Client Handling**: Clients should:
- Validate all parameters before calling initialize
- Display validation errors to users with specific guidance
- Provide default or recommended values
- Log parameter values for debugging

---

### MissingAdministrator (Code 203)
**When**: Raised when initialization is attempted without specifying a valid administrator address.

**Cause**: The administrator parameter is missing, empty, or the zero address.

**Usage**:
```rust
if admin_address.is_empty() || admin_address == Address::zero() {
    return Err(InitializationError::MissingAdministrator);
}
```

**Client Handling**: Clients should:
- Require an administrator address as a mandatory initialization parameter
- Validate that the address is non-empty and not the zero address
- Display an error message indicating administrator is required
- Use multi-sig or verified admin setup in production

---

### InvalidInitialConfig (Code 204)
**When**: Raised when the overall initial configuration is invalid and cannot be applied.

**Cause**: The configuration as a whole violates constraints, has conflicting settings, or references invalid resources.

**Example Invalid Cases**:
- Configuration references unsupported payment assets
- Configuration has circular dependencies or conflicts
- Configuration missing required fields
- Configuration exceeds resource limits

**Usage**:
```rust
if !config.is_valid() {
    return Err(InitializationError::InvalidInitialConfig);
}
```

**Client Handling**: Clients should:
- Perform comprehensive config validation before initialization
- Check interdependencies between config parameters
- Log the specific invalid aspect for debugging
- Provide structured error details about which parts are invalid

---

## Error Codes Reference

| Variant | Code | Module |
|---------|------|--------|
| ContractAlreadyInitialized | 200 | initialization |
| ContractNotInitialized | 201 | initialization |
| InvalidInitializationParameters | 202 | initialization |
| MissingAdministrator | 203 | initialization |
| InvalidInitialConfig | 204 | initialization |

Error codes 200–204 are reserved for the `initialization` module. See `error_infrastructure::registry` for the complete centralized error registry.

## Implementation

**Location**: `src/error_infrastructure/initialization.rs`

**Type Definition**:
```rust
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum InitializationError {
    ContractAlreadyInitialized = 200,
    ContractNotInitialized = 201,
    InvalidInitializationParameters = 202,
    MissingAdministrator = 203,
    InvalidInitialConfig = 204,
}
```

**Type Alias**:
```rust
pub type InitializationResult = Result<(), InitializationError>;
```

## Working with InitializationError

### Getting Error Details
```rust
let error = InitializationError::ContractNotInitialized;
let code: u32 = error.code();              // 201
let name: &str = error.name();             // "ContractNotInitialized"
let module: &str = InitializationError::MODULE; // "initialization"
```

### Decoding Error Codes
```rust
if let Some(error) = InitializationError::from_code(201) {
    // error == InitializationError::ContractNotInitialized
}
```

### Result Type Usage
```rust
use crate::errors::InitializationResult;

fn initialize(admin: Address, config: Config) -> InitializationResult {
    validate_admin(admin)?;
    validate_config(&config)?;
    // ... initialization logic ...
    Ok(())
}
```

### Pattern Matching
```rust
match initialize(admin, config) {
    Ok(()) => { /* success */ },
    Err(InitializationError::ContractAlreadyInitialized) => {
        // Handle re-initialization attempt
    },
    Err(InitializationError::ContractNotInitialized) => {
        // Handle uninitialized contract
    },
    Err(InitializationError::InvalidInitializationParameters) => {
        // Handle invalid parameters
    },
    Err(InitializationError::MissingAdministrator) => {
        // Handle missing admin
    },
    Err(InitializationError::InvalidInitialConfig) => {
        // Handle invalid config
    },
}
```

## Testing

The initialization error module includes comprehensive unit tests:

- **Code uniqueness**: All error codes are unique within the 200–204 range
- **Name uniqueness**: All error names are unique and non-empty
- **Roundtrip serialization**: All errors encode/decode correctly
- **Variant presence**: All 5 required variants are present
- **Module identity**: Module name constant is correctly set
- **Unknown codes**: Unknown codes safely return `None`

Run tests with:
```bash
cargo test --lib error_infrastructure::initialization
```

## Related Modules

- **`error_infrastructure::configuration`** (codes 210–214) - Configuration errors
- **`error_infrastructure::validation`** (codes 220–225) - Validation errors
- **`error_infrastructure::marketplace`** (codes 260–263) - Marketplace errors
- **`error_infrastructure::registry`** - Centralized error code registry

## Checklist for Integration

When using `InitializationError` in initialization logic:

- [ ] Import from `crate::errors` or `crate::error_infrastructure`
- [ ] Use `InitializationResult` type alias for return types
- [ ] Check for already-initialized state → `ContractAlreadyInitialized`
- [ ] Validate administrator parameter → `MissingAdministrator`
- [ ] Validate all parameters → `InvalidInitializationParameters`
- [ ] Validate overall configuration → `InvalidInitialConfig`
- [ ] Add guards to other functions to check initialization → `ContractNotInitialized`
- [ ] Include error handling tests for each initialization error variant
- [ ] Document specific parameter constraints in function comments

---

**Last Updated**: December 2024  
**Status**: Production Ready  
**Module Block**: 200–204 (initialization)
