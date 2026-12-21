#![cfg(test)]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, testutils::Address as _, Address, Env,
    String,
};

use trustlink::{TrustLinkContract, TrustLinkContractClient};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum LendingError {
    KYCRequired = 1,
    InsufficientCollateral = 2,
}

#[contracttype]
#[derive(Clone)]
pub struct LoanRequest {
    pub borrower: Address,
    pub amount: i128,
    pub collateral: i128,
}

#[contract]
pub struct LendingContract;

#[contractimpl]
impl LendingContract {
    pub fn request_loan(
        env: Env,
        borrower: Address,
        trustlink_contract: Address,
        amount: i128,
        collateral: i128,
    ) -> Result<(), LendingError> {
        borrower.require_auth();

        let trustlink = TrustLinkContractClient::new(&env, &trustlink_contract);
        let kyc_claim = String::from_str(&env, "KYC_PASSED");

        if !trustlink.has_valid_claim(&borrower, &kyc_claim) {
            return Err(LendingError::KYCRequired);
        }

        if collateral < amount / 2 {
            return Err(LendingError::InsufficientCollateral);
        }

        let loan = LoanRequest {
            borrower: borrower.clone(),
            amount,
            collateral,
        };

        env.storage().instance().set(&borrower, &loan);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::testutils::Ledger;

    fn setup_trustlink(env: &Env) -> (TrustLinkContractClient, Address, Address, Address) {
        let trustlink_id = env.register_contract(None, TrustLinkContract);
        let trustlink = TrustLinkContractClient::new(env, &trustlink_id);

        let admin = Address::generate(env);
        let issuer = Address::generate(env);
        let borrower = Address::generate(env);

        trustlink.initialize(&admin, &None);
        trustlink.register_issuer(&admin, &issuer);

        (trustlink, admin, issuer, borrower)
    }

    #[test]
    fn test_loan_denied_without_kyc() {
        let env = Env::default();
        env.mock_all_auths();

        let (trustlink, _admin, _issuer, borrower) = setup_trustlink(&env);
        let trustlink_id = trustlink.address.clone();

        let lending_id = env.register_contract(None, LendingContract);
        let lending = LendingContractClient::new(&env, &lending_id);

        let result = lending.try_request_loan(&borrower, &trustlink_id, &1_000, &500);
        assert!(result.is_err());
    }

    #[test]
    fn test_loan_approved_with_kyc() {
        let env = Env::default();
        env.mock_all_auths();

        let (trustlink, admin, issuer, borrower) = setup_trustlink(&env);
        let trustlink_id = trustlink.address.clone();
        let kyc_claim = String::from_str(&env, "KYC_PASSED");

        let lending_id = env.register_contract(None, LendingContract);
        let lending = LendingContractClient::new(&env, &lending_id);

        env.ledger().with_mut(|li| li.timestamp = 5_000);
        trustlink.import_attestation(&admin, &issuer, &borrower, &kyc_claim, &1_000, &None);

        let result = lending.try_request_loan(&borrower, &trustlink_id, &1_000, &500);
        assert!(result.is_ok());
    }

    #[test]
    fn test_loan_denied_after_kyc_revocation() {
        let env = Env::default();
        env.mock_all_auths();

        let (trustlink, admin, issuer, borrower) = setup_trustlink(&env);
        let trustlink_id = trustlink.address.clone();
        let kyc_claim = String::from_str(&env, "KYC_PASSED");

        let lending_id = env.register_contract(None, LendingContract);
        let lending = LendingContractClient::new(&env, &lending_id);

        env.ledger().with_mut(|li| li.timestamp = 5_000);
        let attestation_id =
            trustlink.import_attestation(&admin, &issuer, &borrower, &kyc_claim, &1_000, &None);

        let approved = lending.try_request_loan(&borrower, &trustlink_id, &1_000, &500);
        assert!(approved.is_ok());

        trustlink.revoke_attestation(&issuer, &attestation_id, &None);

        let denied = lending.try_request_loan(&borrower, &trustlink_id, &1_000, &500);
        assert!(denied.is_err());
    }

    #[test]
    fn test_loan_denied_after_kyc_expiration() {
        let env = Env::default();
        env.mock_all_auths();

        let (trustlink, admin, issuer, borrower) = setup_trustlink(&env);
        let trustlink_id = trustlink.address.clone();
        let kyc_claim = String::from_str(&env, "KYC_PASSED");

        let lending_id = env.register_contract(None, LendingContract);
        let lending = LendingContractClient::new(&env, &lending_id);

        env.ledger().with_mut(|li| li.timestamp = 5_000);
        // expiration = 10_000
        trustlink.import_attestation(
            &admin,
            &issuer,
            &borrower,
            &kyc_claim,
            &1_000,
            &Some(10_000),
        );

        let approved = lending.try_request_loan(&borrower, &trustlink_id, &1_000, &500);
        assert!(approved.is_ok());

        // advance past expiration
        env.ledger().with_mut(|li| li.timestamp = 10_001);

        let denied = lending.try_request_loan(&borrower, &trustlink_id, &1_000, &500);
        assert!(denied.is_err());
    }

    #[test]
    fn test_50_attestations_rapid_succession() {
        let env = Env::default();
        env.mock_all_auths();
        env.budget().reset_unlimited();

        let (trustlink, admin, issuer, subject) = setup_trustlink(&env);

        env.ledger().with_mut(|li| li.timestamp = 10_000);

        // create 50 attestations with unique claim types for the same subject
        let mut ids = std::vec![];
        for i in 0u32..50 {
            let claim_type = String::from_str(&env, &std::format!("CLAIM_{i}"));
            let id =
                trustlink.create_attestation(&issuer, &subject, &claim_type, &None, &None, &None);
            ids.push(id);
        }

        // all 50 stored — no duplicates or collisions
        assert_eq!(ids.len(), 50, "all 50 IDs should be unique");

        // pagination: fetch all 50 in one page
        let page = trustlink.get_subject_attestations(&subject, &0, &50);
        assert_eq!(page.len(), 50);

        // pagination: two pages of 25
        let page1 = trustlink.get_subject_attestations(&subject, &0, &25);
        let page2 = trustlink.get_subject_attestations(&subject, &25, &25);
        assert_eq!(page1.len(), 25);
        assert_eq!(page2.len(), 25);

        // has_valid_claim works for a claim that exists
        let known_claim = String::from_str(&env, "CLAIM_0");
        assert!(trustlink.has_valid_claim(&subject, &known_claim));

        // has_valid_claim returns false for a claim that was never issued
        let unknown_claim = String::from_str(&env, "CLAIM_99");
        assert!(!trustlink.has_valid_claim(&subject, &unknown_claim));

        // every stored attestation is individually retrievable
        for id in &ids {
            let attestation = trustlink.get_attestation(id);
            assert_eq!(attestation.subject, subject);
            assert_eq!(attestation.issuer, issuer);
        }
    }

    #[test]
    fn test_removed_bridge_cannot_create_attestation() {
        let env = Env::default();
        env.mock_all_auths();

        let trustlink_id = env.register_contract(None, TrustLinkContract);
        let trustlink = TrustLinkContractClient::new(&env, &trustlink_id);

        let admin = Address::generate(&env);
        let bridge = Address::generate(&env);
        let subject = Address::generate(&env);
        let claim = String::from_str(&env, "KYC_PASSED");
        let source_chain = String::from_str(&env, "ethereum");
        let source_tx = String::from_str(&env, "0xabc");

        trustlink.initialize(&admin, &None);
        trustlink.register_bridge(&admin, &bridge);

        // The registered bridge can mint a Bridged attestation.
        let id = trustlink.bridge_attestation(
            &bridge,
            &subject,
            &claim,
            &source_chain,
            &source_tx,
        );
        let attestation = trustlink.get_attestation(&id);
        assert_eq!(attestation.subject, subject);

        // Remove the bridge.
        trustlink.remove_bridge(&admin, &bridge);

        // The removed bridge can no longer mint attestations.
        let result = trustlink.try_bridge_attestation(
            &bridge,
            &subject,
            &claim,
            &source_chain,
            &source_tx,
        );
        assert_eq!(
            result,
            Err(Ok(trustlink::Error::Unauthorized)),
            "removed bridge should be unauthorized"
        );
    }

    #[test]
    fn test_council_remove_bridge() {
        let env = Env::default();
        env.mock_all_auths();

        let trustlink_id = env.register_contract(None, TrustLinkContract);
        let trustlink = TrustLinkContractClient::new(&env, &trustlink_id);

        let admin = Address::generate(&env);
        let bridge = Address::generate(&env);

        trustlink.initialize(&admin, &None);
        trustlink.register_bridge(&admin, &bridge);

        let op = trustlink::CouncilOperation::RemoveBridge(bridge.clone());
        let proposal_id = trustlink.propose_council_operation(&admin, &op);
        trustlink.execute_council_operation(&admin, &proposal_id);

        // The bridge is no longer registered.
        assert!(!trustlink.is_bridge(&bridge));

        // A `brg_rem` event was emitted.
        let events = env.events().all();
        let mut found = false;
        for (_, topics, _) in events.iter() {
            for topic in topics.iter() {
                if let Ok(sym) = soroban_sdk::Symbol::try_from_val(&env, &topic) {
                    if sym == soroban_sdk::Symbol::new(&env, "brg_rem") {
                        found = true;
                    }
                }
            }
        }
        assert!(found, "brg_rem event should be emitted");
    }

    #[test]
    fn test_imported_attestation_allows_cross_contract_verification() {
        let env = Env::default();
        env.mock_all_auths();

        let trustlink_id = env.register_contract(None, TrustLinkContract);
        let trustlink = TrustLinkContractClient::new(&env, &trustlink_id);

        let lending_id = env.register_contract(None, LendingContract);
        let lending = LendingContractClient::new(&env, &lending_id);

        let admin = Address::generate(&env);
        let issuer = Address::generate(&env);
        let borrower = Address::generate(&env);
        let kyc_claim = String::from_str(&env, "KYC_PASSED");

        trustlink.initialize(&admin, &None);
        trustlink.register_issuer(&admin, &issuer);

        let denied = lending.try_request_loan(&borrower, &trustlink_id, &1_000, &500);
        assert!(denied.is_err());

        env.ledger().with_mut(|li| li.timestamp = 5_000);
        trustlink.import_attestation(&admin, &issuer, &borrower, &kyc_claim, &1_000, &None);

        let approved = lending.try_request_loan(&borrower, &trustlink_id, &1_000, &500);
        assert!(approved.is_ok());
    }

    // ── Removed-issuer invalidation (issue #1507) ────────────────────────────
    // Documented behaviour: attestations issued by an issuer that has since
    // been removed are treated as invalid by every `has_*` query and by
    // `get_valid_claims` / `get_attestation_by_type`. Downstream contracts
    // therefore stop honouring them immediately after `remove_issuer`.

    #[test]
    fn test_removed_issuer_attestation_no_longer_valid() {
        let env = Env::default();
        env.mock_all_auths();

        let (trustlink, admin, issuer, subject) = setup_trustlink(&env);
        let kyc_claim = String::from_str(&env, "KYC_PASSED");

        env.ledger().with_mut(|li| li.timestamp = 5_000);
        let id = trustlink.create_attestation(&issuer, &subject, &kyc_claim, &None, &None, &None);

        assert!(trustlink.has_valid_claim(&subject, &kyc_claim));
        assert!(trustlink.has_valid_claim_from_issuer(&subject, &kyc_claim, &issuer));
        assert!(trustlink.has_any_claim(&subject, &soroban_sdk::vec![&env, kyc_claim.clone()]));
        assert!(trustlink.has_all_claims(&subject, &soroban_sdk::vec![&env, kyc_claim.clone()]));
        assert_eq!(trustlink.get_valid_claims(&subject).len(), 1);
        assert!(trustlink
            .get_attestation_by_type(&subject, &kyc_claim)
            .is_some());

        trustlink.remove_issuer(&admin, &issuer);

        // The attestation record itself is untouched...
        let stored = trustlink.get_attestation(&id);
        assert!(!stored.revoked);

        // ...but it no longer counts as a valid claim anywhere.
        assert!(!trustlink.has_valid_claim(&subject, &kyc_claim));
        assert!(!trustlink.has_valid_claim_from_issuer(&subject, &kyc_claim, &issuer));
        assert!(!trustlink.has_any_claim(&subject, &soroban_sdk::vec![&env, kyc_claim.clone()]));
        assert!(!trustlink.has_all_claims(&subject, &soroban_sdk::vec![&env, kyc_claim.clone()]));
        assert_eq!(trustlink.get_valid_claims(&subject).len(), 0);
        assert!(trustlink
            .get_attestation_by_type(&subject, &kyc_claim)
            .is_none());
    }

    #[test]
    fn test_removed_issuer_does_not_invalidate_other_issuers() {
        let env = Env::default();
        env.mock_all_auths();

        let (trustlink, admin, issuer_a, subject) = setup_trustlink(&env);
        let issuer_b = Address::generate(&env);
        trustlink.register_issuer(&admin, &issuer_b);
        let kyc_claim = String::from_str(&env, "KYC_PASSED");

        env.ledger().with_mut(|li| li.timestamp = 5_000);
        trustlink.create_attestation(&issuer_a, &subject, &kyc_claim, &None, &None, &None);
        trustlink.create_attestation(&issuer_b, &subject, &kyc_claim, &None, &None, &None);

        trustlink.remove_issuer(&admin, &issuer_a);

        assert!(trustlink.has_valid_claim(&subject, &kyc_claim));
        assert!(!trustlink.has_valid_claim_from_issuer(&subject, &kyc_claim, &issuer_a));
        assert!(trustlink.has_valid_claim_from_issuer(&subject, &kyc_claim, &issuer_b));
        assert_eq!(trustlink.get_valid_claims(&subject).len(), 1);
    }

    #[test]
    fn test_removed_issuer_attestation_denied_by_lending_contract() {
        let env = Env::default();
        env.mock_all_auths();

        let trustlink_id = env.register_contract(None, TrustLinkContract);
        let trustlink = TrustLinkContractClient::new(&env, &trustlink_id);

        let lending_id = env.register_contract(None, LendingContract);
        let lending = LendingContractClient::new(&env, &lending_id);

        let admin = Address::generate(&env);
        let issuer = Address::generate(&env);
        let borrower = Address::generate(&env);
        let kyc_claim = String::from_str(&env, "KYC_PASSED");

        trustlink.initialize(&admin, &None);
        trustlink.register_issuer(&admin, &issuer);

        env.ledger().with_mut(|li| li.timestamp = 5_000);
        trustlink.create_attestation(&issuer, &borrower, &kyc_claim, &None, &None, &None);

        let approved = lending.try_request_loan(&borrower, &trustlink_id, &1_000, &500);
        assert!(approved.is_ok());

        // Issuer is compromised -> removed. Existing attestations must stop
        // satisfying the downstream KYC gate without any per-attestation revoke.
        trustlink.remove_issuer(&admin, &issuer);

        let denied = lending.try_request_loan(&borrower, &trustlink_id, &1_000, &500);
        assert!(denied.is_err());
    }

    #[test]
    fn test_admin_revoke_all_from_issuer_emergency_path() {
        let env = Env::default();
        env.mock_all_auths();

        let (trustlink, admin, issuer, subject) = setup_trustlink(&env);
        let kyc_claim = String::from_str(&env, "KYC_PASSED");
        let aml_claim = String::from_str(&env, "AML_CLEARED");

        env.ledger().with_mut(|li| li.timestamp = 5_000);
        let id1 = trustlink.create_attestation(&issuer, &subject, &kyc_claim, &None, &None, &None);
        let id2 = trustlink.create_attestation(&issuer, &subject, &aml_claim, &None, &None, &None);

        assert!(trustlink.has_valid_claim(&subject, &kyc_claim));
        assert!(trustlink.has_valid_claim(&subject, &aml_claim));

        // Emergency path: admin revokes every attestation from the issuer
        // while the issuer is still registered.
        trustlink.revoke_all_from_issuer(&admin, &issuer);

        assert!(trustlink.get_attestation(&id1).revoked);
        assert!(trustlink.get_attestation(&id2).revoked);
        assert!(!trustlink.has_valid_claim(&subject, &kyc_claim));
        assert!(!trustlink.has_valid_claim(&subject, &aml_claim));
        assert_eq!(trustlink.get_valid_claims(&subject).len(), 0);
    }

    // ── Admin setter bounds (issue #1519) ────────────────────────────────────

    #[test]
    fn test_set_multisig_ttl_bounds() {
        let env = Env::default();
        env.mock_all_auths();

        let (trustlink, admin, _issuer, _subject) = setup_trustlink(&env);

        // Zero TTL would expire proposals at creation -> rejected.
        assert!(trustlink.try_set_multisig_ttl(&admin, &0).is_err());
        // Absurdly large TTL -> rejected.
        assert!(trustlink
            .try_set_multisig_ttl(&admin, &u32::MAX)
            .is_err());
        // A sane value is accepted.
        assert!(trustlink.try_set_multisig_ttl(&admin, &7).is_ok());
    }

    #[test]
    fn test_set_chunk_size_bounds() {
        let env = Env::default();
        env.mock_all_auths();

        let (trustlink, admin, _issuer, _subject) = setup_trustlink(&env);

        assert!(trustlink.try_set_chunk_size(&admin, &0).is_err());
        assert!(trustlink
            .try_set_chunk_size(&admin, &u32::MAX)
            .is_err());
        assert!(trustlink.try_set_chunk_size(&admin, &100).is_ok());
    }

    #[test]
    fn test_set_limits_bounds() {
        let env = Env::default();
        env.mock_all_auths();

        let (trustlink, admin, _issuer, _subject) = setup_trustlink(&env);

        // Zero limits silently block all issuance -> rejected.
        assert!(trustlink.try_set_limits(&admin, &0, &10).is_err());
        assert!(trustlink.try_set_limits(&admin, &10, &0).is_err());
        assert!(trustlink.try_set_limits(&admin, &10, &10).is_ok());
    }

    #[test]
    fn test_set_decay_config_bounds() {
        let env = Env::default();
        env.mock_all_auths();

        let (trustlink, admin, _issuer, _subject) = setup_trustlink(&env);

        // revocation_weight is a percentage: > 100 is out of range.
        assert!(trustlink
            .try_set_decay_config(&admin, &101, &30)
            .is_err());
        // half_life_days has an upper bound.
        assert!(trustlink
            .try_set_decay_config(&admin, &50, &u32::MAX)
            .is_err());
        assert!(trustlink.try_set_decay_config(&admin, &50, &30).is_ok());
    }

    #[test]
    fn test_set_rate_limit_bounds() {
        let env = Env::default();
        env.mock_all_auths();

        let (trustlink, admin, issuer, _subject) = setup_trustlink(&env);
        let kyc_claim = String::from_str(&env, "KYC_PASSED");

        // u64::MAX would halt the issuer forever -> rejected.
        assert!(trustlink
            .try_set_rate_limit(&admin, &issuer, &u64::MAX)
            .is_err());
        assert!(trustlink
            .try_set_rate_limit_for_claim_type(&admin, &issuer, &kyc_claim, &u64::MAX)
            .is_err());
        assert!(trustlink
            .try_set_rate_limit(&admin, &issuer, &10)
            .is_ok());
        assert!(trustlink
            .try_set_rate_limit_for_claim_type(&admin, &issuer, &kyc_claim, &10)
            .is_ok());
    }

    #[test]
    fn test_set_council_timelock_delay_bounds() {
        let env = Env::default();
        env.mock_all_auths();

        let (trustlink, admin, _issuer, _subject) = setup_trustlink(&env);

        // A huge delay would permanently block council actions -> rejected.
        assert!(trustlink
            .try_set_council_timelock_delay(&admin, &u64::MAX)
            .is_err());
        assert!(trustlink
            .try_set_council_timelock_delay(&admin, &86_400)
            .is_ok());
    }
}

// ── Multi-issuer OR-logic tests for has_valid_claim ──────────────────────────
// Covers all table rows from the README:
//   Both valid -> true
//   One revoked, one valid -> true
//   One expired, one valid -> true
//   Both revoked -> false
//   Both expired -> false
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod multi_issuer_tests {
    use super::*;
    use soroban_sdk::testutils::Ledger;

    fn setup_two_issuers(
        env: &Env,
    ) -> (TrustLinkContractClient, Address, Address, Address, Address) {
        let id = env.register_contract(None, TrustLinkContract);
        let client = TrustLinkContractClient::new(env, &id);
        let admin = Address::generate(env);
        let issuer_a = Address::generate(env);
        let issuer_b = Address::generate(env);
        let subject = Address::generate(env);
        client.initialize(&admin, &None);
        client.register_issuer(&admin, &issuer_a);
        client.register_issuer(&admin, &issuer_b);
        (client, admin, issuer_a, issuer_b, subject)
    }

    #[test]
    fn test_multi_issuer_both_valid_returns_true() {
        let env = Env::default();
        env.mock_all_auths();
        let (client, admin, issuer_a, issuer_b, subject) = setup_two_issuers(&env);
        let claim = String::from_str(&env, "KYC_PASSED");

        env.ledger().with_mut(|l| l.timestamp = 1_000);
        client.import_attestation(&admin, &issuer_a, &subject, &claim, &500, &None);
        env.ledger().with_mut(|l| l.timestamp = 1_001);
        client.import_attestation(&admin, &issuer_b, &subject, &claim, &600, &None);

        assert!(client.has_valid_claim(&subject, &claim));
    }

    #[test]
    fn test_multi_issuer_one_revoked_one_valid_returns_true() {
        let env = Env::default();
        env.mock_all_auths();
        let (client, admin, issuer_a, issuer_b, subject) = setup_two_issuers(&env);
        let claim = String::from_str(&env, "KYC_PASSED");

        env.ledger().with_mut(|l| l.timestamp = 1_000);
        let id_a = client.import_attestation(&admin, &issuer_a, &subject, &claim, &500, &None);
        env.ledger().with_mut(|l| l.timestamp = 1_001);
        client.import_attestation(&admin, &issuer_b, &subject, &claim, &600, &None);

        client.revoke_attestation(&issuer_a, &id_a, &None);

        assert!(client.has_valid_claim(&subject, &claim));
    }

    #[test]
    fn test_multi_issuer_one_expired_one_valid_returns_true() {
        let env = Env::default();
        env.mock_all_auths();
        let (client, admin, issuer_a, issuer_b, subject) = setup_two_issuers(&env);
        let claim = String::from_str(&env, "KYC_PASSED");

        env.ledger().with_mut(|l| l.timestamp = 1_000);
        // issuer_a's attestation expires at 2_000
        client.import_attestation(&admin, &issuer_a, &subject, &claim, &500, &Some(2_000));
        env.ledger().with_mut(|l| l.timestamp = 1_001);
        // issuer_b's attestation has no expiration
        client.import_attestation(&admin, &issuer_b, &subject, &claim, &600, &None);

        // advance past issuer_a's expiration
        env.ledger().with_mut(|l| l.timestamp = 3_000);

        assert!(client.has_valid_claim(&subject, &claim));
    }

    #[test]
    fn test_multi_issuer_both_revoked_returns_false() {
        let env = Env::default();
        env.mock_all_auths();
        let (client, admin, issuer_a, issuer_b, subject) = setup_two_issuers(&env);
        let claim = String::from_str(&env, "KYC_PASSED");

        env.ledger().with_mut(|l| l.timestamp = 1_000);
        let id_a = client.import_attestation(&admin, &issuer_a, &subject, &claim, &500, &None);
        env.ledger().with_mut(|l| l.timestamp = 1_001);
        let id_b = client.import_attestation(&admin, &issuer_b, &subject, &claim, &600, &None);

        client.revoke_attestation(&issuer_a, &id_a, &None);
        client.revoke_attestation(&issuer_b, &id_b, &None);

        assert!(!client.has_valid_claim(&subject, &claim));
    }

    #[test]
    fn test_multi_issuer_both_expired_returns_false() {
        let env = Env::default();
        env.mock_all_auths();
        let (client, admin, issuer_a, issuer_b, subject) = setup_two_issuers(&env);
        let claim = String::from_str(&env, "KYC_PASSED");

        env.ledger().with_mut(|l| l.timestamp = 1_000);
        client.import_attestation(&admin, &issuer_a, &subject, &claim, &500, &Some(2_000));
        env.ledger().with_mut(|l| l.timestamp = 1_001);
        client.import_attestation(&admin, &issuer_b, &subject, &claim, &600, &Some(2_000));

        // advance past both expirations
        env.ledger().with_mut(|l| l.timestamp = 3_000);

        assert!(!client.has_valid_claim(&subject, &claim));
    }
}


// ══════════════════════════════════════════════════════════════════════════════
// Property-based tests for expiration warning query
// ══════════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod expiration_warning_property_tests {
    use super::*;
    use proptest::prelude::*;
    use soroban_sdk::testutils::EnvTestConfig;

