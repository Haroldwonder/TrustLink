#![cfg(test)]

use soroban_sdk::{testutils::Address as _, Address, Env, Vec};

use attestation_contract::{AttestationContract, AttestationContractClient};

fn setup(env: &Env) -> (AttestationContractClient<'_>, Address) {
    let contract_id = env.register_contract(None, AttestationContract);
    let client = AttestationContractClient::new(env, &contract_id);
    let admin = Address::generate(env);
    client.initialize(&admin);
    (client, admin)
}

fn create_attestation(
    env: &Env,
    client: &AttestationContractClient<'_>,
    issuer: &Address,
    subject: &Address,
    expiration: u64,
) -> u64 {
    client.create_attestation(
        issuer,
        subject,
        &expiration,
        &soroban_sdk::String::from_str(env, "test"),
        &soroban_sdk::String::from_str(env, "data"),
    )
}

#[test]
fn test_get_expiring_attestations_sorted_by_expiry() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, _admin) = setup(&env);
    let issuer = Address::generate(&env);

    // Create attestations with expirations deliberately out of order.
    // Include two attestations sharing an identical expiration timestamp.
    let expirations = [500u64, 100u64, 300u64, 300u64, 200u64, 400u64];
    let mut ids = Vec::new(&env);
    for exp in expirations.iter() {
        let subject = Address::generate(&env);
        let id = create_attestation(&env, &client, &issuer, &subject, *exp);
        ids.push_back(id);
    }

    let results = client.get_expiring_attestations(&0u64, &1000u64);

    // All expected attestations should be present.
    assert_eq!(results.len(), expirations.len() as u32);

    // Results must be non-decreasing by expiration.
    let mut prev_exp: Option<u64> = None;
    let mut seen_ids = Vec::new(&env);
    for att in results.iter() {
        if let Some(prev) = prev_exp {
            assert!(
                att.expiration >= prev,
                "attestations not sorted by ascending expiration"
            );
        }
        prev_exp = Some(att.expiration);
        seen_ids.push_back(att.id);
    }

    // Every created attestation id must appear exactly once.
    for id in ids.iter() {
        let mut count = 0u32;
        for seen in seen_ids.iter() {
            if seen == *id {
                count += 1;
            }
        }
        assert_eq!(count, 1, "expected attestation id to appear exactly once");
    }

    // Both tied entries (expiration == 300) must be included.
    let mut tied_count = 0u32;
    for att in results.iter() {
        if att.expiration == 300 {
            tied_count += 1;
        }
    }
    assert_eq!(tied_count, 2, "expected both tied attestations to be present");
}

#[test]
fn test_get_issuer_expiring_attestations_sorted_and_filtered() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, _admin) = setup(&env);
    let issuer_a = Address::generate(&env);
    let issuer_b = Address::generate(&env);

    // Issuer A attestations, out of order, with a tie.
    let expirations_a = [400u64, 100u64, 250u64, 250u64];
    let mut ids_a = Vec::new(&env);
    for exp in expirations_a.iter() {
        let subject = Address::generate(&env);
        let id = create_attestation(&env, &client, &issuer_a, &subject, *exp);
        ids_a.push_back(id);
    }

    // Issuer B attestations interleaved in expiration range.
    let expirations_b = [150u64, 350u64];
    let mut ids_b = Vec::new(&env);
    for exp in expirations_b.iter() {
        let subject = Address::generate(&env);
        let id = create_attestation(&env, &client, &issuer_b, &subject, *exp);
        ids_b.push_back(id);
    }

    let results_a = client.get_issuer_expiring_attestations(&issuer_a, &0u64, &1000u64);

    // Only issuer A's attestations should be returned.
    assert_eq!(results_a.len(), expirations_a.len() as u32);

    // Results must be non-decreasing by expiration.
    let mut prev_exp: Option<u64> = None;
    for att in results_a.iter() {
        assert_eq!(att.issuer, issuer_a, "unexpected issuer in filtered results");
        if let Some(prev) = prev_exp {
            assert!(
                att.expiration >= prev,
                "issuer attestations not sorted by ascending expiration"
            );
        }
        prev_exp = Some(att.expiration);
    }

    // All of issuer A's ids present exactly once, none of issuer B's.
    for id in ids_a.iter() {
        let mut count = 0u32;
        for att in results_a.iter() {
            if att.id == *id {
                count += 1;
            }
        }
        assert_eq!(count, 1, "expected issuer A attestation id exactly once");
    }
    for id in ids_b.iter() {
        for att in results_a.iter() {
            assert_ne!(att.id, *id, "issuer B attestation leaked into issuer A results");
        }
    }

    // Both tied entries (expiration == 250) must be included.
    let mut tied_count = 0u32;
    for att in results_a.iter() {
        if att.expiration == 250 {
            tied_count += 1;
        }
    }
    assert_eq!(tied_count, 2, "expected both tied attestations for issuer A");
}