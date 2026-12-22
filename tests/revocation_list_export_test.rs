//! Integration tests for `export_revocation_list`.
//!
//! These tests exercise the revocation-list export end to end against a real
//! contract instance, covering:
//!   * an issuer with no revocations returns an empty list
//!   * revoked attestations appear with their recorded reasons
//!   * filtering by claim type
//!   * the all-revoked and none-revoked cases
//!   * order independence of the exported result

use soroban_sdk::{testutils::Address as _, Address, BytesN, Env, String, Vec};

use crate::{
    types::{Attestation, RevocationReason},
    Contract, ContractClient,
};

/// Helper: deploy the contract and return the client plus an issuer address.
fn setup(env: &Env) -> (ContractClient<'_>, Address) {
    let contract_id = env.register_contract(None, Contract);
    let client = ContractClient::new(env, &contract_id);
    let issuer = Address::generate(env);
    client.initialize(&issuer);
    (client, issuer)
}

/// Helper: create an attestation for `subject` with the given claim type and
/// return its id.
fn create_attestation(
    env: &Env,
    client: &ContractClient<'_>,
    issuer: &Address,
    subject: &Address,
    claim_type: &str,
) -> BytesN<32> {
    let claim = String::from_str(env, claim_type);
    client.create_attestation(issuer, subject, &claim)
}

/// Helper: revoke an attestation with the given reason.
fn revoke(
    env: &Env,
    client: &ContractClient<'_>,
    issuer: &Address,
    attestation_id: &BytesN<32>,
    reason: &str,
) {
    let reason = String::from_str(env, reason);
    client.revoke_attestation(issuer, attestation_id, &reason);
}

/// An issuer that has never revoked anything exports an empty list.
#[test]
fn test_export_empty_when_no_revocations() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, issuer) = setup(&env);

    let exported = client.export_revocation_list(&issuer, &None);
    assert_eq!(exported.len(), 0);
}

/// Revoked attestations appear in the export together with their reasons.
#[test]
fn test_export_contains_revoked_attestations_with_reasons() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, issuer) = setup(&env);
    let subject_a = Address::generate(&env);
    let subject_b = Address::generate(&env);

    let id_a = create_attestation(&env, &client, &issuer, &subject_a, "kyc");
    let id_b = create_attestation(&env, &client, &issuer, &subject_b, "kyc");

    revoke(&env, &client, &issuer, &id_a, "fraud");
    revoke(&env, &client, &issuer, &id_b, "expired");

    let exported = client.export_revocation_list(&issuer, &None);
    assert_eq!(exported.len(), 2);

    let mut found_a = false;
    let mut found_b = false;
    for entry in exported.iter() {
        if entry.attestation_id == id_a {
            assert_eq!(entry.reason, String::from_str(&env, "fraud"));
            found_a = true;
        } else if entry.attestation_id == id_b {
            assert_eq!(entry.reason, String::from_str(&env, "expired"));
            found_b = true;
        }
    }
    assert!(found_a, "revocation for id_a missing from export");
    assert!(found_b, "revocation for id_b missing from export");
}

/// Filtering by claim type returns only revocations for that claim type.
#[test]
fn test_export_filter_by_claim_type() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, issuer) = setup(&env);
    let subject = Address::generate(&env);

    let kyc_id = create_attestation(&env, &client, &issuer, &subject, "kyc");
    let credit_id = create_attestation(&env, &client, &issuer, &subject, "credit");

    revoke(&env, &client, &issuer, &kyc_id, "fraud");
    revoke(&env, &client, &issuer, &credit_id, "expired");

    let kyc_filter = Some(String::from_str(&env, "kyc"));
    let exported = client.export_revocation_list(&issuer, &kyc_filter);

    assert_eq!(exported.len(), 1);
    assert_eq!(exported.get(0).unwrap().attestation_id, kyc_id);
    assert_eq!(
        exported.get(0).unwrap().reason,
        String::from_str(&env, "fraud")
    );

    let credit_filter = Some(String::from_str(&env, "credit"));
    let exported = client.export_revocation_list(&issuer, &credit_filter);

    assert_eq!(exported.len(), 1);
    assert_eq!(exported.get(0).unwrap().attestation_id, credit_id);
    assert_eq!(
        exported.get(0).unwrap().reason,
        String::from_str(&env, "expired")
    );
}