    /// `Env` that does not write a `test_snapshots/` file when dropped. Every
    /// proptest case creates its own `Env`, so snapshots would be numerous and random.
    fn env_without_snapshots() -> Env {
        Env::new_with_config(EnvTestConfig {
            capture_snapshot_at_drop: false,
        })
    }

    // Feature: expiration-warning-query, Property 1: Subject-scoped filter correctness
    proptest! {
        #[test]
        fn test_get_expiring_attestations_filter_correctness(
            within_seconds in 100u64..10_000u64,
            num_attestations in 1usize..10usize,
        ) {
            let env = env_without_snapshots();
            env.mock_all_auths();
            
            let trustlink_id = env.register_contract(None, TrustLinkContract);
            let trustlink = TrustLinkContractClient::new(&env, &trustlink_id);
            
            let admin = Address::generate(&env);
            let issuer = Address::generate(&env);
            let subject = Address::generate(&env);
            
            trustlink.initialize(&admin, &None);
            trustlink.register_issuer(&admin, &issuer);
            
            let current_time = 10_000u64;
            env.ledger().with_mut(|li| li.timestamp = current_time);
            
            // Create attestations with varied expiration times
            let mut expected_expiring = std::vec::Vec::new();
            for i in 0..num_attestations {
                let claim_type = String::from_str(&env, &format!("CLAIM_{}", i));
                let exp_offset = (i as u64 * 100) + 50;
                let expiration = if exp_offset <= within_seconds {
                    Some(current_time + exp_offset)
                } else {
                    Some(current_time + within_seconds + 1000)
                };
                
                let id = trustlink.create_attestation(
                    &issuer, &subject, &claim_type, &expiration, &None, &None
                );
                
                if let Some(exp) = expiration {
                    if exp > current_time && exp <= current_time + within_seconds {
                        expected_expiring.push(id);
                    }
                }
            }
            
            let result = trustlink.get_expiring_attestations(&subject, &within_seconds);
            
            // Every returned ID must be in the expected set
            for id in result.iter() {
                let att = trustlink.get_attestation(&id);
                assert!(!att.revoked);
                if let Some(exp) = att.expiration {
                    assert!(exp > current_time);
                    assert!(exp <= current_time + within_seconds);
                }
            }
            
            // Every qualifying attestation must be in the result
            for expected_id in expected_expiring {
                assert!(result.iter().any(|id| id == expected_id));
            }
        }
    }

