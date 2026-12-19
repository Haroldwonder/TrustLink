//! Storage helpers for TrustLink.
//!
//! Single point of contact between contract logic and on-chain storage.

use crate::constants::{DAY_IN_LEDGERS, DEFAULT_INSTANCE_LIFETIME, MAX_AUDIT_LOG_ENTRIES, MAX_VERSION_HISTORY};
use crate::types::{
    AdminCouncil, Attestation, AttestationBundle, AttestationRequest, AttestationTemplate,
    AttestationVersionSnapshot, AuditEntry, ClaimTypeConstraints, ClaimTypeInfo, CouncilProposal,
    DecayConfig, Delegation, DisputeRecord, Endorsement, Error, ExpirationHook, FeeConfig,
    GlobalStats, IssuerMetadata, IssuerStats, IssuerTier, MultiSigProposal, PendingAdminTransfer,
    RateLimitConfig, StorageLimits, TtlConfig,
};
use soroban_sdk::{contracttype, Address, Env, String, Vec};

#[contracttype]
pub enum StorageKey {
    // Core configuration and admin
    AdminCouncil,
    Version,
    FeeConfig,
    TtlConfig,
    ContractConfig,
    
    // Issuer registry  
    Issuer(Address),
    IssuerMetadata(Address),
    IssuerTier(Address),
    IssuerStats(Address),
    IssuerList,
    
    // Bridge management
    Bridge(Address),
    BridgeList,
    
    // Attestations
    Attestation(String),
    AttestationHistory(String),
    AuditLog(String),
    ValidAttestations(Address),
    
    // Chunked indexes for paginated queries
    SubjectAttestationChunk(Address, u32),
    IssuerAttestationChunk(Address, u32),
    
    // Attestation collections (flat lists)
    SubjectAttestations(Address),
    IssuerAttestations(Address),
    
    // Claim type registry and constraints
    ClaimType(String),
    ClaimTypeList,
    ClaimTypeConstraints(String),
    ClaimTypeCount(String),
    ClaimTypeRateLimit(String),
    
    // Whitelist mode
    IssuerWhitelistMode(Address),
    IssuerWhitelist(Address, Address),
    
    // Global state
    GlobalStats,
    Paused,
    LastIssuanceTime(Address),
    ExpirationHook(Address),
    
    // Multi-sig proposals
    MultiSigProposal(String),
    ProposalIndex(Address),
    
    // Council governance
    CouncilProposal(u32),
    ProposalCounter,
    
    // Attestation requests (grouped under RequestKey to stay within the
    // `#[contracttype]` enum's 50-variant limit).
    Request(RequestKey),
    
    // Bundles
    AttestationBundle(String),
    IssuerBundles(Address),
    SubjectBundles(Address),
    
    // Admin transfer
    PendingAdminTransfer,
    
    // Templates
    AttestationTemplate(Address, String),
    AttestationTemplateList(Address),
    
    // Delegations
    Delegation(Address, Address, String),
    DelegatorIndex(Address),
    
    // Disputes
    Dispute(String),
    IssuerRevocations(Address),
    
    /// Bundle of infrequently-changed, contract-wide singleton settings
    /// (multisig TTL, rate limit config, decay config, council timelock delay,
    /// storage limits). Consolidated into one key to stay within the
    /// `#[contracttype]` enum's 50-variant limit.
    MiscConfig,
    
    // Endorsements and indexes
    Endorsements(String),
    EndorserIndex(Address),
}

/// Sub-key enum for attestation-request storage. Grouped under
/// `StorageKey::Request(RequestKey)` so the four request-related keys count
/// as a single `StorageKey` variant, keeping the enum within Soroban's
/// 50-variant `#[contracttype]` limit.
///
/// **Migration note:** existing on-chain keys written before this grouping
/// used the top-level variants `StorageKey::AttestationRequest`,
/// `StorageKey::IssuerPendingRequests`, `StorageKey::SubjectPendingRequests`,
/// and `StorageKey::RequestNonce`. Any live contract state stored under those
/// old keys will not be reachable via the new `StorageKey::Request(…)` path
/// and must be migrated at upgrade time if continuity is required.
#[contracttype]
#[derive(Clone)]
pub enum RequestKey {
    /// Primary request record. Key param: request ID string.
    Attestation(String),
    /// Ordered list of open request IDs for an issuer. Key param: issuer `Address`.
    IssuerPending(Address),
    /// Ordered list of open request IDs for a subject. Key param: subject `Address`.
    SubjectPending(Address),
    /// Per-subject nonce counter for unique request IDs. Key param: subject `Address`.
    Nonce(Address),
}

/// Composite key mapping a bridge source transaction to the attestation it
/// created. Stored as a separate `contracttype` struct so it doesn't count
/// against the `StorageKey` enum variant limit (#1510).
#[contracttype]
#[derive(Clone)]
pub struct BridgedSourceKey {
    pub source_chain: String,
    pub source_tx: String,
}

/// Composite key for per-issuer-per-claim-type last issuance timestamps.
/// Stored as a separate `contracttype` struct so it doesn't count against
/// the `StorageKey` enum variant limit.
#[contracttype]
#[derive(Clone)]
pub struct ClaimTypeIssuanceKey {
    pub issuer: Address,
    pub claim_type: String,
}

/// Dedicated key for per-claim-type enabled/disabled status.
/// Stored as a separate `contracttype` struct (instead of a `StorageKey`
/// variant) so it cannot collide with the `StorageKey::ClaimType` data key
/// that holds the `ClaimTypeInfo` record for the same claim type string.
#[contracttype]
#[derive(Clone)]
pub struct ClaimTypeStatusKey {
    pub claim_type: String,
}

#[contracttype]
#[derive(Clone)]
struct IssuerHistoryChunkKey {
    issuer: Address,
    chunk_index: u32,
}

#[contracttype]
#[derive(Clone)]
struct IssuerHistoryLengthKey {
    issuer: Address,
}

/// Bundle of infrequently-changed, contract-wide singleton settings, stored
/// under a single `StorageKey::MiscConfig` entry to stay within the
/// `#[contracttype]` enum's 50-variant limit.
#[contracttype]
#[derive(Clone)]
pub struct MiscConfig {
    pub multisig_ttl_days: u32,
    /// `#[contracttype]` structs can't derive `Option<CustomStruct>` fields
    /// directly, so presence is tracked via this flag instead of `Option`.
    pub rate_limit_config_set: bool,
    pub rate_limit_config: RateLimitConfig,
    pub decay_config_set: bool,
    pub decay_config: DecayConfig,
    pub council_timelock_delay: u64,
    pub storage_limits: StorageLimits,
}

impl Default for MiscConfig {
    fn default() -> Self {
        Self {
            multisig_ttl_days: 7,
            rate_limit_config_set: false,
            rate_limit_config: RateLimitConfig { min_issuance_interval: 0 },
            decay_config_set: false,
            decay_config: DecayConfig::default(),
            council_timelock_delay: 0,
            storage_limits: StorageLimits::default(),
        }
    }
}

fn get_misc_config(env: &Env) -> MiscConfig {
    env.storage().instance().get(&StorageKey::MiscConfig).unwrap_or_default()
}

fn set_misc_config(env: &Env, config: &MiscConfig) {
    let ttl = get_ttl_lifetime(env);
    env.storage().instance().set(&StorageKey::MiscConfig, config);
    env.storage().instance().extend_ttl(ttl, ttl);
}

fn get_ttl_lifetime(env: &Env) -> u32 {
    if let Some(config) = env
        .storage()
        .instance()
        .get::<StorageKey, TtlConfig>(&StorageKey::TtlConfig)
    {
        let ttl_days = config.ttl_days.min(crate::constants::MAX_TTL_DAYS).max(1);
        DAY_IN_LEDGERS.saturating_mul(ttl_days)
    } else {
        DEFAULT_INSTANCE_LIFETIME
    }
}

pub struct Storage;

impl Storage {
    pub fn has_admin(env: &Env) -> bool {
        if let Ok(council) = Self::get_admin_council(env) {
            !council.is_empty()
        } else {
            false
        }
    }

    pub fn set_admin(env: &Env, admin: &Address) {
        let _ttl = get_ttl_lifetime(env);
        let mut council = Vec::new(env);
        council.push_back(admin.clone());
        Self::set_admin_council(env, &council);
    }

    pub fn get_admin_council(env: &Env) -> Result<AdminCouncil, Error> {
        env.storage()
            .instance()
            .get(&StorageKey::AdminCouncil)
            .ok_or(Error::NotInitialized)
    }

    pub fn set_admin_council(env: &Env, council: &AdminCouncil) {
        let ttl = get_ttl_lifetime(env);
        env.storage().instance().set(&StorageKey::AdminCouncil, council);
        env.storage().instance().extend_ttl(ttl, ttl);
    }

    pub fn is_admin(env: &Env, address: &Address) -> bool {
        if let Ok(council) = Self::get_admin_council(env) {
            for admin in council.iter() {
                if &admin == address { return true; }
            }
        }
        false
    }