/// When every attestation has been revoked, the export contains all of them.
#[test]
fn test_export_all_revoked() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, issuer) = setup(&env);
    let subject = Address::generate(&env);

    let mut ids: Vec<BytesN<32>> = Vec::new(&env);
    for i in 0..3u32 {
        let claim = String::from_str(&env, "kyc");
        let id = client.create_attestation(&issuer, &subject, &claim);
        ids.push_back(id.clone());
        revoke(&env, &client, &issuer, &id, "fraud");
    }

    let exported = client.export_revocation_list(&issuer, &None);
    assert_eq!(exported.len(), 3);

    for id in ids.iter() {
        let mut found = false;
        for entry in exported.iter() {
            if entry.attestation_id == id {
                found = true;
                break;
            }
        }
        assert!(found, "revoked attestation missing from export");
    }
}

/// When no attestation has been revoked, the export is empty even if
/// attestations exist.
#[test]
fn test_export_none_revoked() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, issuer) = setup(&env);
    let subject = Address::generate(&env);

    let _id = create_attestation(&env, &client, &issuer, &subject, "kyc");

    let exported = client.export_revocation_list(&issuer, &None);
    assert_eq!(exported.len(), 0);
}

/// The exported list is the same regardless of the order in which the
/// revocations were performed.
#[test]
fn test_export_order_independent() {
    let env = Env::default();
    env.mock_all_auths();

    let (client, issuer) = setup(&env);
    let subject = Address::generate(&env);

    // Create a fixed set of attestations.
    let claim = String::from_str(&env, "kyc");
    let id_1 = client.create_attestation(&issuer, &subject, &claim);
    let id_2 = client.create_attestation(&issuer, &subject, &claim);
    let id_3 = client.create_attestation(&issuer, &subject, &claim);

    // Scenario A: revoke in order 1, 2, 3.
    revoke(&env, &client, &issuer, &id_1, "fraud");
    revoke(&env, &client, &issuer, &id_2, "expired");
    revoke(&env, &client, &issuer, &id_3, "superseded");

    let exported_a = client.export_revocation_list(&issuer, &None);

    // Scenario B: revoke the same set in a different order (3, 1, 2).
    // Use a fresh issuer so the two scenarios do not interfere.
    let issuer_b = Address::generate(&env);
    client.initialize(&issuer_b);

    let id_1b = client.create_attestation(&issuer_b, &subject, &claim);
    let id_2b = client.create_attestation(&issuer_b, &subject, &claim);
    let id_3b = client.create_attestation(&issuer_b, &subject, &claim);

    revoke(&env, &client, &issuer_b, &id_3b, "superseded");
    revoke(&env, &client, &issuer_b, &id_1b, "fraud");
    revoke(&env, &client, &issuer_b, &id_2b, "expired");

    let exported_b = client.export_revocation_list(&issuer_b, &None);

    assert_eq!(exported_a.len(), exported_b.len());

    // Normalize both exports into (reason, claim_type) multisets so the
    // comparison does not depend on attestation ids or iteration order.
    let mut reasons_a: Vec<String> = Vec::new(&env);
    for entry in exported_a.iter() {
        reasons_a.push_back(entry.reason);
    }
    let mut reasons_b: Vec<String> = Vec::new(&env);
    for entry in exported_b.iter() {
        reasons_b.push_back(entry.reason);
    }

    // Sort both vectors so ordering differences do not affect the result.
    sort_strings(&env, &mut reasons_a);
    sort_strings(&env, &mut reasons_b);

    assert_eq!(reasons_a, reasons_b);
}

/// Simple insertion sort for `Vec<String>` (Soroban's `Vec` has no built-in
/// sort in the test environment).
fn sort_strings(env: &Env, v: &mut Vec<String>) {
    let len = v.len();
    for i in 1..len {
        let mut j = i;
        while j > 0 {
            let prev = v.get(j - 1).unwrap();
            let curr = v.get(j).unwrap();
            if prev > curr {
                v.set(j - 1, curr);
                v.set(j, prev);
                j -= 1;
            } else {
                break;
            }
        }
    }
    let _ = env;
}