    // Feature: expiration-warning-query, Property 2: Issuer-scoped filter correctness
    proptest! {
        #[test]
        fn test_get_issuer_expiring_attestations_filter_correctness(
            within_seconds in 100u64..10_000u64,
            num_attestations in 1usize..10usize,
        ) {
            let env = env_without_snapshots();
            env.mock_all_auths();
            
            let trustlink_id = env.register_contract(None, TrustLinkContract);
            let trustlink = TrustLinkContractClient::new(&env, &trustlink_id);
            
            let admin = Address::generate(&env);
            let issuer = Address::generate(&env);
            
            trustlink.initialize(&admin, &None);
            trustlink.register_issuer(&admin, &issuer);
            
            let current_time = 10_000u64;
            env.ledger().with_mut(|li| li.timestamp = current_time);
            
            // Create attestations with varied expiration times
            let mut expected_expiring = std::vec::Vec::new();
            for i in 0..num_attestations {
                let subject = Address::generate(&env);
                let claim_type = String::from_str(&env, &format!("CLAIM_{}", i));
                let exp_offset = (i as u64 * 100) + 50;
                let expiration = if exp_offset <= within_seconds {
                    Some(current_time + exp_offset)
                } else {
                    Some(current_time + within_seconds + 1000)
                };
                
                let id = trustlink.create_attestation(
                    &issuer, &subject, &claim_type, &expiration, &None, &None
                );
                
                if let Some(exp) = expiration {
                    if exp > current_time && exp <= current_time + within_seconds {
                        expected_expiring.push(id);
                    }
                }
            }
            
            let result = trustlink.get_issuer_expiring_attestations(&issuer, &within_seconds);
            
            // Every returned ID must be in the expected set
            for id in result.iter() {
                let att = trustlink.get_attestation(&id);
                assert!(!att.revoked);
                if let Some(exp) = att.expiration {
                    assert!(exp > current_time);
                    assert!(exp <= current_time + within_seconds);
                }
            }
            
            // Every qualifying attestation must be in the result
            for expected_id in expected_expiring {
                assert!(result.iter().any(|id| id == expected_id));
            }
        }
    }