    pub fn add_admin(env: &Env, admin: &Address) {
        let mut council = Self::get_admin_council(env).unwrap_or(Vec::new(env));
        for a in council.iter() {
            if &a == admin { return; }
        }
        council.push_back(admin.clone());
        Self::set_admin_council(env, &council);
    }

    pub fn remove_admin(env: &Env, admin: &Address) {
        let council = Self::get_admin_council(env).unwrap_or(Vec::new(env));
        let mut new_council = Vec::new(env);
        for a in council.iter() {
            if &a != admin { new_council.push_back(a); }
        }
        Self::set_admin_council(env, &new_council);
    }

    pub fn get_admin(env: &Env) -> Result<Address, Error> {
        let council = Self::get_admin_council(env)?;
        council.first().ok_or(Error::NotInitialized)
    }

    pub fn get_council(env: &Env) -> Option<AdminCouncil> {
        env.storage().instance().get(&StorageKey::AdminCouncil)
    }

    pub fn set_council(env: &Env, council: &AdminCouncil) {
        Self::set_admin_council(env, council);
    }

    pub fn set_version(env: &Env, version: &String) {
        env.storage().instance().set(&StorageKey::Version, version);
    }

    pub fn get_version(env: &Env) -> Option<String> {
        env.storage().instance().get(&StorageKey::Version)
    }

    pub fn set_fee_config(env: &Env, fee_config: &FeeConfig) {
        let ttl = get_ttl_lifetime(env);
        env.storage().instance().set(&StorageKey::FeeConfig, fee_config);
        env.storage().instance().extend_ttl(ttl, ttl);
    }

    pub fn get_fee_config(env: &Env) -> Option<FeeConfig> {
        env.storage().instance().get(&StorageKey::FeeConfig)
    }

    pub fn set_ttl_config(env: &Env, ttl_config: &TtlConfig) {
        let ttl = get_ttl_lifetime(env);
        env.storage().instance().set(&StorageKey::TtlConfig, ttl_config);
        env.storage().instance().extend_ttl(ttl, ttl);
    }

    pub fn get_ttl_config(env: &Env) -> Option<TtlConfig> {
        env.storage().instance().get(&StorageKey::TtlConfig)
    }

    pub fn set_contract_config(env: &Env, config: &crate::types::ContractConfig) {
        let ttl = get_ttl_lifetime(env);
        env.storage().instance().set(&StorageKey::ContractConfig, config);
        env.storage().instance().extend_ttl(ttl, ttl);
    }

    pub fn get_contract_config(env: &Env) -> Option<crate::types::ContractConfig> {
        env.storage().instance().get(&StorageKey::ContractConfig)
    }

    pub fn is_issuer(env: &Env, address: &Address) -> bool {
        env.storage().persistent().has(&StorageKey::Issuer(address.clone()))
    }

    /// Add `issuer` to the registry and refresh its TTL. Also initialize with Basic tier.
    pub fn add_issuer(env: &Env, issuer: &Address) {
        let key = StorageKey::Issuer(issuer.clone());
        let ttl = get_ttl_lifetime(env);
        env.storage().persistent().set(&key, &true);
        env.storage().persistent().extend_ttl(&key, DEFAULT_INSTANCE_LIFETIME, DEFAULT_INSTANCE_LIFETIME);

        let metadata = crate::types::IssuerMetadata {
            name: String::from_str(env, ""),
            url: String::from_str(env, ""),
            description: String::from_str(env, ""),
        };
        let metadata_key = StorageKey::IssuerMetadata(issuer.clone());
        env.storage().persistent().set(&metadata_key, &metadata);
        env.storage().persistent().extend_ttl(&metadata_key, DEFAULT_INSTANCE_LIFETIME, DEFAULT_INSTANCE_LIFETIME);
        // Explicitly initialise to Basic so get_issuer_tier always returns Some(...)
        // for a registered issuer — the Some/None distinction mirrors is_issuer.
        Self::set_issuer_tier(env, issuer, &crate::types::IssuerTier::Basic);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
        // Maintain ordered IssuerList
        let mut list = Self::get_issuer_list(env);
        for existing in list.iter() {
            if &existing == issuer {
                return;
            }
        }
        list.push_back(issuer.clone());
        let list_key = StorageKey::IssuerList;
        env.storage().persistent().set(&list_key, &list);
        env.storage().persistent().extend_ttl(&list_key, ttl, ttl);
    }

    pub fn remove_issuer(env: &Env, issuer: &Address) {
        env.storage().persistent().remove(&StorageKey::Issuer(issuer.clone()));
        env.storage().persistent().remove(&StorageKey::IssuerMetadata(issuer.clone()));
        // Clear tier so a re-registered issuer always starts at Basic.
        env.storage().persistent().remove(&StorageKey::IssuerTier(issuer.clone()));
        // Clear rate-limit state so stale timestamps don't carry over.
        env.storage().persistent().remove(&StorageKey::LastIssuanceTime(issuer.clone()));
        // Clear whitelist mode; subjects whitelisted for this address are
        // not deleted here (they are per-subject rows) but become unreachable
        // because is_issuer returns false. An admin can clean them manually.
        env.storage().persistent().remove(&StorageKey::IssuerWhitelistMode(issuer.clone()));
        // IssuerStats and IssuerRevocations are intentionally retained for
        // reputation history: the counts are still meaningful after removal.
    }


    pub fn get_issuer_list(env: &Env) -> Vec<Address> {
        env.storage()
            .persistent()
            .get(&StorageKey::IssuerList)
            .unwrap_or(Vec::new(env))
    }

    pub fn is_bridge(env: &Env, address: &Address) -> bool {
        env.storage().persistent().has(&StorageKey::Bridge(address.clone()))
    }

    pub fn is_source_bridged(env: &Env, source_chain: &String, source_tx: &String) -> bool {
        let key = BridgedSourceKey { source_chain: source_chain.clone(), source_tx: source_tx.clone() };
        env.storage().persistent().has(&key)
    }

