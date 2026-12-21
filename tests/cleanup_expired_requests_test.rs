#![cfg(test)]

use soroban_sdk::{
    testutils::{Address as _, Ledger},
    Address, Env, Vec,
};

use crate::{
    attestation::{AttestationRequest, AttestationService, AttestationServiceClient},
    types::{AttestationRequestStatus, Error},
};

fn setup(env: &Env) -> (AttestationServiceClient<'_>, Address, Address) {
    let contract_id = env.register_contract(None, AttestationService);
    let client = AttestationServiceClient::new(env, &contract_id);

    let admin = Address::generate(env);
    let issuer = Address::generate(env);

    client.initialize(&admin);

    (client, admin, issuer)
}

fn create_request(
    env: &Env,
    client: &AttestationServiceClient<'_>,
    issuer: &Address,
    subject: &Address,
    expiry: u64,
) -> u64 {
    env.ledger().set_timestamp(expiry.saturating_sub(100));
    client.create_attestation_request(issuer, subject, &expiry)
}

#[test]
fn test_cleanup_removes_expired_requests() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, _admin, issuer) = setup(&env);
    let subject = Address::generate(&env);

    let expiry = 1_000u64;
    let request_id = create_request(&env, &client, &issuer, &subject, expiry);

    // Advance time past the expiry boundary.
    env.ledger().set_timestamp(expiry + 1);

    let removed = client.cleanup_expired_requests(&issuer);
    assert_eq!(removed, 1);

    let pending: Vec<u64> = client.get_pending_requests(&issuer);
    assert_eq!(pending.len(), 0);
    assert!(!pending.contains(&request_id));
}

#[test]
fn test_cleanup_keeps_unexpired_requests() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, _admin, issuer) = setup(&env);
    let subject = Address::generate(&env);

    let expiry = 1_000u64;
    let request_id = create_request(&env, &client, &issuer, &subject, expiry);

    // Still before expiry.
    env.ledger().set_timestamp(expiry - 1);

    let removed = client.cleanup_expired_requests(&issuer);
    assert_eq!(removed, 0);

    let pending: Vec<u64> = client.get_pending_requests(&issuer);
    assert_eq!(pending.len(), 1);
    assert!(pending.contains(&request_id));
}

#[test]
fn test_cleanup_mix_of_expired_and_fresh_requests() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, _admin, issuer) = setup(&env);
    let subject_a = Address::generate(&env);
    let subject_b = Address::generate(&env);
    let subject_c = Address::generate(&env);

    let expired_id = create_request(&env, &client, &issuer, &subject_a, 500);
    let fresh_id = create_request(&env, &client, &issuer, &subject_b, 5_000);
    let also_expired_id = create_request(&env, &client, &issuer, &subject_c, 800);

    // Now is past the two expired requests but before the fresh one.
    env.ledger().set_timestamp(1_000);

    let removed = client.cleanup_expired_requests(&issuer);
    assert_eq!(removed, 2);

    let pending: Vec<u64> = client.get_pending_requests(&issuer);
    assert_eq!(pending.len(), 1);
    assert!(pending.contains(&fresh_id));
    assert!(!pending.contains(&expired_id));
    assert!(!pending.contains(&also_expired_id));
}

#[test]
fn test_cleanup_empty_pending_list_is_noop() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, _admin, issuer) = setup(&env);

    env.ledger().set_timestamp(10_000);

    let removed = client.cleanup_expired_requests(&issuer);
    assert_eq!(removed, 0);

    let pending: Vec<u64> = client.get_pending_requests(&issuer);
    assert_eq!(pending.len(), 0);
}

#[test]
fn test_cleanup_request_exactly_at_expiry_boundary() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, _admin, issuer) = setup(&env);
    let subject = Address::generate(&env);

    let expiry = 1_000u64;
    let request_id = create_request(&env, &client, &issuer, &subject, expiry);

    // Exactly at the expiry timestamp: the request is considered expired
    // (expiry <= now), so cleanup must remove it.
    env.ledger().set_timestamp(expiry);

    let removed = client.cleanup_expired_requests(&issuer);
    assert_eq!(removed, 1);

    let pending: Vec<u64> = client.get_pending_requests(&issuer);
    assert_eq!(pending.len(), 0);
    assert!(!pending.contains(&request_id));
}

#[test]
fn test_cleanup_removes_multiple_expired_requests_in_one_call() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, _admin, issuer) = setup(&env);

    let mut ids: Vec<u64> = Vec::new(&env);
    for i in 0..5u64 {
        let subject = Address::generate(&env);
        let expiry = 100 + i * 10;
        let id = create_request(&env, &client, &issuer, &subject, expiry);
        ids.push_back(id);
    }

    // Advance well past all expiries.
    env.ledger().set_timestamp(10_000);

    let removed = client.cleanup_expired_requests(&issuer);
    assert_eq!(removed, 5);

    let pending: Vec<u64> = client.get_pending_requests(&issuer);
    assert_eq!(pending.len(), 0);
    for id in ids.iter() {
        assert!(!pending.contains(&id));
    }
}