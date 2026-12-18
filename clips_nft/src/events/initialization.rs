//! Contract initialization event under the centralized `events` namespace.
//!
//! # Topic
//! - `"ctr_init"` — the contract was successfully initialized.

pub use crate::types::ContractInitializedEvent;

use soroban_sdk::{Address, Env};

use crate::event_topics::TOPIC_CONTRACT_INITIALIZED;

/// Publish the successful initialization event after contract state is stored.
pub fn emit_contract_initialized(env: &Env, owner: &Address, timestamp: u64, version: u32) {
    env.events().publish(
        (TOPIC_CONTRACT_INITIALIZED,),
        ContractInitializedEvent {
            owner: owner.clone(),
            timestamp,
            version,
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ClipsNftContract, ClipsNftContractClient};
    use soroban_sdk::{
        testutils::{Address as _, Events, Ledger},
        xdr::ContractEventBody,
        Env, Symbol, TryFromVal,
    };

    #[test]
    fn successful_init_emits_owner_timestamp_and_version() {
        let env = Env::default();
        let contract_id = env.register(ClipsNftContract, ());
        let client = ClipsNftContractClient::new(&env, &contract_id);
        let owner = Address::generate(&env);
        let timestamp = 1_700_000_000;
        env.ledger().set_timestamp(timestamp);

        client.init(&owner).unwrap();

        let events = env.events().all().events();
        assert_eq!(events.len(), 1);
        let event = &events[0];
        if let ContractEventBody::V0(v0) = &event.body {
            assert_eq!(
                Symbol::try_from_val(&env, &v0.topics[0]).unwrap(),
                TOPIC_CONTRACT_INITIALIZED
            );
            let payload = ContractInitializedEvent::try_from_val(&env, &v0.data).unwrap();
            assert_eq!(payload.owner, owner);
            assert_eq!(payload.timestamp, timestamp);
            assert_eq!(payload.version, crate::storage_constants::CONTRACT_VERSION);
        }
    }
}