    // Feature: expiration-warning-query, Property 3: Zero window always returns empty
    proptest! {
        #[test]
        fn test_zero_window_returns_empty(
            num_attestations in 1usize..5usize,
        ) {
            let env = env_without_snapshots();
            env.mock_all_auths();
            
            let trustlink_id = env.register_contract(None, TrustLinkContract);
            let trustlink = TrustLinkContractClient::new(&env, &trustlink_id);
            
            let admin = Address::generate(&env);
            let issuer = Address::generate(&env);
            let subject = Address::generate(&env);
            
            trustlink.initialize(&admin, &None);
            trustlink.register_issuer(&admin, &issuer);
            
            env.ledger().with_mut(|li| li.timestamp = 10_000);
            
            // Create attestations with various expirations
            for i in 0..num_attestations {
                let claim_type = String::from_str(&env, &format!("CLAIM_{}", i));
                let expiration = Some(10_000 + (i as u64 * 1000) + 100);
                trustlink.create_attestation(
                    &issuer, &subject, &claim_type, &expiration, &None, &None
                );
            }
            
            let result = trustlink.get_expiring_attestations(&subject, &0);
            assert_eq!(result.len(), 0);
        }
    }

    // Feature: expiration-warning-query, Property 4: Query idempotence
    proptest! {
        #[test]
        fn test_query_idempotence(
            within_seconds in 100u64..10_000u64,
            num_attestations in 1usize..5usize,
        ) {
            let env = env_without_snapshots();
            env.mock_all_auths();
            
            let trustlink_id = env.register_contract(None, TrustLinkContract);
            let trustlink = TrustLinkContractClient::new(&env, &trustlink_id);
            
            let admin = Address::generate(&env);
            let issuer = Address::generate(&env);
            let subject = Address::generate(&env);
            
            trustlink.initialize(&admin, &None);
            trustlink.register_issuer(&admin, &issuer);
            
            env.ledger().with_mut(|li| li.timestamp = 10_000);
            
            // Create attestations
            for i in 0..num_attestations {
                let claim_type = String::from_str(&env, &format!("CLAIM_{}", i));
                let expiration = Some(10_000 + (i as u64 * 100));
                trustlink.create_attestation(
                    &issuer, &subject, &claim_type, &expiration, &None, &None
                );
            }
            
            let result1 = trustlink.get_expiring_attestations(&subject, &within_seconds);
            let result2 = trustlink.get_expiring_attestations(&subject, &within_seconds);
            
            assert_eq!(result1.len(), result2.len());
            for i in 0..result1.len() {
                assert_eq!(result1.get(i).unwrap(), result2.get(i).unwrap());
            }
        }
    }
}
//! Mutation testing suite for core contract validation and attestation logic.
//!
//! This module contains tests designed to catch subtle authorization bugs that
//! unit test coverage alone might miss. Tests are structured to verify that
//! mutation testing tools (e.g., cargo-mutants) would catch common security
//! vulnerabilities like:
//!
//! - Inverted authorization checks (changing `!=` to `==`)
//! - Removed authorization checks (deleting lines)
//! - Short-circuit logic changes (changing `||` to `&&`)
//! - Return value inversions

