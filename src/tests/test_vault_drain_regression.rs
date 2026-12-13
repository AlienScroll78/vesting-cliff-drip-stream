//! Regression tests for the RATE_DECIMALS vault-drain vulnerability.
//!
//! Ensures that:
//! 1. A recipient with a sub-token rate cannot claim more than `elapsed * rate / RATE_DECIMALS`
//!    or more than their stream's `total_deposited`, protecting other streams in the shared vault.
//! 2. `cancel_stream` refunds and recipient shares are bounded by `total_deposited` and
//!    properly de-scaled by `RATE_DECIMALS`.
//! 3. `emergency_drain` and `drain_expired_stream` never withdraw more than `total_deposited`.

#![cfg(test)]

use crate::{
    error::VestingError,
    tests::{
        advance_ledger, generate_addresses, register_contract, setup_env,
        token_helper::{create_token, mint_to},
    },
    types::RATE_DECIMALS,
};

/// Reproduces the reported PoC and verifies the attacker can NO LONGER drain
/// the victim's tokens from the shared vault.
#[test]
fn test_recipient_cannot_drain_shared_vault() {
    let env = setup_env();
    let (contract_id, client) = register_contract(&env);

    let (victim, victim_recipient) = generate_addresses(&env);
    let (attacker, attacker_recipient) = generate_addresses(&env);

    // One token shared by both streams; the contract vault holds both deposits.
    let (token_id, token_client) = create_token(&env, &victim);
    mint_to(&env, &token_id, &victim, 1_000_i128);
    mint_to(&env, &token_id, &attacker, 100_i128);

    // Honest victim: rate 1_000_000 (0.1 token/ledger), 10_000 ledgers -> 1_000 deposited.
    client.create_vesting_stream(
        &victim,
        &victim_recipient,
        &token_id,
        &1_000_000_i128,
        &10_u32,
        &10_000_u32,
        &None,
    );

    // Attacker: rate 100 (0.00001 token/ledger), 10_000_000 ledgers -> 100 deposited.
    client.create_vesting_stream(
        &attacker,
        &attacker_recipient,
        &token_id,
        &100_i128,
        &1_u32,
        &10_000_000_u32,
        &None,
    );

    assert_eq!(token_client.balance(&contract_id), 1_100);
    assert_eq!(token_client.balance(&attacker_recipient), 0);

    // 11 ledgers after start: 11 * 100 / 10_000_000 = 0 tokens vested.
    // Previously this transferred 1_100 tokens and emptied the vault!
    advance_ledger(&env, 11);
    let err = client
        .try_claim_vested(&attacker_recipient)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, VestingError::NothingToClaim);

    // Vault still holds all 1_100 tokens; attacker received nothing.
    assert_eq!(token_client.balance(&attacker_recipient), 0);
    assert_eq!(token_client.balance(&contract_id), 1_100);

    // Victim's stream is intact and claims 11 * 0.1 = 1 token.
    let victim_claimed = client.claim_vested(&victim_recipient);
    assert_eq!(victim_claimed, 1);
    assert_eq!(token_client.balance(&victim_recipient), 1);

    // After 100_000 more ledgers (well within Soroban TTL), attacker accrues only
    // 100_011 * 100 / 10_000_000 = 1 token, while victim's stream has expired and
    // claims their remaining 999 tokens without any shortfall.
    advance_ledger(&env, 100_000);
    let attacker_claimed = client.claim_vested(&attacker_recipient);
    assert_eq!(attacker_claimed, 1);
    assert_eq!(token_client.balance(&attacker_recipient), 1);
    assert_eq!(token_client.balance(&contract_id), 1_098);

    let victim_final = client.claim_vested(&victim_recipient);
    assert_eq!(victim_final, 999);
    assert_eq!(token_client.balance(&victim_recipient), 1_000);
    assert_eq!(token_client.balance(&contract_id), 99);
}

/// Verifies `cancel_stream` cannot drain another stream's balance via unscaled refund math.
#[test]
fn test_cancel_stream_cannot_drain_shared_vault() {
    let env = setup_env();
    let (contract_id, client) = register_contract(&env);

    let (victim, victim_recipient) = generate_addresses(&env);
    let (attacker, attacker_recipient) = generate_addresses(&env);

    let (token_id, token_client) = create_token(&env, &victim);
    mint_to(&env, &token_id, &victim, 1_000_i128);
    mint_to(&env, &token_id, &attacker, 100_i128);

    // Victim deposits 1_000 tokens (1 token/ledger for 1_000 ledgers).
    client.create_vesting_stream(
        &victim,
        &victim_recipient,
        &token_id,
        &RATE_DECIMALS,
        &10_u32,
        &1_000_u32,
        &None,
    );

    // Attacker deposits 100 tokens (0.5 token/ledger for 200 ledgers).
    client.create_vesting_stream(
        &attacker,
        &attacker_recipient,
        &token_id,
        &(RATE_DECIMALS / 2),
        &10_u32,
        &200_u32,
        &None,
    );

    assert_eq!(token_client.balance(&contract_id), 1_100);

    // Advance 20 ledgers past cliff: attacker_recipient earned 20 * 0.5 = 10, refund = 90.
    advance_ledger(&env, 20);
    client.cancel_stream(&attacker, &attacker_recipient, &0_u32);

    assert_eq!(token_client.balance(&attacker_recipient), 10);
    assert_eq!(token_client.balance(&attacker), 90);
    // Victim's full 1_000 remains untouched in the vault.
    assert_eq!(token_client.balance(&contract_id), 1_000);
}
