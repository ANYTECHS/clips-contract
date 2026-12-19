//! Validation of parameters supplied when initializing the contract.

use soroban_sdk::{contracttype, Address, Env, String};

use crate::storage_constants::{
    MAX_COLLECTION_NAME_BYTES, MAX_COLLECTION_SYMBOL_BYTES, MAX_PLATFORM_FEE_BPS,
    MAX_ROYALTY_BPS,
};
use crate::types::Error;

/// All persisted contract initialization values.
#[contracttype]
#[derive(Clone)]
pub struct InitializationParams {
    pub owner: Address,
    pub royalty_percentage_bps: u32,
    pub platform_fee_bps: u32,
    pub collection_name: String,
    pub collection_symbol: String,
}

/// Validate the owner address before initialization.
pub fn validate_owner_address(env: &Env, owner: &Address) -> Result<(), Error> {
    if *owner == env.current_contract_address() {
        return Err(Error::InvalidAddress);
    }
    if crate::blacklist::is_blacklisted(env, owner) {
        return Err(Error::InvalidAddress);
    }
    Ok(())
}

/// Validate a royalty percentage in basis points.
pub fn validate_initial_royalty_percentage(royalty_percentage_bps: u32) -> Result<(), Error> {
    if royalty_percentage_bps > MAX_ROYALTY_BPS {
        return Err(Error::InvalidBasisPoints);
    }
    Ok(())
}

/// Validate a platform fee in basis points.
pub fn validate_initial_platform_fee(platform_fee_bps: u32) -> Result<(), Error> {
    if platform_fee_bps > MAX_PLATFORM_FEE_BPS {
        return Err(Error::InvalidFee);
    }
    Ok(())
}

/// Validate the collection name.
pub fn validate_collection_name(name: &String) -> Result<(), Error> {
    if name.is_empty() || name.len() > MAX_COLLECTION_NAME_BYTES {
        return Err(Error::InvalidCollectionName);
    }
    Ok(())
}

/// Validate the collection symbol.
pub fn validate_collection_symbol(symbol: &String) -> Result<(), Error> {
    if symbol.is_empty() || symbol.len() > MAX_COLLECTION_SYMBOL_BYTES {
        return Err(Error::InvalidCollectionSymbol);
    }
    Ok(())
}

/// Validate every initialization parameter before any storage write occurs.
pub fn validate_initialization(
    env: &Env,
    params: &InitializationParams,
) -> Result<(), Error> {
    validate_owner_address(env, &params.owner)?;
    validate_initial_royalty_percentage(params.royalty_percentage_bps)?;
    validate_initial_platform_fee(params.platform_fee_bps)?;

    crate::transaction_deduction_validator::validate_total_deduction_bps(
        params.royalty_percentage_bps,
        params.platform_fee_bps,
    )?;

    validate_collection_name(&params.collection_name)?;
    validate_collection_symbol(&params.collection_symbol)?;
    Ok(())
}

/// Descriptive alias for callers that use the "parameters" naming convention.
pub fn validate_initialization_parameters(
    env: &Env,
    params: &InitializationParams,
) -> Result<(), Error> {
    validate_initialization(env, params)
}

/// Alias for the shorter "params" naming convention.
pub fn validate_initialization_params(
    env: &Env,
    params: &InitializationParams,
) -> Result<(), Error> {
    validate_initialization(env, params)
}

/// Validate initialization values without requiring an allocation.
pub fn validate_initialization_values(
    env: &Env,
    owner: &Address,
    royalty_percentage_bps: u32,
    platform_fee_bps: u32,
    collection_name: &String,
    collection_symbol: &String,
) -> Result<(), Error> {
    validate_owner_address(env, owner)?;
    validate_initial_royalty_percentage(royalty_percentage_bps)?;
    validate_initial_platform_fee(platform_fee_bps)?;
    crate::transaction_deduction_validator::validate_total_deduction_bps(
        royalty_percentage_bps,
        platform_fee_bps,
    )?;
    validate_collection_name(collection_name)?;
    validate_collection_symbol(collection_symbol)
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    fn valid_params(env: &Env) -> InitializationParams {
        InitializationParams {
            owner: Address::generate(env),
            royalty_percentage_bps: 500,
            platform_fee_bps: 100,
            collection_name: String::from_str(env, "Clip Collection"),
            collection_symbol: String::from_str(env, "CLIP"),
        }
    }

    #[test]
    fn accepts_valid_initialization_parameters() {
        let env = Env::default();
        assert!(validate_initialization(&env, &valid_params(&env)).is_ok());
    }

    #[test]
    fn rejects_contract_owner_address() {
        let env = Env::default();
        let mut params = valid_params(&env);
        params.owner = env.current_contract_address();
        assert_eq!(
            validate_initialization(&env, &params),
            Err(Error::InvalidAddress)
        );
    }

    #[test]
    fn rejects_invalid_royalty_and_platform_fee() {
        let env = Env::default();
        let mut params = valid_params(&env);
        params.royalty_percentage_bps = MAX_ROYALTY_BPS + 1;
        assert_eq!(
            validate_initialization(&env, &params),
            Err(Error::InvalidBasisPoints)
        );

        params = valid_params(&env);
        params.platform_fee_bps = MAX_PLATFORM_FEE_BPS + 1;
        assert_eq!(
            validate_initialization(&env, &params),
            Err(Error::InvalidFee)
        );
    }

    #[test]
    fn rejects_empty_or_oversized_collection_fields() {
        let env = Env::default();
        let mut params = valid_params(&env);
        params.collection_name = String::from_str(&env, "");
        assert_eq!(
            validate_initialization(&env, &params),
            Err(Error::InvalidCollectionName)
        );

        params = valid_params(&env);
        params.collection_name = String::from_str(
            &env,
            "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
        );
        assert_eq!(
            validate_initialization(&env, &params),
            Err(Error::InvalidCollectionName)
        );

        params = valid_params(&env);
        params.collection_symbol = String::from_str(&env, "");
        assert_eq!(
            validate_initialization(&env, &params),
            Err(Error::InvalidCollectionSymbol)
        );

        params = valid_params(&env);
        params.collection_symbol =
            String::from_str(&env, "XXXXXXXXXXXXXXXXX");
        assert_eq!(
            validate_initialization(&env, &params),
            Err(Error::InvalidCollectionSymbol)
        );
    }

    #[test]
    fn accepts_collection_symbol_at_maximum_length() {
        let env = Env::default();
        let mut params = valid_params(&env);
        params.collection_symbol =
            String::from_str(&env, "XXXXXXXXXXXXXXXX");
        assert!(validate_initialization(&env, &params).is_ok());
    }
}