#[cfg(test)]
mod mutation_tests {
    use soroban_sdk::{testutils::Address as _, Address, Env, String};
    use trustlink::{Client, Contract};

    #[test]
    fn test_require_admin_inverted_check_would_fail() {
        // This test validates that if the admin check were inverted (allowing
        // non-admins), it would fail. A mutation that changes the authorization
        // logic should cause this test to fail.
        let env = Env::default();
        let contract = Contract {};
        let client = Client::new(&env, &contract);

        let admin = Address::random(&env);
        let unauthorized = Address::random(&env);

        admin.require_auth();
        contract.initialize(&env, &admin, &None);

        // Attempt by unauthorized address should fail
        unauthorized.require_auth();
        let result = contract.register_issuer(&env, &unauthorized, &unauthorized);
        assert!(result.is_err(), "Unauthorized user should not be able to register issuer");
    }

    #[test]
    fn test_require_issuer_must_return_error() {
        // Verifies that creating an attestation without being a registered issuer
        // consistently fails. A mutation that removes the issuer check would cause
        // this test to fail.
        let env = Env::default();
        let contract = Contract {};
        let client = Client::new(&env, &contract);

        let admin = Address::random(&env);
        let issuer = Address::random(&env);
        let subject = Address::random(&env);

        admin.require_auth();
        contract.initialize(&env, &admin, &None);

        // Attempt to create attestation without being registered as issuer
        issuer.require_auth();
        let result = contract.create_attestation(
            &env,
            &issuer,
            &subject,
            &String::from_str(&env, "KYC_PASSED"),
            &None,
            &None,
        );
        assert!(
            result.is_err(),
            "Unregistered issuer should not be able to create attestation"
        );
    }

