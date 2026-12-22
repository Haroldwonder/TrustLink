use soroban_sdk::{testutils::Address as _, Address, Env, Vec};

use attestation_registry::{AttestationRegistry, AttestationRegistryClient};

fn setup(env: &Env) -> (AttestationRegistryClient<'_>, Address) {
    let contract_id = env.register_contract(None, AttestationRegistry);
    let client = AttestationRegistryClient::new(env, &contract_id);
    let admin = Address::generate(env);
    client.initialize(&admin);
    (client, admin)
}

fn create_attestation(
    env: &Env,
    client: &AttestationRegistryClient<'_>,
    issuer: &Address,
    subject: &Address,
    claim_type: &soroban_sdk::String,
    valid_from: u64,
    valid_until: u64,
    revoked: bool,
) -> u64 {
    let id = client.create_attestation(
        issuer,
        subject,
        claim_type,
        &soroban_sdk::Bytes::new(env),
        &valid_from,
        &valid_until,
    );
    if revoked {
        client.revoke_attestation(issuer, &id);
    }
    id
}

#[test]
fn test_empty_subject_list_returns_empty_vec() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let claim_type = soroban_sdk::String::from_str(&env, "KYC");
    let subjects: Vec<Address> = Vec::new(&env);

    let result = client.has_valid_claim_batch(&claim_type, &subjects);
    assert_eq!(result.len(), 0);
}

#[test]
fn test_all_subjects_have_claim() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let issuer = Address::generate(&env);
    let claim_type = soroban_sdk::String::from_str(&env, "KYC");
    let now = env.ledger().timestamp();

    let mut subjects = Vec::new(&env);
    for _ in 0..3 {
        let subject = Address::generate(&env);
        create_attestation(
            &env,
            &client,
            &issuer,
            &subject,
            &claim_type,
            now.saturating_sub(100),
            now + 1000,
            false,
        );
        subjects.push_back(subject);
    }

    let result = client.has_valid_claim_batch(&claim_type, &subjects);
    assert_eq!(result.len(), 3);
    for i in 0..3 {
        assert!(result.get(i).unwrap());
    }
}

#[test]
fn test_no_subjects_have_claim() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let claim_type = soroban_sdk::String::from_str(&env, "KYC");

    let mut subjects = Vec::new(&env);
    for _ in 0..3 {
        subjects.push_back(Address::generate(&env));
    }

    let result = client.has_valid_claim_batch(&claim_type, &subjects);
    assert_eq!(result.len(), 3);
    for i in 0..3 {
        assert!(!result.get(i).unwrap());
    }
}

#[test]
fn test_some_subjects_have_claim_preserves_order() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let issuer = Address::generate(&env);
    let claim_type = soroban_sdk::String::from_str(&env, "KYC");
    let now = env.ledger().timestamp();

    let s0 = Address::generate(&env);
    let s1 = Address::generate(&env);
    let s2 = Address::generate(&env);
    let s3 = Address::generate(&env);

    // s0: has claim, s1: no claim, s2: has claim, s3: no claim
    create_attestation(
        &env,
        &client,
        &issuer,
        &s0,
        &claim_type,
        now.saturating_sub(100),
        now + 1000,
        false,
    );
    create_attestation(
        &env,
        &client,
        &issuer,
        &s2,
        &claim_type,
        now.saturating_sub(100),
        now + 1000,
        false,
    );

    let mut subjects = Vec::new(&env);
    subjects.push_back(s0);
    subjects.push_back(s1);
    subjects.push_back(s2);
    subjects.push_back(s3);

    let result = client.has_valid_claim_batch(&claim_type, &subjects);
    assert_eq!(result.len(), 4);
    assert!(result.get(0).unwrap());
    assert!(!result.get(1).unwrap());
    assert!(result.get(2).unwrap());
    assert!(!result.get(3).unwrap());
}

#[test]
fn test_revoked_attestation_returns_false() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let issuer = Address::generate(&env);
    let subject = Address::generate(&env);
    let claim_type = soroban_sdk::String::from_str(&env, "KYC");
    let now = env.ledger().timestamp();

    create_attestation(
        &env,
        &client,
        &issuer,
        &subject,
        &claim_type,
        now.saturating_sub(100),
        now + 1000,
        true,
    );

    let mut subjects = Vec::new(&env);
    subjects.push_back(subject);

    let result = client.has_valid_claim_batch(&claim_type, &subjects);
    assert_eq!(result.len(), 1);
    assert!(!result.get(0).unwrap());
}

