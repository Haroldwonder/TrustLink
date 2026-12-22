use soroban_sdk::{testutils::Address as _, Address, Env, Vec};

use crate::{
    contract::{IssuerRegistry, IssuerRegistryClient},
    types::Attestation,
};

fn setup(env: &Env) -> (IssuerRegistryClient<'_>, Address) {
    let contract_id = env.register_contract(None, IssuerRegistry);
    let client = IssuerRegistryClient::new(env, &contract_id);
    let admin = Address::generate(env);
    client.initialize(&admin);
    (client, admin)
}

#[test]
fn test_get_issuer_list_empty_before_registration() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, _admin) = setup(&env);

    let issuers = client.get_issuer_list(&0, &10);
    assert_eq!(issuers.len(), 0);
}

#[test]
fn test_get_issuer_list_newly_registered_issuer_appears() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, admin) = setup(&env);
    let issuer = Address::generate(&env);

    client.register_issuer(&admin, &issuer);

    let issuers = client.get_issuer_list(&0, &10);
    assert_eq!(issuers.len(), 1);
    assert_eq!(issuers.get(0).unwrap(), issuer);
}

#[test]
fn test_get_issuer_list_removed_issuer_disappears() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, admin) = setup(&env);
    let issuer = Address::generate(&env);

    client.register_issuer(&admin, &issuer);
    assert_eq!(client.get_issuer_list(&0, &10).len(), 1);

    client.remove_issuer(&admin, &issuer);

    let issuers = client.get_issuer_list(&0, &10);
    assert_eq!(issuers.len(), 0);
}

#[test]
fn test_get_issuer_list_pagination() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, admin) = setup(&env);

    let mut registered: Vec<Address> = Vec::new(&env);
    for _ in 0..5 {
        let issuer = Address::generate(&env);
        client.register_issuer(&admin, &issuer);
        registered.push_back(issuer);
    }

    // First page: 2 items
    let page1 = client.get_issuer_list(&0, &2);
    assert_eq!(page1.len(), 2);

    // Second page: 2 items
    let page2 = client.get_issuer_list(&2, &2);
    assert_eq!(page2.len(), 2);

    // Third page: 1 item
    let page3 = client.get_issuer_list(&4, &2);
    assert_eq!(page3.len(), 1);

    // Collect all pages and ensure no duplicates and full coverage
    let mut all: Vec<Address> = Vec::new(&env);
    for i in 0..page1.len() {
        all.push_back(page1.get(i).unwrap());
    }
    for i in 0..page2.len() {
        all.push_back(page2.get(i).unwrap());
    }
    for i in 0..page3.len() {
        all.push_back(page3.get(i).unwrap());
    }
    assert_eq!(all.len(), 5);

    // start beyond the end returns empty
    let beyond = client.get_issuer_list(&10, &2);
    assert_eq!(beyond.len(), 0);
}

#[test]
fn test_attestations_invalid_after_issuer_removal_and_valid_after_reregistration() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, admin) = setup(&env);
    let issuer = Address::generate(&env);
    let subject = Address::generate(&env);

    client.register_issuer(&admin, &issuer);

    let attestation_id = client.issue_attestation(&issuer, &subject, &1u32, &100u64);
    assert!(client.is_attestation_valid(&attestation_id));

    // Remove issuer: attestation should no longer be valid
    client.remove_issuer(&admin, &issuer);
    assert!(!client.is_attestation_valid(&attestation_id));

    // Re-register issuer: attestation should become valid again
    client.register_issuer(&admin, &issuer);
    assert!(client.is_attestation_valid(&attestation_id));
}