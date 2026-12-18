//! Royalty payment history storage.
//!
//! Resolves #1167: store royalty payments and retrieve payment history.
//!
//! Tracks royalty payment records per token. Each entry captures the
//! recipient, amount, and ledger timestamp at the time of payment.
//!
//! Resolves #1542: per-recipient royalty payment history.
//!
//! # Storage
//! Key: `DataKey::RoyaltyHistory(token_id)` (persistent storage)
//! Key: `DataKey::RecipientRoyaltyHistory(recipient)` (persistent storage)
//! Key: `DataKey::RoyaltyPaymentCounter` (persistent storage)

use soroban_sdk::{contracttype, Address, Env, Vec};

use crate::types::{DataKey, RoyaltyPayment, TokenId};

/// A single royalty payment record stored in a recipient's history.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RoyaltyPaymentRecord {
    pub token_id: TokenId,
    pub recipient: Address,
    pub amount: i128,
    pub asset: Address,
    pub timestamp: u64,
    pub payment_id: u64,
}

/// Append a royalty payment record for the given token.
pub fn record_royalty_payment(
    env: &Env,
    token_id: TokenId,
    recipient: Address,
    amount: i128,
    timestamp: u64,
) {
    let mut history = get_royalty_history(env, token_id);
    history.push_back(RoyaltyPayment {
        token_id,
        recipient,
        amount,
        timestamp,
    });
    env.storage()
        .persistent()
        .set(&DataKey::RoyaltyHistory(token_id), &history);
}

/// Return all royalty payment records for a token (empty if none recorded).
pub fn get_royalty_history(env: &Env, token_id: TokenId) -> Vec<RoyaltyPayment> {
    env.storage()
        .persistent()
        .get(&DataKey::RoyaltyHistory(token_id))
        .unwrap_or_else(|| Vec::new(env))
}

/// Store a royalty payment in the recipient's history and return its payment id.
///
/// The global payment counter is incremented for each stored payment, and the
/// resulting id is assigned to the record.
pub fn store_payment(
    env: &Env,
    token_id: TokenId,
    recipient: Address,
    amount: i128,
    asset: Address,
    timestamp: u64,
) -> u64 {
    let payment_id = next_payment_id(env);

    let record = RoyaltyPaymentRecord {
        token_id,
        recipient: recipient.clone(),
        amount,
        asset,
        timestamp,
        payment_id,
    };

    let mut history = get_payment_history(env, recipient.clone());
    history.push_back(record);
    env.storage()
        .persistent()
        .set(&DataKey::RecipientRoyaltyHistory(recipient), &history);

    payment_id
}

/// Return all royalty payment records for a recipient (empty if none recorded).
pub fn get_payment_history(env: &Env, recipient: Address) -> Vec<RoyaltyPaymentRecord> {
    env.storage()
        .persistent()
        .get(&DataKey::RecipientRoyaltyHistory(recipient))
        .unwrap_or_else(|| Vec::new(env))
}

/// Return a paginated slice of a recipient's royalty payment history.
///
/// `offset` is the number of records to skip and `limit` is the maximum number
/// of records to return. Out-of-range offsets yield an empty vector.
pub fn get_payment_history_paginated(
    env: &Env,
    recipient: Address,
    offset: u32,
    limit: u32,
) -> Vec<RoyaltyPaymentRecord> {
    let history = get_payment_history(env, recipient);
    let total = history.len();

    if offset >= total || limit == 0 {
        return Vec::new(env);
    }

    let end = core::cmp::min(offset.saturating_add(limit), total);
    let mut page = Vec::new(env);
    for i in offset..end {
        if let Some(record) = history.get(i) {
            page.push_back(record);
        }
    }
    page
}

/// Return the current global royalty payment counter value.
pub fn get_payment_counter(env: &Env) -> u64 {
    env.storage()
        .persistent()
        .get(&DataKey::RoyaltyPaymentCounter)
        .unwrap_or(0)
}

/// Increment and return the global royalty payment counter.
fn next_payment_id(env: &Env) -> u64 {
    let next = get_payment_counter(env).saturating_add(1);
    env.storage()
        .persistent()
        .set(&DataKey::RoyaltyPaymentCounter, &next);
    next
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::testutils::Address as _;
    use soroban_sdk::Env;

    #[test]
    fn store_and_retrieve_payment_history() {
        let env = Env::default();
        let recipient = Address::generate(&env);
        let asset = Address::generate(&env);

        assert_eq!(get_payment_history(&env, recipient.clone()).len(), 0);

        let id1 = store_payment(&env, 1, recipient.clone(), 100, asset.clone(), 10);
        let id2 = store_payment(&env, 2, recipient.clone(), 250, asset.clone(), 20);

        assert_eq!(id1, 1);
        assert_eq!(id2, 2);
        assert_eq!(get_payment_counter(&env), 2);

        let history = get_payment_history(&env, recipient.clone());
        assert_eq!(history.len(), 2);

        let first = history.get(0).unwrap();
        assert_eq!(first.token_id, 1);
        assert_eq!(first.recipient, recipient);
        assert_eq!(first.amount, 100);
        assert_eq!(first.asset, asset);
        assert_eq!(first.timestamp, 10);
        assert_eq!(first.payment_id, 1);

        let second = history.get(1).unwrap();
        assert_eq!(second.token_id, 2);
        assert_eq!(second.amount, 250);
        assert_eq!(second.timestamp, 20);
        assert_eq!(second.payment_id, 2);
    }

    #[test]
    fn payment_history_is_isolated_per_recipient() {
        let env = Env::default();
        let alice = Address::generate(&env);
        let bob = Address::generate(&env);
        let asset = Address::generate(&env);

        store_payment(&env, 1, alice.clone(), 100, asset.clone(), 10);
        store_payment(&env, 2, bob.clone(), 200, asset.clone(), 20);

        assert_eq!(get_payment_history(&env, alice).len(), 1);
        assert_eq!(get_payment_history(&env, bob).len(), 1);
    }

    #[test]
    fn paginated_payment_history() {
        let env = Env::default();
        let recipient = Address::generate(&env);
        let asset = Address::generate(&env);

        for i in 0..5u64 {
            store_payment(&env, i, recipient.clone(), 100, asset.clone(), i);
        }

        let page = get_payment_history_paginated(&env, recipient.clone(), 1, 2);
        assert_eq!(page.len(), 2);
        assert_eq!(page.get(0).unwrap().payment_id, 2);
        assert_eq!(page.get(1).unwrap().payment_id, 3);

        let tail = get_payment_history_paginated(&env, recipient.clone(), 4, 10);
        assert_eq!(tail.len(), 1);
        assert_eq!(tail.get(0).unwrap().payment_id, 5);

        let empty = get_payment_history_paginated(&env, recipient.clone(), 10, 5);
        assert_eq!(empty.len(), 0);

        let zero_limit = get_payment_history_paginated(&env, recipient, 0, 0);
        assert_eq!(zero_limit.len(), 0);
    }

    #[test]
    fn per_token_history_still_works() {
        let env = Env::default();
        let recipient = Address::generate(&env);

        record_royalty_payment(&env, 7, recipient.clone(), 50, 100);
        record_royalty_payment(&env, 7, recipient.clone(), 75, 200);

        let history = get_royalty_history(&env, 7);
        assert_eq!(history.len(), 2);
        assert_eq!(history.get(0).unwrap().amount, 50);
        assert_eq!(history.get(1).unwrap().amount, 75);
        assert_eq!(get_royalty_history(&env, 8).len(), 0);
    }
}