#[test]
fn test_expired_attestation_returns_false() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let issuer = Address::generate(&env);
    let subject = Address::generate(&env);
    let claim_type = soroban_sdk::String::from_str(&env, "KYC");
    let now = env.ledger().timestamp();

    // valid_until in the past
    create_attestation(
        &env,
        &client,
        &issuer,
        &subject,
        &claim_type,
        now.saturating_sub(1000),
        now.saturating_sub(10),
        false,
    );

    let mut subjects = Vec::new(&env);
    subjects.push_back(subject);

    let result = client.has_valid_claim_batch(&claim_type, &subjects);
    assert_eq!(result.len(), 1);
    assert!(!result.get(0).unwrap());
}

#[test]
fn test_not_yet_valid_attestation_returns_false() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let issuer = Address::generate(&env);
    let subject = Address::generate(&env);
    let claim_type = soroban_sdk::String::from_str(&env, "KYC");
    let now = env.ledger().timestamp();

    // valid_from in the future
    create_attestation(
        &env,
        &client,
        &issuer,
        &subject,
        &claim_type,
        now + 1000,
        now + 2000,
        false,
    );

    let mut subjects = Vec::new(&env);
    subjects.push_back(subject);

    let result = client.has_valid_claim_batch(&claim_type, &subjects);
    assert_eq!(result.len(), 1);
    assert!(!result.get(0).unwrap());
}

#[test]
fn test_different_claim_type_does_not_count() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let issuer = Address::generate(&env);
    let subject = Address::generate(&env);
    let kyc = soroban_sdk::String::from_str(&env, "KYC");
    let other = soroban_sdk::String::from_str(&env, "ACCREDITED");
    let now = env.ledger().timestamp();

    create_attestation(
        &env,
        &client,
        &issuer,
        &subject,
        &other,
        now.saturating_sub(100),
        now + 1000,
        false,
    );

    let mut subjects = Vec::new(&env);
    subjects.push_back(subject);

    let result = client.has_valid_claim_batch(&kyc, &subjects);
    assert_eq!(result.len(), 1);
    assert!(!result.get(0).unwrap());
}

#[test]
fn test_duplicate_subjects_in_input() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let issuer = Address::generate(&env);
    let claim_type = soroban_sdk::String::from_str(&env, "KYC");
    let now = env.ledger().timestamp();

    let with_claim = Address::generate(&env);
    let without_claim = Address::generate(&env);

    create_attestation(
        &env,
        &client,
        &issuer,
        &with_claim,
        &claim_type,
        now.saturating_sub(100),
        now + 1000,
        false,
    );

    let mut subjects = Vec::new(&env);
    subjects.push_back(with_claim.clone());
    subjects.push_back(without_claim.clone());
    subjects.push_back(with_claim.clone());
    subjects.push_back(without_claim.clone());
    subjects.push_back(with_claim.clone());

    let result = client.has_valid_claim_batch(&claim_type, &subjects);
    assert_eq!(result.len(), 5);
    assert!(result.get(0).unwrap());
    assert!(!result.get(1).unwrap());
    assert!(result.get(2).unwrap());
    assert!(!result.get(3).unwrap());
    assert!(result.get(4).unwrap());
}

#[test]
fn test_batch_near_maximum_size() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _admin) = setup(&env);

    let issuer = Address::generate(&env);
    let claim_type = soroban_sdk::String::from_str(&env, "KYC");
    let now = env.ledger().timestamp();

    // Use a large batch size near the maximum allowed (100).
    let batch_size: u32 = 100;
    let mut subjects = Vec::new(&env);
    let mut expected = Vec::new(&env);

    for i in 0..batch_size {
        let subject = Address::generate(&env);
        let has_claim = i % 2 == 0;
        if has_claim {
            create_attestation(
                &env,
                &client,
                &issuer,
                &subject,
                &claim_type,
                now.saturating_sub(100),
                now + 1000,
                false,
            );
        }
        subjects.push_back(subject);
        expected.push_back(has_claim);
    }

    let result = client.has_valid_claim_batch(&claim_type, &subjects);
    assert_eq!(result.len(), batch_size);
    for i in 0..batch_size {
        assert_eq!(result.get(i).unwrap(), expected.get(i).unwrap());
    }
}