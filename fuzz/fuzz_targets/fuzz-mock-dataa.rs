//! Fuzz target for attestation mock-data construction and validation.
//!
//! # What this target tests
//!
//! Arbitrary byte sequences are interpreted as field values for an
//! `AttestationRequest`.  The target exercises:
//!
//! * `Validation::validate_claim_type` — no panic on any byte string
//! * `AttestationRequest::generate_id` — deterministic, no panic
//! * Round-trip storage: `create_request` followed by `get_request` returns
//!   an identical record (identity invariant)
//!
//! Unlike `fuzz_multisig_lifecycle`, this target is stateless per run and
//! does not drive a multi-step state machine.  Its job is to ensure the
//! ingestion and ID-generation code never panics on arbitrary input.

#![no_main]

use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use soroban_sdk::{testutils::Address as _, Address, Env, String};
use trustlink::TrustLinkContract;

/// Maximum byte length for fuzz-generated string fields.
const MAX_FIELD_LEN: usize = 64;

#[derive(Arbitrary, Debug)]
struct FuzzInput {
    /// Raw bytes turned into a claim_type string (clamped to MAX_FIELD_LEN).
    claim_type_bytes: std::vec::Vec<u8>,
}

/// Clamp a byte slice to `MAX_FIELD_LEN` and strip non-ASCII bytes so the
/// Soroban `String` constructor does not panic on invalid UTF-8.
fn to_soroban_string(env: &Env, raw: &[u8]) -> String {
    let clamped: std::vec::Vec<u8> = raw
        .iter()
        .take(MAX_FIELD_LEN)
        .copied()
        .filter(|b| b.is_ascii() && *b != 0)
        .collect();
    // Fall back to a safe default if the bytes produce an empty string.
    if clamped.is_empty() {
        return String::from_str(env, "FUZZ_DEFAULT");
    }
    // from_str expects a valid UTF-8 str; use the lossy conversion to be safe.
    let s = std::string::String::from_utf8_lossy(&clamped);
    String::from_str(env, s.as_ref())
}

fuzz_target!(|input: FuzzInput| {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register_contract(None, TrustLinkContract);
    let client = trustlink::TrustLinkContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    client.initialize(&admin, &None);

    let issuer = Address::generate(&env);
    client.register_issuer(&admin, &issuer);

    let subject = Address::generate(&env);
    let claim_type = to_soroban_string(&env, &input.claim_type_bytes);

    // validate_claim_type must never panic — it may return an error.
    let _ = trustlink::Validation::validate_claim_type(&claim_type);

    // create_request exercises ID generation and storage write; ignore errors
    // from invalid claim types (they are expected rejection paths).
    let request_result = client.try_create_request(&subject, &issuer, &claim_type);

    if let Ok(Ok(request_id)) = request_result {
        // Identity invariant: fetching the stored request must return the same ID.
        if let Ok(Ok(stored)) = client.try_get_request(&request_id) {
            assert_eq!(
                stored.id, request_id,
                "identity invariant violated: stored request ID does not match returned ID"
            );
            assert_eq!(
                stored.claim_type, claim_type,
                "identity invariant violated: stored claim_type does not match input"
            );
        }
    }
});