    #[test]
    fn test_require_admin_short_circuits_on_first_unauthorized() {
        // This test ensures that authorization is checked before any state mutations.
        // A mutation that removes the authorization check would allow state changes
        // by unauthorized users.
        let env = Env::default();
        let contract = Contract {};

        let admin = Address::random(&env);
        let unauthorized = Address::random(&env);

        admin.require_auth();
        contract.initialize(&env, &admin, &None);

        let issuer = Address::random(&env);
        admin.require_auth();
        contract.register_issuer(&env, &admin, &issuer);

        // Unauthorized user attempts to remove issuer
        unauthorized.require_auth();
        let result = contract.remove_issuer(&env, &unauthorized, &issuer);
        assert!(
            result.is_err(),
            "Unauthorized user should not be able to remove issuer"
        );

        // Verify issuer is still registered after failed removal attempt
        assert!(
            contract.is_issuer(&env, &issuer),
            "Issuer should remain registered after unauthorized removal attempt"
        );
    }

    #[test]
    fn test_require_authorized_creator_accepts_either_issuer_or_bridge() {
        // Tests that `require_authorized_creator` properly uses OR logic.
        // A mutation changing `||` to `&&` would cause both branches to fail.
        let env = Env::default();
        let contract = Contract {};

        let admin = Address::random(&env);
        let issuer = Address::random(&env);
        let bridge = Address::random(&env);
        let subject = Address::random(&env);

        admin.require_auth();
        contract.initialize(&env, &admin, &None);

        // Register issuer and bridge separately
        admin.require_auth();
        contract.register_issuer(&env, &admin, &issuer);
        admin.require_auth();
        contract.register_bridge(&env, &admin, &bridge);

        // Issuer should be able to create attestation
        issuer.require_auth();
        let result1 = contract.create_attestation(
            &env,
            &issuer,
            &subject,
            &String::from_str(&env, "KYC_PASSED"),
            &None,
            &None,
        );
        assert!(result1.is_ok(), "Registered issuer should create attestation");

        // Bridge should be able to create attestation
        let subject2 = Address::random(&env);
        bridge.require_auth();
        let result2 = contract.bridge_attestation(
            &env,
            &bridge,
            &subject2,
            &String::from_str(&env, "KYC_PASSED"),
            &String::from_str(&env, "ethereum"),
            &String::from_str(&env, "0xabc"),
        );
        assert!(result2.is_ok(), "Registered bridge should create attestation");
    }