    /// Record that this source transaction produced `attestation_id`, so a
    /// later relay of the same transaction is rejected (#1510).
    pub fn set_source_bridged(env: &Env, source_chain: &String, source_tx: &String, attestation_id: &String) {
        let key = BridgedSourceKey { source_chain: source_chain.clone(), source_tx: source_tx.clone() };
        let ttl = get_ttl_lifetime(env);
        env.storage().persistent().set(&key, attestation_id);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    pub fn add_bridge(env: &Env, bridge: &Address) {
        let key = StorageKey::Bridge(bridge.clone());
        let ttl = get_ttl_lifetime(env);
        env.storage().persistent().set(&key, &true);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
        // Maintain ordered BridgeList
        let mut list = Self::get_bridge_list(env);
        for existing in list.iter() {
            if &existing == bridge {
                return;
            }
        }
        list.push_back(bridge.clone());
        let list_key = StorageKey::BridgeList;
        env.storage().persistent().set(&list_key, &list);
        env.storage().persistent().extend_ttl(&list_key, ttl, ttl);
    }

    pub fn remove_bridge(env: &Env, bridge: &Address) {
        env.storage().persistent().remove(&StorageKey::Bridge(bridge.clone()));
        // Filter the address out of the ordered BridgeList so it stays consistent.
        let ttl = get_ttl_lifetime(env);
        let list = Self::get_bridge_list(env);
        let mut updated = Vec::new(env);
        for existing in list.iter() {
            if &existing != bridge {
                updated.push_back(existing);
            }
        }
        let list_key = StorageKey::BridgeList;
        env.storage().persistent().set(&list_key, &updated);
        env.storage().persistent().extend_ttl(&list_key, ttl, ttl);
    }

    pub fn get_bridge_list(env: &Env) -> Vec<Address> {
        env.storage()
            .persistent()
            .get(&StorageKey::BridgeList)
            .unwrap_or(Vec::new(env))
    }

    pub fn has_attestation(env: &Env, id: &String) -> bool {
        env.storage().persistent().has(&StorageKey::Attestation(id.clone()))
    }

    pub fn set_attestation(env: &Env, attestation: &Attestation) {
        let key = StorageKey::Attestation(attestation.id.clone());
        let ttl = get_ttl_lifetime(env);
        env.storage().persistent().set(&key, attestation);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    pub fn get_attestation(env: &Env, id: &String) -> Result<Attestation, Error> {
        env.storage().persistent().get(&StorageKey::Attestation(id.clone())).ok_or(Error::NotFound)
    }

    pub fn get_subject_attestations(env: &Env, subject: &Address) -> Vec<String> {
        env.storage().persistent().get(&StorageKey::SubjectAttestations(subject.clone())).unwrap_or(Vec::new(env))
    }

    pub fn add_subject_attestation(env: &Env, subject: &Address, attestation_id: &String) {
        let key = StorageKey::SubjectAttestations(subject.clone());
        let ttl = get_ttl_lifetime(env);
        let mut list = Self::get_subject_attestations(env, subject);
        list.push_back(attestation_id.clone());
        env.storage().persistent().set(&key, &list);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    pub fn remove_subject_attestation(env: &Env, subject: &Address, attestation_id: &String) {
        let key = StorageKey::SubjectAttestations(subject.clone());
        let ttl = get_ttl_lifetime(env);
        let existing = Self::get_subject_attestations(env, subject);
        let mut updated = Vec::new(env);
        for id in existing.iter() {
            if &id != attestation_id { updated.push_back(id); }
        }
        env.storage().persistent().set(&key, &updated);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    pub fn get_issuer_attestations(env: &Env, issuer: &Address) -> Vec<String> {
        env.storage().persistent().get(&StorageKey::IssuerAttestations(issuer.clone())).unwrap_or(Vec::new(env))
    }

    pub fn add_issuer_attestation(env: &Env, issuer: &Address, attestation_id: &String) {
        let key = StorageKey::IssuerAttestations(issuer.clone());
        let ttl = get_ttl_lifetime(env);
        let mut list = Self::get_issuer_attestations(env, issuer);
        list.push_back(attestation_id.clone());
        env.storage().persistent().set(&key, &list);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
        ChunkedIndex::append_issuer_history(env, issuer, attestation_id);
    }

    /// Append multiple attestation IDs to the issuer index in a single write.
    ///
    /// Used by `create_attestations_batch` to replace N per-item writes with
    /// one read + one write regardless of batch size.
    pub fn add_issuer_attestations_bulk(env: &Env, issuer: &Address, attestation_ids: &Vec<String>) {
        if attestation_ids.is_empty() {
            return;
        }
        let key = StorageKey::IssuerAttestations(issuer.clone());
        let ttl = get_ttl_lifetime(env);
        let mut list = Self::get_issuer_attestations(env, issuer);
        for id in attestation_ids.iter() {
            list.push_back(id);
        }
        env.storage().persistent().set(&key, &list);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
        ChunkedIndex::append_issuer_history_bulk(env, issuer, attestation_ids);
    }

    pub fn remove_issuer_attestation(env: &Env, issuer: &Address, attestation_id: &String) {
        // Remove from the chunked index (primary listing path).
        ChunkedIndex::remove_issuer(env, issuer, attestation_id);

        // Also remove from the legacy flat IssuerAttestations list so that the
        // per-issuer limit check, get_issuer_attestation_count, and the expiring /
        // revocation-list queries never count revoked attestations.
        let key = StorageKey::IssuerAttestations(issuer.clone());
        let ttl = get_ttl_lifetime(env);
        let list = Self::get_issuer_attestations(env, issuer);
        let mut updated = Vec::new(env);
        for id in list.iter() {
            if &id != attestation_id {
                updated.push_back(id);
            }
        }
        env.storage().persistent().set(&key, &updated);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    /// Persist `metadata` for `issuer` and refresh its TTL.
    pub fn set_issuer_metadata(env: &Env, issuer: &Address, metadata: &IssuerMetadata) {
        let key = StorageKey::IssuerMetadata(issuer.clone());
        let ttl = get_ttl_lifetime(env);
        env.storage().persistent().set(&key, metadata);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    pub fn get_issuer_metadata(env: &Env, issuer: &Address) -> Option<IssuerMetadata> {
        env.storage().persistent().get(&StorageKey::IssuerMetadata(issuer.clone()))
    }

    pub fn set_claim_type(env: &Env, info: &ClaimTypeInfo) {
        let key = StorageKey::ClaimType(info.claim_type.clone());
        let is_new = !env.storage().persistent().has(&key);
        let ttl = get_ttl_lifetime(env);
        env.storage().persistent().set(&key, info);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
        if is_new {
            let list_key = StorageKey::ClaimTypeList;
            let mut list: Vec<String> = env.storage().persistent().get(&list_key).unwrap_or(Vec::new(env));
            list.push_back(info.claim_type.clone());
            env.storage().persistent().set(&list_key, &list);
            env.storage().persistent().extend_ttl(&list_key, ttl, ttl);
        }
    }

    pub fn get_claim_type(env: &Env, claim_type: &String) -> Option<ClaimTypeInfo> {
        env.storage().persistent().get(&StorageKey::ClaimType(claim_type.clone()))
    }

    pub fn get_claim_type_status(env: &Env, claim_type: &String) -> crate::types::ClaimTypeStatus {
        let key = ClaimTypeStatusKey { claim_type: claim_type.clone() };
        env.storage()
            .instance()
            .get(&key)
            .unwrap_or(crate::types::ClaimTypeStatus::Active)
    }

    pub fn set_claim_type_status(env: &Env, claim_type: &String, status: crate::types::ClaimTypeStatus) {
        let key = ClaimTypeStatusKey { claim_type: claim_type.clone() };
        env.storage().instance().set(&key, &status);
        env.storage()
            .instance()
            .extend_ttl(DEFAULT_INSTANCE_LIFETIME, DEFAULT_INSTANCE_LIFETIME);
    }

    pub fn get_claim_type_list(env: &Env) -> Vec<String> {
        env.storage().persistent().get(&StorageKey::ClaimTypeList).unwrap_or(Vec::new(env))
    }


    pub fn set_claim_type_constraints(env: &Env, claim_type: &String, constraints: &crate::types::ClaimTypeConstraints) {
        let key = StorageKey::ClaimTypeConstraints(claim_type.clone());
        let ttl = get_ttl_lifetime(env);
        env.storage().persistent().set(&key, constraints);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    pub fn get_claim_type_constraints(env: &Env, claim_type: &String) -> Option<crate::types::ClaimTypeConstraints> {
        env.storage().persistent().get(&StorageKey::ClaimTypeConstraints(claim_type.clone()))
    }

    pub fn remove_claim_type_constraints(env: &Env, claim_type: &String) {
        env.storage().persistent().remove(&StorageKey::ClaimTypeConstraints(claim_type.clone()));
    }

    pub fn set_whitelist_mode(env: &Env, issuer: &Address, enabled: bool) {
        let key = StorageKey::IssuerWhitelistMode(issuer.clone());
        let ttl = get_ttl_lifetime(env);
        env.storage().persistent().set(&key, &enabled);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    pub fn is_whitelist_mode(env: &Env, issuer: &Address) -> bool {
        env.storage().persistent().get(&StorageKey::IssuerWhitelistMode(issuer.clone())).unwrap_or(false)
    }

    pub fn set_whitelist_enabled(env: &Env, issuer: &Address, enabled: bool) {
        Self::set_whitelist_mode(env, issuer, enabled);
    }

    pub fn is_whitelist_enabled(env: &Env, issuer: &Address) -> bool {
        Self::is_whitelist_mode(env, issuer)
    }

    pub fn is_whitelisted(env: &Env, issuer: &Address, subject: &Address) -> bool {
        env.storage().persistent().has(&StorageKey::IssuerWhitelist(issuer.clone(), subject.clone()))
    }

    pub fn add_to_whitelist(env: &Env, issuer: &Address, subject: &Address) {
        let key = StorageKey::IssuerWhitelist(issuer.clone(), subject.clone());
        let ttl = get_ttl_lifetime(env);
        env.storage().persistent().set(&key, &true);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    /// Retrieve a council proposal by ID.
    pub fn get_proposal(env: &Env, id: u32) -> Option<CouncilProposal> {
        env.storage().persistent().get(&StorageKey::CouncilProposal(id))
    }

    /// Persist a council proposal.
    pub fn set_proposal(env: &Env, proposal: &CouncilProposal) {
        let key = StorageKey::CouncilProposal(proposal.id);
        let ttl = get_ttl_lifetime(env);
        env.storage().persistent().set(&key, proposal);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    pub fn remove_from_whitelist(env: &Env, issuer: &Address, subject: &Address) {
        env.storage().persistent().remove(&StorageKey::IssuerWhitelist(issuer.clone(), subject.clone()));
    }

    pub fn set_paused(env: &Env, paused: bool) {
        env.storage().instance().set(&StorageKey::Paused, &paused);
        env.storage().instance().extend_ttl(DEFAULT_INSTANCE_LIFETIME, DEFAULT_INSTANCE_LIFETIME);
    }

    pub fn is_paused(env: &Env) -> bool {
        env.storage().instance().get(&StorageKey::Paused).unwrap_or(false)
    }

    pub fn get_global_stats(env: &Env) -> GlobalStats {
        Self::get_global_stats_raw(env)
    }

    pub fn get_global_stats_raw(env: &Env) -> GlobalStats {
        env.storage()
            .instance()
            .get(&StorageKey::GlobalStats)
            .unwrap_or(GlobalStats { total_attestations: 0, total_revocations: 0, total_issuers: 0 })
    }

    pub fn set_global_stats(env: &Env, stats: &GlobalStats) {
        Self::set_global_stats_raw(env, stats)
    }

    fn set_global_stats_raw(env: &Env, stats: &GlobalStats) {
        let ttl = get_ttl_lifetime(env);
        env.storage().instance().set(&StorageKey::GlobalStats, stats);
        env.storage().instance().extend_ttl(ttl, ttl);
    }

    /// Increment `total_attestations` by `count`.
    pub fn increment_total_attestations(env: &Env, count: u64) {
        let mut stats = Self::get_global_stats(env);
        stats.total_attestations = stats.total_attestations.saturating_add(count);
        Self::set_global_stats(env, &stats);
    }

    pub fn increment_total_revocations(env: &Env, by: u64) {
        let mut s = Self::get_global_stats_raw(env);
        s.total_revocations = s.total_revocations.saturating_add(by);
        Self::set_global_stats_raw(env, &s);
    }

    pub fn increment_total_issuers(env: &Env) {
        let mut s = Self::get_global_stats_raw(env);
        s.total_issuers = s.total_issuers.saturating_add(1);
        Self::set_global_stats_raw(env, &s);
    }

    pub fn decrement_total_issuers(env: &Env) {
        let mut s = Self::get_global_stats_raw(env);
        s.total_issuers = s.total_issuers.saturating_sub(1);
        Self::set_global_stats_raw(env, &s);
    }

    pub fn get_issuer_stats(env: &Env, issuer: &Address) -> IssuerStats {
        env.storage().persistent().get(&StorageKey::IssuerStats(issuer.clone()))
            .unwrap_or(IssuerStats { total_issued: 0 })
    }

    pub fn set_issuer_stats(env: &Env, issuer: &Address, stats: &IssuerStats) {
        let key = StorageKey::IssuerStats(issuer.clone());
        let ttl = get_ttl_lifetime(env);
        env.storage().persistent().set(&key, stats);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    pub fn increment_issuer_stats(env: &Env, issuer: &Address, count: u32) {
        let mut stats = Self::get_issuer_stats(env, issuer);
        stats.total_issued = stats.total_issued.saturating_add(count as u64);
        Self::set_issuer_stats(env, issuer, &stats);
    }

    pub fn set_issuer_tier(env: &Env, issuer: &Address, tier: &IssuerTier) {
        let key = StorageKey::IssuerTier(issuer.clone());
        let ttl = get_ttl_lifetime(env);
        env.storage().persistent().set(&key, tier);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    pub fn get_issuer_tier(env: &Env, issuer: &Address) -> Option<IssuerTier> {
        env.storage().persistent().get(&StorageKey::IssuerTier(issuer.clone()))
    }

    pub fn get_limits(env: &Env) -> StorageLimits {
        get_misc_config(env).storage_limits
    }

    /// Read the current `MiscConfig` bundle (used to capture old values before
    /// an admin setter mutates one of its fields).
    pub fn get_misc_config(env: &Env) -> MiscConfig {
        get_misc_config(env)
    }

    pub fn set_limits(env: &Env, limits: &StorageLimits) {
        let mut config = get_misc_config(env);
        config.storage_limits = limits.clone();
        set_misc_config(env, &config);
    }

    pub fn get_rate_limit_config(env: &Env) -> Option<RateLimitConfig> {
        let misc = get_misc_config(env);
        if misc.rate_limit_config_set { Some(misc.rate_limit_config) } else { None }
    }

    pub fn set_rate_limit_config(env: &Env, config: &RateLimitConfig) {
        let mut misc = get_misc_config(env);
        misc.rate_limit_config_set = true;
        misc.rate_limit_config = config.clone();
        set_misc_config(env, &misc);
    }

    pub fn get_last_issuance_time(env: &Env, issuer: &Address) -> Option<u64> {
        env.storage().persistent().get(&StorageKey::LastIssuanceTime(issuer.clone()))
    }

    pub fn set_last_issuance_time(env: &Env, issuer: &Address, timestamp: u64) {
        let key = StorageKey::LastIssuanceTime(issuer.clone());
        let ttl = get_ttl_lifetime(env);
        env.storage().persistent().set(&key, &timestamp);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    pub fn get_multisig_proposal(env: &Env, proposal_id: &String) -> Result<MultiSigProposal, Error> {
        env.storage().persistent().get(&StorageKey::MultiSigProposal(proposal_id.clone())).ok_or(Error::NotFound)
    }

    pub fn set_multisig_proposal(env: &Env, proposal: &MultiSigProposal) {
        let key = StorageKey::MultiSigProposal(proposal.id.clone());
        let ttl = get_ttl_lifetime(env);
        env.storage().persistent().set(&key, proposal);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    /// Get the per-claim-type rate limit override for a claim type, or None if not set.
    pub fn get_claim_type_rate_limit(env: &Env, claim_type: &String) -> Option<u64> {
        env.storage()
            .instance()
            .get(&StorageKey::ClaimTypeRateLimit(claim_type.clone()))
    }

    /// Set a per-claim-type rate limit override.
    pub fn set_claim_type_rate_limit(env: &Env, claim_type: &String, interval_secs: u64) {
        let ttl = get_ttl_lifetime(env);
        env.storage()
            .instance()
            .set(&StorageKey::ClaimTypeRateLimit(claim_type.clone()), &interval_secs);
        env.storage().instance().extend_ttl(ttl, ttl);
    }

    pub fn get_audit_log(env: &Env, attestation_id: &String) -> Vec<AuditEntry> {
        env.storage().persistent().get(&StorageKey::AuditLog(attestation_id.clone())).unwrap_or(Vec::new(env))
    }

    pub fn append_audit_entry(env: &Env, attestation_id: &String, entry: &AuditEntry) {
        let key = StorageKey::AuditLog(attestation_id.clone());
        let ttl = get_ttl_lifetime(env);
        let mut log = Self::get_audit_log(env, attestation_id);
        // Cap the log at MAX_AUDIT_LOG_ENTRIES to prevent unbounded growth that
        // would eventually make the entry too large to revoke (issue #1549).
        if log.len() >= MAX_AUDIT_LOG_ENTRIES {
            let drop = log.len() - MAX_AUDIT_LOG_ENTRIES + 1;
            let mut trimmed = Vec::new(env);
            for i in drop..log.len() {
                if let Some(e) = log.get(i) {
                    trimmed.push_back(e);
                }
            }
            log = trimmed;
        }
        log.push_back(entry.clone());
        env.storage().persistent().set(&key, &log);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    pub fn get_expiration_hook(env: &Env, subject: &Address) -> Option<ExpirationHook> {
        env.storage().persistent().get(&StorageKey::ExpirationHook(subject.clone()))
    }

    pub fn set_expiration_hook(env: &Env, subject: &Address, hook: &ExpirationHook) {
        let key = StorageKey::ExpirationHook(subject.clone());
        let ttl = get_ttl_lifetime(env);
        env.storage().persistent().set(&key, hook);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    pub fn remove_expiration_hook(env: &Env, subject: &Address) {
        env.storage().persistent().remove(&StorageKey::ExpirationHook(subject.clone()));
    }

    pub fn get_multisig_ttl_days(env: &Env) -> u32 {
        get_misc_config(env).multisig_ttl_days
    }

    pub fn next_proposal_id(env: &Env) -> u32 {
        let current: u32 = env.storage().instance().get(&StorageKey::ProposalCounter).unwrap_or(0);
        let next = current + 1;
        env.storage().instance().set(&StorageKey::ProposalCounter, &next);
        next
    }

    // -------------------------------------------------------------------------
    // Attestation requests
    // -------------------------------------------------------------------------

    pub fn get_attestation_request(env: &Env, request_id: &String) -> Result<AttestationRequest, Error> {
        env.storage()
            .persistent()
            .get(&StorageKey::Request(RequestKey::Attestation(request_id.clone())))
            .ok_or(Error::NotFound)
    }

    pub fn set_attestation_request(env: &Env, request: &AttestationRequest) {
        let key = StorageKey::Request(RequestKey::Attestation(request.id.clone()));
        let ttl = get_ttl_lifetime(env);
        env.storage().persistent().set(&key, request);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    pub fn get_issuer_pending_requests(env: &Env, issuer: &Address) -> Vec<String> {
        env.storage()
            .persistent()
            .get(&StorageKey::Request(RequestKey::IssuerPending(issuer.clone())))
            .unwrap_or(Vec::new(env))
    }

    pub fn add_issuer_pending_request(env: &Env, issuer: &Address, request_id: &String) {
        let key = StorageKey::Request(RequestKey::IssuerPending(issuer.clone()));
        let ttl = get_ttl_lifetime(env);
        let mut list = Self::get_issuer_pending_requests(env, issuer);
        list.push_back(request_id.clone());
        env.storage().persistent().set(&key, &list);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    pub fn remove_issuer_pending_request(env: &Env, issuer: &Address, request_id: &String) {
        let key = StorageKey::Request(RequestKey::IssuerPending(issuer.clone()));
        let ttl = get_ttl_lifetime(env);
        let existing = Self::get_issuer_pending_requests(env, issuer);
        let mut updated = Vec::new(env);
        for id in existing.iter() {
            if &id != request_id {
                updated.push_back(id);
            }
        }
        env.storage().persistent().set(&key, &updated);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    // ── Delegation ────────────────────────────────────────────────────────────

    pub fn set_delegation(env: &Env, delegation: &crate::types::Delegation) {
        let key = StorageKey::Delegation(
            delegation.delegator.clone(),
            delegation.delegate.clone(),
            delegation.claim_type.clone(),
        );
        let ttl = get_ttl_lifetime(env);
        env.storage().persistent().set(&key, delegation);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
        let idx_key = StorageKey::DelegatorIndex(delegation.delegator.clone());
        let mut index: Vec<(Address, String)> = env.storage().persistent().get(&idx_key).unwrap_or(Vec::new(env));
        let entry = (delegation.delegate.clone(), delegation.claim_type.clone());
        if !index.contains(&entry) {
            index.push_back(entry);
            env.storage().persistent().set(&idx_key, &index);
            env.storage().persistent().extend_ttl(&idx_key, ttl, ttl);
        }
    }

    pub fn get_delegation(
        env: &Env,
        delegator: &Address,
        delegate: &Address,
        claim_type: &String,
    ) -> Option<crate::types::Delegation> {
        let key = StorageKey::Delegation(delegator.clone(), delegate.clone(), claim_type.clone());
        env.storage().persistent().get(&key)
    }

    pub fn remove_delegation(
        env: &Env,
        delegator: &Address,
        delegate: &Address,
        claim_type: &String,
    ) {
        let key = StorageKey::Delegation(delegator.clone(), delegate.clone(), claim_type.clone());
        env.storage().persistent().remove(&key);
    }

    // ── Attestation requests ──────────────────────────────────────────────────

    pub fn get_request(env: &Env, request_id: &String) -> Result<crate::types::AttestationRequest, crate::types::Error> {
        env.storage()
            .persistent()
            .get(&StorageKey::Request(RequestKey::Attestation(request_id.clone())))
            .ok_or(crate::types::Error::NotFound)
    }

    pub fn set_request(env: &Env, request: &crate::types::AttestationRequest) {
        let key = StorageKey::Request(RequestKey::Attestation(request.id.clone()));
        let ttl = get_ttl_lifetime(env);
        env.storage().persistent().set(&key, request);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    pub fn get_pending_request_ids(env: &Env, issuer: &Address) -> Vec<String> {
        env.storage()
            .persistent()
            .get(&StorageKey::Request(RequestKey::IssuerPending(issuer.clone())))
            .unwrap_or(Vec::new(env))
    }

    pub fn add_pending_request(env: &Env, issuer: &Address, request_id: &String) {
        let key = StorageKey::Request(RequestKey::IssuerPending(issuer.clone()));
        let ttl = get_ttl_lifetime(env);
        let mut list = Self::get_pending_request_ids(env, issuer);
        list.push_back(request_id.clone());
        env.storage().persistent().set(&key, &list);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    pub fn remove_pending_request(env: &Env, issuer: &Address, request_id: &String) {
        let key = StorageKey::Request(RequestKey::IssuerPending(issuer.clone()));
        let ttl = get_ttl_lifetime(env);
        let existing = Self::get_pending_request_ids(env, issuer);
        let mut updated = Vec::new(env);
        for id in existing.iter() {
            if &id != request_id {
                updated.push_back(id);
            }
        }
        env.storage().persistent().set(&key, &updated);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    // Per-subject request index for get_requests_by_subject
    pub fn get_subject_request_ids(env: &Env, subject: &Address) -> Vec<String> {
        env.storage()
            .persistent()
            .get(&StorageKey::Request(RequestKey::SubjectPending(subject.clone())))
            .unwrap_or(Vec::new(env))
    }

    pub fn add_subject_request(env: &Env, subject: &Address, request_id: &String) {
        let key = StorageKey::Request(RequestKey::SubjectPending(subject.clone()));
        let ttl = get_ttl_lifetime(env);
        let mut list = Self::get_subject_request_ids(env, subject);
        list.push_back(request_id.clone());
        env.storage().persistent().set(&key, &list);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    // Per-subject nonce counter for unique request IDs
    pub fn get_request_nonce(env: &Env, subject: &Address) -> u64 {
        env.storage()
            .persistent()
            .get(&StorageKey::Request(RequestKey::Nonce(subject.clone())))
            .unwrap_or(0u64)
    }

    pub fn get_and_increment_request_nonce(env: &Env, subject: &Address) -> u64 {
        let key = StorageKey::Request(RequestKey::Nonce(subject.clone()));
        let ttl = get_ttl_lifetime(env);
        let current: u64 = env.storage().persistent().get(&key).unwrap_or(0u64);
        env.storage().persistent().set(&key, &(current + 1));
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
        current
    }

    // Per-subject request index for get_requests_by_subject
    pub fn get_subject_request_ids(env: &Env, subject: &Address) -> Vec<String> {
        env.storage()
            .persistent()
            .get(&StorageKey::Request(RequestKey::SubjectPending(subject.clone())))
            .unwrap_or(Vec::new(env))
    }

    pub fn add_subject_request(env: &Env, subject: &Address, request_id: &String) {
        let key = StorageKey::Request(RequestKey::SubjectPending(subject.clone()));
        let ttl = get_ttl_lifetime(env);
        let mut list = Self::get_subject_request_ids(env, subject);
        list.push_back(request_id.clone());
        env.storage().persistent().set(&key, &list);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    // Per-subject nonce counter for unique request IDs
    pub fn get_request_nonce(env: &Env, subject: &Address) -> u64 {
        env.storage()
            .persistent()
            .get(&StorageKey::Request(RequestKey::Nonce(subject.clone())))
            .unwrap_or(0u64)
    }

    pub fn get_and_increment_request_nonce(env: &Env, subject: &Address) -> u64 {
        let key = StorageKey::Request(RequestKey::Nonce(subject.clone()));
        let ttl = get_ttl_lifetime(env);
        let current: u64 = env.storage().persistent().get(&key).unwrap_or(0u64);
        env.storage().persistent().set(&key, &(current + 1));
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
        current
    }

    pub fn cleanup_expired_requests(env: &Env, issuer: &Address) {
        let key = StorageKey::Request(RequestKey::IssuerPending(issuer.clone()));
        let ttl = get_ttl_lifetime(env);
        let current_time = env.ledger().timestamp();
        let existing = Self::get_pending_request_ids(env, issuer);
        let mut updated = Vec::new(env);
        for id in existing.iter() {
            if let Ok(mut req) = Self::get_request(env, &id) {
                if current_time < req.expires_at {
                    updated.push_back(id);
                } else {
                    // Persist the Expired status so that get_request returns
                    // RequestStatus::Expired rather than the stale Pending value.
                    req.status = crate::types::RequestStatus::Expired;
                    let req_key = StorageKey::Request(RequestKey::Attestation(req.id.clone()));
                    env.storage().persistent().set(&req_key, &req);
                    env.storage().persistent().extend_ttl(&req_key, ttl, ttl);
                    crate::events::Events::request_expired(
                        env,
                        &req.id,
                        issuer,
                        &req.subject,
                        req.expires_at,
                    );
                }
            }
        }
        env.storage().persistent().set(&key, &updated);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    // ── Pending admin transfer ────────────────────────────────────────────────

    pub fn set_pending_admin_transfer(env: &Env, transfer: &PendingAdminTransfer) {
        let ttl = get_ttl_lifetime(env);
        env.storage().instance().set(&StorageKey::PendingAdminTransfer, transfer);
        env.storage().instance().extend_ttl(ttl, ttl);
    }

    pub fn get_pending_admin_transfer(env: &Env) -> Option<PendingAdminTransfer> {
        env.storage().instance().get(&StorageKey::PendingAdminTransfer)
    }

    pub fn remove_pending_admin_transfer(env: &Env) {
        env.storage().instance().remove(&StorageKey::PendingAdminTransfer);
    }

    // ── Attestation templates ─────────────────────────────────────────────────

    pub fn set_template(env: &Env, issuer: &Address, template_id: &String, template: &AttestationTemplate) {
        let key = StorageKey::AttestationTemplate(issuer.clone(), template_id.clone());
        let ttl = get_ttl_lifetime(env);
        env.storage().persistent().set(&key, template);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    pub fn get_template(env: &Env, issuer: &Address, template_id: &String) -> Option<AttestationTemplate> {
        env.storage().persistent().get(&StorageKey::AttestationTemplate(issuer.clone(), template_id.clone()))
    }

    pub fn add_to_template_registry(env: &Env, issuer: &Address, template_id: &String) {
        let key = StorageKey::AttestationTemplateList(issuer.clone());
        let ttl = get_ttl_lifetime(env);
        let mut list: Vec<String> = env.storage().persistent().get(&key).unwrap_or(Vec::new(env));
        if !list.contains(template_id) {
            list.push_back(template_id.clone());
            env.storage().persistent().set(&key, &list);
            env.storage().persistent().extend_ttl(&key, ttl, ttl);
        }
    }

    pub fn get_template_registry(env: &Env, issuer: &Address) -> Vec<String> {
        env.storage()
            .persistent()
            .get(&StorageKey::AttestationTemplateList(issuer.clone()))
            .unwrap_or(Vec::new(env))
    }

    // ── Valid attestations index ──────────────────────────────────────────────

    pub fn get_valid_attestations(env: &Env, subject: &Address) -> Vec<String> {
        env.storage()
            .persistent()
            .get(&StorageKey::ValidAttestations(subject.clone()))
            .unwrap_or(Vec::new(env))
    }

    pub fn add_valid_attestation(env: &Env, subject: &Address, attestation_id: &String) {
        let key = StorageKey::ValidAttestations(subject.clone());
        let ttl = get_ttl_lifetime(env);
        let mut list = Self::get_valid_attestations(env, subject);
        list.push_back(attestation_id.clone());
        env.storage().persistent().set(&key, &list);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    pub fn remove_valid_attestation(env: &Env, subject: &Address, attestation_id: &String) {
        let key = StorageKey::ValidAttestations(subject.clone());
        let ttl = get_ttl_lifetime(env);
        let existing = Self::get_valid_attestations(env, subject);
        let mut updated = Vec::new(env);
        for id in existing.iter() {
            if &id != attestation_id {
                updated.push_back(id);
            }
        }
        env.storage().persistent().set(&key, &updated);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    // ── Delegator index ───────────────────────────────────────────────────────

    pub fn get_delegator_index(env: &Env, delegator: &Address) -> Vec<(Address, String)> {
        env.storage()
            .persistent()
            .get(&StorageKey::DelegatorIndex(delegator.clone()))
            .unwrap_or(Vec::new(env))
    }

    // ── Endorser index ────────────────────────────────────────────────────────

    pub fn get_endorsements_by_endorser(env: &Env, endorser: &Address) -> Vec<crate::types::Endorsement> {
        env.storage()
            .persistent()
            .get(&StorageKey::EndorserIndex(endorser.clone()))
            .unwrap_or(Vec::new(env))
    }

    /// Get all endorsements recorded against a given attestation.
    pub fn get_endorsements(env: &Env, attestation_id: &String) -> Vec<crate::types::Endorsement> {
        env.storage()
            .persistent()
            .get(&StorageKey::Endorsements(attestation_id.clone()))
            .unwrap_or(Vec::new(env))
    }

    /// Record a new endorsement against an attestation, and index it by endorser.
    pub fn add_endorsement(env: &Env, attestation_id: &String, endorsement: &crate::types::Endorsement) {
        let ttl = get_ttl_lifetime(env);

        let key = StorageKey::Endorsements(attestation_id.clone());
        let mut list = Self::get_endorsements(env, attestation_id);
        list.push_back(endorsement.clone());
        env.storage().persistent().set(&key, &list);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);

        let idx_key = StorageKey::EndorserIndex(endorsement.endorser.clone());
        let mut by_endorser = Self::get_endorsements_by_endorser(env, &endorsement.endorser);
        by_endorser.push_back(endorsement.clone());
        env.storage().persistent().set(&idx_key, &by_endorser);
        env.storage().persistent().extend_ttl(&idx_key, ttl, ttl);
    }

    // ── Claim type counts ─────────────────────────────────────────────────────

    pub fn get_claim_type_count(env: &Env, claim_type: &String) -> u64 {
        env.storage()
            .persistent()
            .get(&StorageKey::ClaimTypeCount(claim_type.clone()))
            .unwrap_or(0u64)
    }

    pub fn increment_claim_type_count(env: &Env, claim_type: &String) {
        let key = StorageKey::ClaimTypeCount(claim_type.clone());
        let ttl = get_ttl_lifetime(env);
        let current = Self::get_claim_type_count(env, claim_type);
        env.storage().persistent().set(&key, &current.saturating_add(1));
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    pub fn decrement_claim_type_count(env: &Env, claim_type: &String) {
        let key = StorageKey::ClaimTypeCount(claim_type.clone());
        let ttl = get_ttl_lifetime(env);
        let current = Self::get_claim_type_count(env, claim_type);
        env.storage().persistent().set(&key, &current.saturating_sub(1));
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    // ── Attestation version history ───────────────────────────────────────────

    pub fn get_attestation_history(env: &Env, attestation_id: &String) -> Vec<AttestationVersionSnapshot> {
        env.storage()
            .persistent()
            .get(&StorageKey::AttestationHistory(attestation_id.clone()))
            .unwrap_or(Vec::new(env))
    }

    pub fn push_attestation_version(env: &Env, attestation_id: &String, snapshot: &AttestationVersionSnapshot) {
        let key = StorageKey::AttestationHistory(attestation_id.clone());
        let ttl = get_ttl_lifetime(env);
        let mut history = Self::get_attestation_history(env, attestation_id);
        // Cap the history at MAX_VERSION_HISTORY to prevent unbounded growth that
        // would eventually make the entry too large to revoke (issue #1549).
        if history.len() >= MAX_VERSION_HISTORY {
            let drop = history.len() - MAX_VERSION_HISTORY + 1;
            let mut trimmed = Vec::new(env);
            for i in drop..history.len() {
                if let Some(s) = history.get(i) {
                    trimmed.push_back(s);
                }
            }
            history = trimmed;
        }
        history.push_back(snapshot.clone());
        env.storage().persistent().set(&key, &history);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    pub fn get_attestation_version_count(env: &Env, attestation_id: &String) -> u32 {
        Self::get_attestation_history(env, attestation_id).len()
    }

    // ── Decay config ──────────────────────────────────────────────────────────

    pub fn get_decay_config(env: &Env) -> Option<DecayConfig> {
        let misc = get_misc_config(env);
        if misc.decay_config_set { Some(misc.decay_config) } else { None }
    }

    pub fn set_decay_config(env: &Env, config: &DecayConfig) {
        let mut misc = get_misc_config(env);
        misc.decay_config_set = true;
        misc.decay_config = config.clone();
        set_misc_config(env, &misc);
    }

    // ── Dispute records ───────────────────────────────────────────────────────

    pub fn get_dispute(env: &Env, attestation_id: &String) -> Option<DisputeRecord> {
        env.storage().persistent().get(&StorageKey::Dispute(attestation_id.clone()))
    }

    pub fn set_dispute(env: &Env, attestation_id: &String, record: &DisputeRecord) {
        let key = StorageKey::Dispute(attestation_id.clone());
        let ttl = get_ttl_lifetime(env);
        env.storage().persistent().set(&key, record);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    pub fn remove_dispute(env: &Env, attestation_id: &String) {
        env.storage().persistent().remove(&StorageKey::Dispute(attestation_id.clone()));
    }

    // ── Council timelock delay ────────────────────────────────────────────────

    pub fn get_council_timelock_delay(env: &Env) -> u64 {
        get_misc_config(env).council_timelock_delay
    }

    pub fn set_council_timelock_delay(env: &Env, delay_seconds: u64) {
        let mut config = get_misc_config(env);
        config.council_timelock_delay = delay_seconds;
        set_misc_config(env, &config);
    }

    // ── Per-issuer revocation count ───────────────────────────────────────────

    pub fn get_issuer_revocations(env: &Env, issuer: &Address) -> u64 {
        env.storage()
            .persistent()
            .get(&StorageKey::IssuerRevocations(issuer.clone()))
            .unwrap_or(0u64)
    }

    pub fn increment_issuer_revocations(env: &Env, issuer: &Address, by: u64) {
        let key = StorageKey::IssuerRevocations(issuer.clone());
        let ttl = get_ttl_lifetime(env);
        let current = Self::get_issuer_revocations(env, issuer);
        env.storage().persistent().set(&key, &current.saturating_add(by));
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    // ── Per-claim-type last issuance time ─────────────────────────────────────

    pub fn get_last_issuance_time_by_claim_type(env: &Env, issuer: &Address, claim_type: &String) -> Option<u64> {
        let key = ClaimTypeIssuanceKey { issuer: issuer.clone(), claim_type: claim_type.clone() };
        env.storage().persistent().get(&key)
    }

    pub fn set_last_issuance_time_by_claim_type(env: &Env, issuer: &Address, claim_type: &String, timestamp: u64) {
        let key = ClaimTypeIssuanceKey { issuer: issuer.clone(), claim_type: claim_type.clone() };
        let ttl = get_ttl_lifetime(env);
        env.storage().persistent().set(&key, &timestamp);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    // ── Expiry-aware TTL extension ────────────────────────────────────────────

    /// Extend the attestation record and all of its related keys so they remain
    /// live until `attestation.expiration` (or the default TTL window when there
    /// is no expiration). Called on every creation and renewal path.
    ///
    /// Extends: `Attestation(id)`, `ValidAttestations(subject)`, the subject and
    /// issuer `*AttestationChunk` entries, `AuditLog(id)` and
    /// `AttestationHistory(id)`. Only keys that already exist are extended;
    /// keys that have not been written yet (e.g. a history or audit log that is
    /// appended later) are skipped and must be extended after they are written.
    ///
    /// Note: persistent extensions beyond the network's `max_entry_ttl` are
    /// silently clamped by the host, so a long-lived attestation needs periodic
    /// re-extension (see [`Self::bump_attestation_ttl`]) to stay live
    /// for its full expiration window.
    pub fn extend_attestation_ttl_for_expiry(env: &Env, attestation: &Attestation) {
        let default_ttl = get_ttl_lifetime(env);
        let target_ttl = match attestation.expiration {
            Some(ts) => {
                let current = env.ledger().timestamp();
                let secs = ts.saturating_sub(current);
                let days = secs / crate::constants::SECS_PER_DAY;
                (days as u32)
                    .saturating_mul(crate::constants::DAY_IN_LEDGERS)
                    .max(default_ttl)
            }
            None => default_ttl,
        };
        if target_ttl <= default_ttl {
            return;
        }

        let id = &attestation.id;
        let subject = &attestation.subject;
        let issuer = &attestation.issuer;

        extend_persistent_key(env, &StorageKey::Attestation(id.clone()), target_ttl);
        extend_persistent_key(
            env,
            &StorageKey::ValidAttestations(subject.clone()),
            target_ttl,
        );
        extend_persistent_key(env, &StorageKey::AuditLog(id.clone()), target_ttl);
        extend_persistent_key(
            env,
            &StorageKey::AttestationHistory(id.clone()),
            target_ttl,
        );
        extend_chunks_for(env, subject, true, target_ttl);
        extend_chunks_for(env, issuer, false, target_ttl);
    }

    /// Permissionless bump of an attestation's TTL (and all its related keys)
    /// so it stays live until its expiration. Intended to be called by a keeper
    /// job on a periodic schedule, since the host silently clamps persistent
    /// extensions beyond `max_entry_ttl` (roughly 6 months on mainnet).
    pub fn bump_attestation_ttl(env: &Env, attestation_id: &String) -> Result<(), Error> {
        let attestation = Self::get_attestation(env, attestation_id)?;
        Self::extend_attestation_ttl_for_expiry(env, &attestation);
        Ok(())
    }

    /// Extend a single persistent key if it is present in storage.
    fn extend_persistent_key(env: &Env, key: &StorageKey, target_ttl: u32) {
        if env.storage().persistent().has(key) {
            env.storage().persistent().extend_ttl(key, target_ttl, target_ttl);
        }
    }

    /// Extend every existing chunk for `owner` (`true` = subject, `false` =
    /// issuer).
    fn extend_chunks_for(env: &Env, owner: &Address, is_subject: bool, target_ttl: u32) {
        let mut chunk_index = 0u32;
        loop {
            let key = if is_subject {
                StorageKey::SubjectAttestationChunk(owner.clone(), chunk_index)
            } else {
                StorageKey::IssuerAttestationChunk(owner.clone(), chunk_index)
            };
            if !env.storage().persistent().has(&key) {
                break;
            }
            env.storage().persistent().extend_ttl(&key, target_ttl, target_ttl);
            chunk_index += 1;
        }
    }

    /// Retrieve the configured multisig proposal TTL in days (default: 7).
    pub fn get_multisig_ttl(env: &Env) -> u32 {
        get_misc_config(env).multisig_ttl_days
    }

    /// Persist the multisig proposal TTL in days.
    pub fn set_multisig_ttl(env: &Env, days: u32) {
        let mut config = get_misc_config(env);
        config.multisig_ttl_days = days;
        set_misc_config(env, &config);
    }

    /// Return the ordered list of proposal IDs for `subject`.
    pub fn get_proposal_index(env: &Env, subject: &Address) -> Vec<String> {
        env.storage()
            .persistent()
            .get(&StorageKey::ProposalIndex(subject.clone()))
            .unwrap_or(Vec::new(env))
    }

    /// Append `proposal_id` to the proposal index for `subject`.
    pub fn add_to_proposal_index(env: &Env, subject: &Address, proposal_id: &String) {
        let key = StorageKey::ProposalIndex(subject.clone());
        let ttl = get_ttl_lifetime(env);
        let mut index = Self::get_proposal_index(env, subject);
        index.push_back(proposal_id.clone());
        env.storage().persistent().set(&key, &index);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    // ── Attestation Bundles ──────────────────────────────────────────────────

    /// Store metadata for a bundle of attestations.
    pub fn set_bundle(env: &Env, bundle: &crate::types::AttestationBundle) {
        let key = StorageKey::AttestationBundle(bundle.id.clone());
        let ttl = get_ttl_lifetime(env);
        env.storage().persistent().set(&key, bundle);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    /// Retrieve bundle metadata by ID.
    pub fn get_bundle(env: &Env, bundle_id: &String) -> Option<crate::types::AttestationBundle> {
        env.storage()
            .persistent()
            .get(&StorageKey::AttestationBundle(bundle_id.clone()))
    }

    /// Check if a bundle exists.
    pub fn has_bundle(env: &Env, bundle_id: &String) -> bool {
        env.storage()
            .persistent()
            .has(&StorageKey::AttestationBundle(bundle_id.clone()))
    }

    /// Add a bundle ID to an issuer's bundle list.
    pub fn add_issuer_bundle(env: &Env, issuer: &Address, bundle_id: &String) {
        let key = StorageKey::IssuerBundles(issuer.clone());
        let ttl = get_ttl_lifetime(env);
        let mut list: Vec<String> = env.storage().persistent().get(&key).unwrap_or(Vec::new(env));
        list.push_back(bundle_id.clone());
        env.storage().persistent().set(&key, &list);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    /// Get list of all bundles created by an issuer.
    pub fn get_issuer_bundles(env: &Env, issuer: &Address) -> Vec<String> {
        env.storage()
            .persistent()
            .get(&StorageKey::IssuerBundles(issuer.clone()))
            .unwrap_or(Vec::new(env))
    }

    /// Add a bundle ID to a subject's bundle list.
    pub fn add_subject_bundle(env: &Env, subject: &Address, bundle_id: &String) {
        let key = StorageKey::SubjectBundles(subject.clone());
        let ttl = get_ttl_lifetime(env);
        let mut list: Vec<String> = env.storage().persistent().get(&key).unwrap_or(Vec::new(env));
        list.push_back(bundle_id.clone());
        env.storage().persistent().set(&key, &list);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    /// Get list of all bundles issued to a subject.
    pub fn get_subject_bundles(env: &Env, subject: &Address) -> Vec<String> {
        env.storage()
            .persistent()
            .get(&StorageKey::SubjectBundles(subject.clone()))
            .unwrap_or(Vec::new(env))
    }
}

pub fn paginate(env: &Env, list: &Vec<String>, start: u32, limit: u32) -> Vec<String> {
    let mut result = Vec::new(env);
    let len = list.len();
    if start >= len {
        return result;
    }
    // Use saturating_add to prevent overflow when limit is very large (e.g. u32::MAX).
    let end = start.saturating_add(limit).min(len);
    for i in start..end {
        if let Some(item) = list.get(i) {
            result.push_back(item);
        }
    }
    result
}

pub fn paginate_addresses(env: &Env, list: &Vec<Address>, start: u32, limit: u32) -> Vec<Address> {
    let mut result = Vec::new(env);
    let len = list.len();
    if start >= len {
        return result;
    }
    // Use saturating_add to prevent overflow when limit is very large (e.g. u32::MAX).
    let end = start.saturating_add(limit).min(len);
    for i in start..end {
        if let Some(item) = list.get(i) {
            result.push_back(item);
        }
    }
    result
}

/// Default chunk size used when no value has been configured in `ContractConfig`.
const DEFAULT_CHUNK_SIZE: u32 = 50;

/// Returns the configured `ChunkedIndex` chunk size, falling back to
/// `DEFAULT_CHUNK_SIZE` when the contract has not been initialised yet or
/// when `chunk_size` was not explicitly stored.
fn get_chunk_size(env: &Env) -> u32 {
    Storage::get_contract_config(env)
        .map(|cfg| cfg.chunk_size)
        .filter(|&s| s >= 1)
        .unwrap_or(DEFAULT_CHUNK_SIZE)
}

pub struct ChunkedIndex;

impl ChunkedIndex {
    fn subject_chunk_key(subject: &Address, chunk_index: u32) -> StorageKey {
        StorageKey::SubjectAttestationChunk(subject.clone(), chunk_index)
    }

    fn issuer_chunk_key(issuer: &Address, chunk_index: u32) -> StorageKey {
        StorageKey::IssuerAttestationChunk(issuer.clone(), chunk_index)
    }

    fn get_subject_chunk(env: &Env, subject: &Address, chunk_index: u32) -> Vec<String> {
        env.storage()
            .persistent()
            .get(&Self::subject_chunk_key(subject, chunk_index))
            .unwrap_or(Vec::new(env))
    }

    fn get_issuer_chunk(env: &Env, issuer: &Address, chunk_index: u32) -> Vec<String> {
        env.storage()
            .persistent()
            .get(&Self::issuer_chunk_key(issuer, chunk_index))
            .unwrap_or(Vec::new(env))
    }

    fn set_subject_chunk(env: &Env, subject: &Address, chunk_index: u32, chunk: &Vec<String>) {
        let ttl = get_ttl_lifetime(env);
        let key = Self::subject_chunk_key(subject, chunk_index);
        env.storage().persistent().set(&key, chunk);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    fn set_issuer_chunk(env: &Env, issuer: &Address, chunk_index: u32, chunk: &Vec<String>) {
        let ttl = get_ttl_lifetime(env);
        let key = Self::issuer_chunk_key(issuer, chunk_index);
        env.storage().persistent().set(&key, chunk);
        env.storage().persistent().extend_ttl(&key, ttl, ttl);
    }

    fn write_subject_chunks(env: &Env, subject: &Address, ids: &Vec<String>) {
        let ttl = get_ttl_lifetime(env);
        let chunk_size = get_chunk_size(env);
        let mut chunk_index = 0;
        let mut offset = 0;
        while offset < ids.len() {
            let mut chunk = Vec::new(env);
            for _ in 0..chunk_size {
                if let Some(id) = ids.get(offset) {
                    chunk.push_back(id.clone());
                    offset += 1;
                } else {
                    break;
                }
            }
            if chunk.len() == 0 {
                break;
            }
            let key = Self::subject_chunk_key(subject, chunk_index);
            env.storage().persistent().set(&key, &chunk);
            env.storage().persistent().extend_ttl(&key, ttl, ttl);
            chunk_index += 1;
        }
        loop {
            let key = Self::subject_chunk_key(subject, chunk_index);
            if env.storage().persistent().has(&key) {
                env.storage().persistent().remove(&key);
                chunk_index += 1;
            } else {
                break;
            }
        }
    }

    fn write_issuer_chunks(env: &Env, issuer: &Address, ids: &Vec<String>) {
        let ttl = get_ttl_lifetime(env);
        let chunk_size = get_chunk_size(env);
        let mut chunk_index = 0;
        let mut offset = 0;
        while offset < ids.len() {
            let mut chunk = Vec::new(env);
            for _ in 0..chunk_size {
                if let Some(id) = ids.get(offset) {
                    chunk.push_back(id.clone());
                    offset += 1;
                } else {
                    break;
                }
            }
            if chunk.len() == 0 {
                break;
            }
            let key = Self::issuer_chunk_key(issuer, chunk_index);
            env.storage().persistent().set(&key, &chunk);
            env.storage().persistent().extend_ttl(&key, ttl, ttl);
            chunk_index += 1;
        }
        loop {
            let key = Self::issuer_chunk_key(issuer, chunk_index);
            if env.storage().persistent().has(&key) {
                env.storage().persistent().remove(&key);
                chunk_index += 1;
            } else {
                break;
            }
        }
    }

    fn get_subject_ids(env: &Env, subject: &Address) -> Vec<String> {
        let mut ids = Vec::new(env);
        let mut chunk_index = 0;
        loop {
            let chunk = Self::get_subject_chunk(env, subject, chunk_index);
            if chunk.len() == 0 {
                break;
            }
            for item in chunk.iter() {
                ids.push_back(item.clone());
            }
            chunk_index += 1;
        }
        ids
    }

    fn get_issuer_ids(env: &Env, issuer: &Address) -> Vec<String> {
        let mut ids = Vec::new(env);
        let mut chunk_index = 0;
        loop {
            let chunk = Self::get_issuer_chunk(env, issuer, chunk_index);
            if chunk.len() == 0 {
                break;
            }
            for item in chunk.iter() {
                ids.push_back(item.clone());
            }
            chunk_index += 1;
        }
        ids
    }

    pub fn add_subject(env: &Env, subject: &Address, id: &String) {
        let mut ids = Self::get_subject_ids(env, subject);
        ids.push_back(id.clone());
        Self::write_subject_chunks(env, subject, &ids);
    }

    pub fn add_issuer(env: &Env, issuer: &Address, id: &String) {
        let mut ids = Self::get_issuer_ids(env, issuer);
        ids.push_back(id.clone());
        Self::write_issuer_chunks(env, issuer, &ids);
    }

    pub fn add_issuer_bulk(env: &Env, issuer: &Address, ids: &Vec<String>) {
        let mut existing = Self::get_issuer_ids(env, issuer);
        for id in ids.iter() {
            existing.push_back(id.clone());
        }
        Self::write_issuer_chunks(env, issuer, &existing);
    }

    pub fn remove_subject(env: &Env, subject: &Address, id: &String) {
        let ids = Self::get_subject_ids(env, subject);
        let mut updated = Vec::new(env);
        for item in ids.iter() {
            if &item != id {
                updated.push_back(item.clone());
            }
        }
        Self::write_subject_chunks(env, subject, &updated);
    }

    pub fn remove_issuer(env: &Env, issuer: &Address, id: &String) {
        let ids = Self::get_issuer_ids(env, issuer);
        let mut updated = Vec::new(env);
        for item in ids.iter() {
            if &item != id {
                updated.push_back(item.clone());
            }
        }
        Self::write_issuer_chunks(env, issuer, &updated);
    }

    pub fn subject_count(env: &Env, subject: &Address) -> u32 {
        Self::get_subject_ids(env, subject).len()
    }

    pub fn issuer_count(env: &Env, issuer: &Address) -> u32 {
        Self::get_issuer_ids(env, issuer).len()
    }

    pub fn get_subject_page(env: &Env, subject: &Address, start: u32, limit: u32) -> Vec<String> {
        let ids = Self::get_subject_ids(env, subject);
        paginate(env, &ids, start, limit)
    }

    pub fn get_issuer_page(env: &Env, issuer: &Address, start: u32, limit: u32) -> Vec<String> {
        let ids = Self::get_issuer_ids(env, issuer);
        paginate(env, &ids, start, limit)
    }

    pub fn append_issuer_history(env: &Env, issuer: &Address, id: &String) {
        let mut ids = Vec::new(env);
        ids.push_back(id.clone());
        Self::append_issuer_history_bulk(env, issuer, &ids);
    }

    pub fn append_issuer_history_bulk(env: &Env, issuer: &Address, ids: &Vec<String>) {
        if ids.is_empty() {
            return;
        }
        let length_key = IssuerHistoryLengthKey {
            issuer: issuer.clone(),
        };
        let mut length: u32 = env.storage().persistent().get(&length_key).unwrap_or(0);
        let history_ids = if length == 0 {
            let legacy = Storage::get_issuer_attestations(env, issuer);
            if legacy.is_empty() {
                ids.clone()
            } else {
                legacy
            }
        } else {
            ids.clone()
        };
        let chunk_size = get_chunk_size(env);
        let ttl = get_ttl_lifetime(env);

        for id in history_ids.iter() {
            let chunk_index = length / chunk_size;
            let chunk_key = IssuerHistoryChunkKey {
                issuer: issuer.clone(),
                chunk_index,
            };
            let mut chunk: Vec<String> = env
                .storage()
                .persistent()
                .get(&chunk_key)
                .unwrap_or(Vec::new(env));
            chunk.push_back(id);
            env.storage().persistent().set(&chunk_key, &chunk);
            env.storage().persistent().extend_ttl(&chunk_key, ttl, ttl);
            length = length.saturating_add(1);
        }

        env.storage().persistent().set(&length_key, &length);
        env.storage().persistent().extend_ttl(&length_key, ttl, ttl);
    }

    pub fn issuer_history_count(env: &Env, issuer: &Address) -> u32 {
        env.storage()
            .persistent()
            .get(&IssuerHistoryLengthKey {
                issuer: issuer.clone(),
            })
            .unwrap_or(0)
    }

    pub fn get_issuer_history_page(
        env: &Env,
        issuer: &Address,
        start: u32,
        limit: u32,
    ) -> Vec<String> {
        let mut result = Vec::new(env);
        let total = Self::issuer_history_count(env, issuer);
        if start >= total || limit == 0 {
            return result;
        }

        let end = start.saturating_add(limit).min(total);
        let chunk_size = get_chunk_size(env);
        let mut index = start;
        while index < end {
            let chunk_index = index / chunk_size;
            let chunk = env
                .storage()
                .persistent()
                .get::<_, Vec<String>>(&IssuerHistoryChunkKey {
                    issuer: issuer.clone(),
                    chunk_index,
                })
                .unwrap_or(Vec::new(env));
            let chunk_end = (chunk_index + 1).saturating_mul(chunk_size).min(end);
            while index < chunk_end {
                if let Some(id) = chunk.get(index % chunk_size) {
                    result.push_back(id);
                }
                index += 1;
            }
        }
        result
    }

    pub fn get_subject_all(env: &Env, subject: &Address) -> Vec<String> {
        Self::get_subject_ids(env, subject)
    }

    pub fn get_issuer_all(env: &Env, issuer: &Address) -> Vec<String> {
        Self::get_issuer_ids(env, issuer)
    }
}
