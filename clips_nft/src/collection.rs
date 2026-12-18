//! NFT collection storage.
//!
//! Stores NFT collection information including name and symbol.
//!
//! # Storage
//! Key: `DataKey::CollectionInfo` (instance storage)

use soroban_sdk::{contracttype, Env, String};

use crate::types::DataKey;

/// Collection metadata: display name and symbol.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CollectionInfo {
    pub name: String,
    pub symbol: String,
}

/// Save collection info. Overwrites any existing value (also used for updates).
pub fn set_collection_info(env: &Env, info: &CollectionInfo) {
    env.storage().instance().set(&DataKey::CollectionInfo, info);
}

/// Return the stored collection info, or `None` if not set.
pub fn get_collection_info(env: &Env) -> Option<CollectionInfo> {
    env.storage().instance().get(&DataKey::CollectionInfo)
}

/// Update collection info.
///
/// Collection info is a single instance-storage record, so updating replaces
/// the previously stored value.
pub fn update_collection_info(env: &Env, info: &CollectionInfo) {
    set_collection_info(env, info);
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::Env;

    #[test]
    fn collection_info_can_be_saved_read_and_updated() {
        let env = Env::default();

        assert_eq!(get_collection_info(&env), None);

        let initial = CollectionInfo {
            name: String::from_str(&env, "ClipCash"),
            symbol: String::from_str(&env, "CLIP"),
        };
        set_collection_info(&env, &initial);
        assert_eq!(get_collection_info(&env), Some(initial));

        let updated = CollectionInfo {
            name: String::from_str(&env, "ClipCash Clips"),
            symbol: String::from_str(&env, "CLIPS"),
        };
        update_collection_info(&env, &updated);
        assert_eq!(get_collection_info(&env), Some(updated));
    }
}