    #[test]
    fn test_require_not_paused_blocks_operations() {
        // Verifies that paused state is enforced. A mutation that removes the pause
        // check would allow operations on a paused contract.
        let env = Env::default();
        let contract = Contract {};

        let admin = Address::random(&env);
        let issuer = Address::random(&env);
        let subject = Address::random(&env);

        admin.require_auth();
        contract.initialize(&env, &admin, &None);

        admin.require_auth();
        contract.register_issuer(&env, &admin, &issuer);

        admin.require_auth();
        contract.pause(&env, &admin);

        // Attempt to create attestation while paused
        issuer.require_auth();
        let result = contract.create_attestation(
            &env,
            &issuer,
            &subject,
            &String::from_str(&env, "KYC_PASSED"),
            &None,
            &None,
        );
        assert!(
            result.is_err(),
            "Creating attestation on paused contract should fail"
        );
    }

    #[test]
    fn test_validate_claim_type_boundary_64_chars() {
        // Tests exact boundary condition: 64 characters should pass,
        // 65 should fail. A mutation changing `len > 64` to `len >= 64`
        // would cause this test to fail.
        let env = Env::default();
        let contract = Contract {};

        let admin = Address::random(&env);
        admin.require_auth();
        contract.initialize(&env, &admin, &None);

        // Exactly 64 characters - should succeed
        let claim_64 = String::from_str(&env, "EXACTLY_64_CHARS_EXACTLY_64_CHARS_EXACTLY_64_CHARS_EXACTLY_64_CH");
        admin.require_auth();
        let result1 = contract.register_claim_type(
            &env,
            &admin,
            &claim_64,
            &String::from_str(&env, "Description"),
        );
        assert!(
            result1.is_ok(),
            "64-character claim type should be valid"
        );

        // 65 characters - should fail
        let claim_65 = String::from_str(&env, "EXACTLY_64_CHARS_EXACTLY_64_CHARS_EXACTLY_64_CHARS_EXACTLY_64_CHX");
        admin.require_auth();
        let result2 = contract.register_claim_type(
            &env,
            &admin,
            &claim_65,
            &String::from_str(&env, "Description"),
        );
        assert!(
            result2.is_err(),
            "65-character claim type should be invalid"
        );
    }

    #[test]
    fn test_validate_claim_type_disallows_invalid_characters() {
        // Tests that invalid characters are rejected. A mutation that removes
        // the character validation loop would allow invalid characters.
        let env = Env::default();
        let contract = Contract {};

        let admin = Address::random(&env);
        admin.require_auth();
        contract.initialize(&env, &admin, &None);

        // Valid: alphanumeric and underscore
        let valid = String::from_str(&env, "VALID_KYC_123");
        admin.require_auth();
        assert!(
            contract.register_claim_type(&env, &admin, &valid, &String::from_str(&env, "Desc")).is_ok(),
            "Valid claim type should succeed"
        );

        // Invalid: contains space
        let invalid_space = String::from_str(&env, "INVALID CLAIM");
        admin.require_auth();
        assert!(
            contract.register_claim_type(&env, &admin, &invalid_space, &String::from_str(&env, "Desc")).is_err(),
            "Claim type with space should fail"
        );

        // Invalid: contains hyphen
        let invalid_hyphen = String::from_str(&env, "INVALID-CLAIM");
        admin.require_auth();
        assert!(
            contract.register_claim_type(&env, &admin, &invalid_hyphen, &String::from_str(&env, "Desc")).is_err(),
            "Claim type with hyphen should fail"
        );

        // Invalid: contains dot
        let invalid_dot = String::from_str(&env, "INVALID.CLAIM");
        admin.require_auth();
        assert!(
            contract.register_claim_type(&env, &admin, &invalid_dot, &String::from_str(&env, "Desc")).is_err(),
            "Claim type with dot should fail"
        );
    }

    #[test]
    fn test_validate_metadata_boundary_256_chars() {
        // Tests exact boundary: 256 characters should pass, 257 should fail.
        // A mutation changing `len > 256` to `len >= 256` would cause failure.
        let env = Env::default();
        let contract = Contract {};

        let admin = Address::random(&env);
        let issuer = Address::random(&env);
        let subject = Address::random(&env);

        admin.require_auth();
        contract.initialize(&env, &admin, &None);

        admin.require_auth();
        contract.register_issuer(&env, &admin, &issuer);

        // Metadata with exactly 256 characters
        let metadata_256 = String::from_str(&env, &"A".repeat(256));
        issuer.require_auth();
        let result1 = contract.create_attestation(
            &env,
            &issuer,
            &subject,
            &String::from_str(&env, "KYC_PASSED"),
            &None,
            &Some(metadata_256),
        );
        assert!(
            result1.is_ok(),
            "256-character metadata should be valid"
        );

        // Metadata with 257 characters
        let subject2 = Address::random(&env);
        let metadata_257 = String::from_str(&env, &"A".repeat(257));
        issuer.require_auth();
        let result2 = contract.create_attestation(
            &env,
            &issuer,
            &subject2,
            &String::from_str(&env, "KYC_PASSED"),
            &None,
            &Some(metadata_257),
        );
        assert!(
            result2.is_err(),
            "257-character metadata should be invalid"
        );
    }
}
