//! High-level [`TrustLinkClient`] — the primary entry point for Rust
//! applications that want to query and write to TrustLink over the Soroban RPC.
//!
//! Read-only queries are performed via simulated transactions. State-changing
//! entry points (e.g. [`TrustLinkClient::create_attestation`] and
//! [`TrustLinkClient::revoke_attestation`]) are submitted as real, signed
//! transactions through the `submit` path: simulate → assemble with the Soroban
//! footprint/fees → sign with a provided [`SigningKey`] → `sendTransaction` →
//! poll `getTransaction`.
//!
//! # Quick start
//!
//! ```rust,no_run
//! use trustlink_client::{TrustLinkClient, Networks};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = TrustLinkClient::new(
//!         "CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCN8",
//!         Networks::TESTNET,
//!     )?;
//!
//!     let has_kyc = client
//!         .has_valid_claim("GABC...SUBJECT", "KYC_PASSED")
//!         .await?;
//!
//!     println!("Has valid KYC: {has_kyc}");
//!     Ok(())
//! }
//! ```

use stellar_strkey::contract::Contract as ContractStrkey;

use crate::rpc::RpcClient;
use crate::types::{
    Attestation, AttestationRequest, AttestationStatus, GlobalStats, MultiSigProposal, Result,
    TrustLinkError,
};
use crate::xdr::{
    scval_address, scval_symbol, scval_to_attestation, scval_to_attestation_request,
    scval_to_attestation_request_vec, scval_to_attestation_vec, scval_to_bool,
    scval_to_multisig_proposal, scval_to_multisig_proposal_vec, scval_to_status, scval_to_u32,
    scval_u32, scval_vec_symbol,
};

// ─── Well-known network passphrases ───────────────────────────────────────────

/// Common Stellar network configurations.
pub struct Networks;

impl Networks {
    /// Stellar public testnet.
    pub const TESTNET: &'static str = "https://soroban-testnet.stellar.org";
    /// Stellar mainnet (Pubnet).
    pub const MAINNET: &'static str = "https://mainnet.stellar.validationcloud.io/v1/XDM6i7eJ44LWFRVOwGfMqHoT0r9M";
    /// Local node (Quickstart / standalone).
    pub const LOCAL: &'static str = "http://localhost:8000/soroban/rpc";
}

// ─── TrustLinkClient ──────────────────────────────────────────────────────────

/// Rust client for the TrustLink contract.
///
/// Read-only methods perform a simulated transaction (no fees, no signing) over
/// the Soroban JSON-RPC protocol. Write methods build, sign and submit a real
/// transaction and poll until it is confirmed.
#[derive(Debug, Clone)]
pub struct TrustLinkClient {
    /// 32-byte contract ID as hex (derived from the C… strkey on construction).
    contract_id_hex: String,
    rpc: RpcClient,
}

impl TrustLinkClient {
    /// Create a new client.
    ///
    /// # Parameters
    ///
    /// - `contract_id` — The deployed TrustLink contract address (C… strkey).
    /// - `rpc_url` — Soroban RPC endpoint, e.g. [`Networks::TESTNET`].
    ///
    /// # Errors
    ///
    /// Returns [`TrustLinkError::Conversion`] if `contract_id` is not a valid
    /// Stellar contract strkey.
    pub fn new(contract_id: &str, rpc_url: &str) -> Result<Self> {
        let strkey = ContractStrkey::from_string(contract_id).map_err(|e| {
            TrustLinkError::Conversion(format!("invalid contract id '{contract_id}': {e}"))
        })?;
        let contract_id_hex = hex::encode(strkey.0);
        Ok(Self {
            contract_id_hex,
            rpc: RpcClient::new(rpc_url),
        })
    }

    // ─── Claim verification ────────────────────────────────────────────────────

    /// Return `true` if `subject` currently holds a valid (non-revoked,
    /// non-expired) attestation of type `claim_type`.
    ///
    /// Uses OR-logic across all issuers — returns `true` on the first valid
    /// match.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # use trustlink_client::{TrustLinkClient, Networks};
    /// # #[tokio::main] async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = TrustLinkClient::new("C...", Networks::TESTNET)?;
    /// let ok = client.has_valid_claim("GSUBJECT...", "KYC_PASSED").await?;
    /// # Ok(()) }
    /// ```
    pub async fn has_valid_claim(&self, subject: &str, claim_type: &str) -> Result<bool> {
        let args = vec![scval_address(subject)?, scval_symbol(claim_type)];
        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "has_valid_claim", args)
            .await?;
        scval_to_bool(&val)
    }

    /// Return `true` if `subject` holds a valid attestation of `claim_type`
    /// issued specifically by `issuer`.
    pub async fn has_valid_claim_from_issuer(
        &self,
        subject: &str,
        claim_type: &str,
        issuer: &str,
    ) -> Result<bool> {
        let args = vec![
            scval_address(subject)?,
            scval_symbol(claim_type),
            scval_address(issuer)?,
        ];
        let val = self
            .rpc
            .simulate(
                &self.contract_id_hex,
                "has_valid_claim_from_issuer",
                args,
            )
            .await?;
        scval_to_bool(&val)
    }

    /// Return `true` if `subject` holds a valid attestation for **any** of the
    /// listed claim types (OR-logic, short-circuits on first match).
    ///
    /// An empty `claim_types` slice always returns `false`.
    pub async fn has_any_claim(&self, subject: &str, claim_types: &[&str]) -> Result<bool> {
        let args = vec![scval_address(subject)?, scval_vec_symbol(claim_types)];
        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "has_any_claim", args)
            .await?;
        scval_to_bool(&val)
    }

    /// Return `true` if `subject` holds a valid attestation for **all** of the
    /// listed claim types (AND-logic, short-circuits on first missing claim).
    ///
    /// An empty `claim_types` slice always returns `true`.
    pub async fn has_all_claims(&self, subject: &str, claim_types: &[&str]) -> Result<bool> {
        let args = vec![scval_address(subject)?, scval_vec_symbol(claim_types)];
        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "has_all_claims", args)
            .await?;
        scval_to_bool(&val)
    }

    // ─── Attestation queries ───────────────────────────────────────────────────

    /// Fetch a single attestation by its deterministic ID.
    ///
    /// # Errors
    ///
    /// Returns [`TrustLinkError::Contract`] with code
    /// [`ContractErrorCode::NotFound`] if the attestation does not exist.
    pub async fn get_attestation(&self, attestation_id: &str) -> Result<Attestation> {
        let args = vec![scval_symbol(attestation_id)];
        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "get_attestation", args)
            .await?;
        scval_to_attestation(&val)
    }

    /// Return the current [`AttestationStatus`] (`Valid`, `Expired`, or
    /// `Revoked`) for the given attestation ID.
    pub async fn get_attestation_status(
        &self,
        attestation_id: &str,
    ) -> Result<AttestationStatus> {
        let args = vec![scval_symbol(attestation_id)];
        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "get_attestation_status", args)
            .await?;
        scval_to_status(&val)
    }

    /// Return a paginated list of attestations held by `subject`.
    ///
    /// - `offset` — zero-based start index.
    /// - `limit` — maximum number of results to return.
    pub async fn get_subject_attestations(
        &self,
        subject: &str,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<Attestation>> {
        let args = vec![
            scval_address(subject)?,
            scval_u32(offset),
            scval_u32(limit),
        ];
        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "get_subject_attestations", args)
            .await?;
        scval_to_attestation_vec(&val)
    }

    /// Return a paginated list of attestations issued by `issuer`.
    pub async fn get_issuer_attestations(
        &self,
        issuer: &str,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<Attestation>> {
        let args = vec![
            scval_address(issuer)?,
            scval_u32(offset),
            scval_u32(limit),
        ];
        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "get_issuer_attestations", args)
            .await?;
        scval_to_attestation_vec(&val)
    }

    /// Return all currently valid (non-revoked, non-expired) attestations held
    /// by `subject`.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # use trustlink_client::{TrustLinkClient, Networks};
    /// # #[tokio::main] async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = TrustLinkClient::new("C...", Networks::TESTNET)?;
    /// let claims = client.get_valid_claims("GSUBJECT...").await?;
    /// println!("{} valid claims", claims.len());
    /// # Ok(()) }
    /// ```
    pub async fn get_valid_claims(&self, subject: &str) -> Result<Vec<Attestation>> {
        let args = vec![scval_address(subject)?];
        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "get_valid_claims", args)
            .await?;
        scval_to_attestation_vec(&val)
    }

    /// Return the number of currently valid attestations held by `subject`.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # use trustlink_client::{TrustLinkClient, Networks};
    /// # #[tokio::main] async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = TrustLinkClient::new("C...", Networks::TESTNET)?;
    /// let count = client.get_valid_claim_count("GSUBJECT...").await?;
    /// println!("{count} valid claims");
    /// # Ok(()) }
    /// ```
    pub async fn get_valid_claim_count(&self, subject: &str) -> Result<u32> {
        let args = vec![scval_address(subject)?];
        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "get_valid_claim_count", args)
            .await?;
        scval_to_u32(&val)
    }

    /// Return a paginated list of attestations held by `subject` that expire
    /// within `within_days` days.
    ///
    /// - `start` — zero-based start index.
    /// - `limit` — maximum number of results to return.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # use trustlink_client::{TrustLinkClient, Networks};
    /// # #[tokio::main] async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = TrustLinkClient::new("C...", Networks::TESTNET)?;
    /// let expiring = client
    ///     .get_expiring_attestations("GSUBJECT...", 30, 0, 20)
    ///     .await?;
    /// println!("{} attestations expiring soon", expiring.len());
    /// # Ok(()) }
    /// ```
    pub async fn get_expiring_attestations(
        &self,
        subject: &str,
        within_days: u32,
        start: u32,
        limit: u32,
    ) -> Result<Vec<Attestation>> {
        let args = vec![
            scval_address(subject)?,
            scval_u32(within_days),
            scval_u32(start),
            scval_u32(limit),
        ];
        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "get_expiring_attestations", args)
            .await?;
        scval_to_attestation_vec(&val)
    }

    /// Return a paginated list of attestations issued by `issuer` that expire
    /// within `within_days` days.
    ///
    /// - `start` — zero-based start index.
    /// - `limit` — maximum number of results to return.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # use trustlink_client::{TrustLinkClient, Networks};
    /// # #[tokio::main] async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = TrustLinkClient::new("C...", Networks::TESTNET)?;
    /// let expiring = client
    ///     .get_issuer_expiring_attestations("GISSUER...", 30, 0, 20)
    ///     .await?;
    /// println!("{} attestations expiring soon", expiring.len());
    /// # Ok(()) }
    /// ```
    pub async fn get_issuer_expiring_attestations(
        &self,
        issuer: &str,
        within_days: u32,
        start: u32,
        limit: u32,
    ) -> Result<Vec<Attestation>> {
        let args = vec![
            scval_address(issuer)?,
            scval_u32(within_days),
            scval_u32(start),
            scval_u32(limit),
        ];
        let val = self
            .rpc
            .simulate(
                &self.contract_id_hex,
                "get_issuer_expiring_attestations",
                args,
            )
            .await?;
        scval_to_attestation_vec(&val)
    }

    /// Return all attestations held by `subject` that carry the given `tag`.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # use trustlink_client::{TrustLinkClient, Networks};
    /// # #[tokio::main] async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = TrustLinkClient::new("C...", Networks::TESTNET)?;
    /// let tagged = client
    ///     .get_attestations_by_tag("GSUBJECT...", "DEFI")
    ///     .await?;
    /// println!("{} tagged attestations", tagged.len());
    /// # Ok(()) }
    /// ```
    pub async fn get_attestations_by_tag(
        &self,
        subject: &str,
        tag: &str,
    ) -> Result<Vec<Attestation>> {
        let args = vec![scval_address(subject)?, scval_symbol(tag)];
        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "get_attestations_by_tag", args)
            .await?;
        scval_to_attestation_vec(&val)
    }

    /// Return a paginated list of attestations held by `subject` that carry the
    /// given `jurisdiction`.
    ///
    /// - `start` — zero-based start index.
    /// - `limit` — maximum number of results to return.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # use trustlink_client::{TrustLinkClient, Networks};
    /// # #[tokio::main] async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = TrustLinkClient::new("C...", Networks::TESTNET)?;
    /// let attestations = client
    ///     .get_attestations_by_jurisdiction("GSUBJECT...", "US", 0, 20)
    ///     .await?;
    /// println!("{} attestations", attestations.len());
    /// # Ok(()) }
    /// ```
    pub async fn get_attestations_by_jurisdiction(
        &self,
        subject: &str,
        jurisdiction: &str,
        start: u32,
        limit: u32,
    ) -> Result<Vec<Attestation>> {
        let args = vec![
            scval_address(subject)?,
            scval_symbol(jurisdiction),
            scval_u32(start),
            scval_u32(limit),
        ];
        let val = self
            .rpc
            .simulate(
                &self.contract_id_hex,
                "get_attestations_by_jurisdiction",
                args,
            )
            .await?;
        scval_to_attestation_vec(&val)
    }

    /// Fetch a single multisig proposal by its ID.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # use trustlink_client::{TrustLinkClient, Networks};
    /// # #[tokio::main] async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = TrustLinkClient::new("C...", Networks::TESTNET)?;
    /// let proposal = client.get_multisig_proposal("PROP_1").await?;
    /// println!("proposal status: {:?}", proposal.status);
    /// # Ok(()) }
    /// ```
    pub async fn get_multisig_proposal(&self, proposal_id: &str) -> Result<MultiSigProposal> {
        let args = vec![scval_symbol(proposal_id)];
        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "get_multisig_proposal", args)
            .await?;
        scval_to_multisig_proposal(&val)
    }

    /// Return a paginated list of currently open multisig proposals.
    ///
    /// - `start` — zero-based start index.
    /// - `limit` — maximum number of results to return.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # use trustlink_client::{TrustLinkClient, Networks};
    /// # #[tokio::main] async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = TrustLinkClient::new("C...", Networks::TESTNET)?;
    /// let proposals = client.list_open_proposals(0, 20).await?;
    /// println!("{} open proposals", proposals.len());
    /// # Ok(()) }
    /// ```
    pub async fn list_open_proposals(
        &self,
        start: u32,
        limit: u32,
    ) -> Result<Vec<MultiSigProposal>> {
        let args = vec![scval_u32(start), scval_u32(limit)];
        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "list_open_proposals", args)
            .await?;
        scval_to_multisig_proposal_vec(&val)
    }

    /// Fetch a single attestation request by its ID.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # use trustlink_client::{TrustLinkClient, Networks};
    /// # #[tokio::main] async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = TrustLinkClient::new("C...", Networks::TESTNET)?;
    /// let request = client.get_attestation_request("REQ_1").await?;
    /// println!("request status: {:?}", request.status);
    /// # Ok(()) }
    /// ```
    pub async fn get_attestation_request(&self, request_id: &str) -> Result<AttestationRequest> {
        let args = vec![scval_symbol(request_id)];
        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "get_attestation_request", args)
            .await?;
        scval_to_attestation_request(&val)
    }

    /// Return a paginated list of pending attestation requests.
    ///
    /// - `start` — zero-based start index.
    /// - `limit` — maximum number of results to return.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # use trustlink_client::{TrustLinkClient, Networks};
    /// # #[tokio::main] async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = TrustLinkClient::new("C...", Networks::TESTNET)?;
    /// let requests = client.get_pending_requests(0, 20).await?;
    /// println!("{} pending requests", requests.len());
    /// # Ok(()) }
    /// ```
    pub async fn get_pending_requests(
        &self,
        start: u32,
        limit: u32,
    ) -> Result<Vec<AttestationRequest>> {
        let args = vec![scval_u32(start), scval_u32(limit)];
        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "get_pending_requests", args)
            .await?;
        scval_to_attestation_request_vec(&val)
    }

    /// Return a paginated list of attestation requests for `subject`.
    ///
    /// - `start` — zero-based start index.
    /// - `limit` — maximum number of results to return.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # use trustlink_client::{TrustLinkClient, Networks};
    /// # #[tokio::main] async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = TrustLinkClient::new("C...", Networks::TESTNET)?;
    /// let requests = client.get_requests_by_subject("GSUBJECT...", 0, 20).await?;
    /// println!("{} requests", requests.len());
    /// # Ok(()) }
    /// ```
    pub async fn get_requests_by_subject(
        &self,
        subject: &str,
        start: u32,
        limit: u32,
    ) -> Result<Vec<AttestationRequest>> {
        let args = vec![
            scval_address(subject)?,
            scval_u32(start),
            scval_u32(limit),
        ];
        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "get_requests_by_subject", args)
            .await?;
        scval_to_attestation_request_vec(&val)
    }

    /// Check whether `address` is a currently registered issuer.
    pub async fn is_issuer(&self, address: &str) -> Result<bool> {
        let args = vec![scval_address(address)?];
        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "is_issuer", args)
            .await?;
        scval_to_bool(&val)
    }

    /// Check whether `address` is a currently registered bridge contract.
    ///
    /// Mirrors the on-chain `is_bridge` view.
    pub async fn is_bridge(&self, address: &str) -> Result<bool> {
        let args = vec![scval_address(address)?];
        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "is_bridge", args)
            .await?;
        scval_to_bool(&val)
    }

    // ─── Issuer profile reads ──────────────────────────────────────────────────

    /// Return the [`IssuerTier`] assigned to `issuer`.
    pub async fn get_issuer_tier(&self, issuer: &str) -> Result<IssuerTier> {
        let args = vec![scval_address(issuer)?];
        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "get_issuer_tier", args)
            .await?;
        scval_to_issuer_tier(&val)
    }

    /// Return the [`IssuerMetadata`] registered for `issuer`.
    pub async fn get_issuer_metadata(&self, issuer: &str) -> Result<IssuerMetadata> {
        let args = vec![scval_address(issuer)?];
        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "get_issuer_metadata", args)
            .await?;
        scval_to_issuer_metadata(&val)
    }

    /// Return the [`IssuerStats`] (issued / revoked counts) for `issuer`.
    pub async fn get_issuer_stats(&self, issuer: &str) -> Result<IssuerStats> {
        let args = vec![scval_address(issuer)?];
        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "get_issuer_stats", args)
            .await?;
        scval_to_issuer_stats(&val)
    }

    /// Return a paginated [`IssuerList`] of registered issuers.
    ///
    /// - `start` — zero-based start index.
    /// - `limit` — maximum number of results to return (must be non-zero).
    ///
    /// # Errors
    ///
    /// Returns [`TrustLinkError::Conversion`] if `limit` is zero.
    pub async fn get_issuer_list(&self, start: u32, limit: u32) -> Result<IssuerList> {
        if limit == 0 {
            return Err(TrustLinkError::Conversion(
                "get_issuer_list: limit must be greater than zero".to_owned(),
            ));
        }
        let args = vec![scval_u32(start), scval_u32(limit)];
        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "get_issuer_list", args)
            .await?;
        scval_to_issuer_list(&val)
    }

    // ─── Write operations (submit) ─────────────────────────────────────────────

    /// Submit a state-changing contract invocation and poll until it is
    /// confirmed, returning the confirmed transaction hash.
    ///
    /// The flow is: simulate → assemble with the Soroban footprint/fees →
    /// sign with `signing_key` → `sendTransaction` → poll `getTransaction`.
    ///
    /// # Parameters
    ///
    /// - `function` — contract entry point name.
    /// - `args` — contract arguments.
    /// - `signing_key` — key used to sign the transaction envelope.
    /// - `source_account` — the transaction source account (G… strkey).
    /// - `sequence` — the source account's current sequence number.
    pub async fn submit_and_poll(
        &self,
        function: &str,
        args: Vec<stellar_xdr::curr::ScVal>,
        signing_key: &SigningKey,
        source_account: &str,
        sequence: i64,
    ) -> Result<String> {
        let simulation = self
            .rpc
            .simulate(&self.contract_id_hex, function, args.clone())
            .await?;

        let tx = self.rpc.assemble_transaction(
            &self.contract_id_hex,
            function,
            args,
            &simulation,
            source_account,
            sequence,
        )?;

        let signed = signing_key.sign_transaction(&tx)?;
        let hash = self.rpc.send_transaction(&signed).await?;
        self.rpc.poll_transaction(&hash).await
    }

    /// Create a new attestation on-chain and return the confirmed transaction
    /// hash.
    ///
    /// # Parameters
    ///
    /// - `issuer` — the issuing account (must be authorized).
    /// - `subject` — the subject the attestation is about.
    /// - `claim_type` — claim type symbol, e.g. `"KYC_PASSED"`.
    /// - `expiration` — unix timestamp after which the claim expires.
    /// - `signing_key` — key used to sign the transaction.
    /// - `source_account` — the transaction source account (G… strkey).
    /// - `sequence` — the source account's current sequence number.
    pub async fn create_attestation(
        &self,
        issuer: &str,
        subject: &str,
        claim_type: &str,
        expiration: u64,
        signing_key: &SigningKey,
        source_account: &str,
        sequence: i64,
    ) -> Result<String> {
        let args = vec![
            scval_address(issuer)?,
            scval_address(subject)?,
            scval_symbol(claim_type),
            crate::xdr::scval_u64(expiration),
        ];
        self.submit_and_poll(
            "create_attestation",
            args,
            signing_key,
            source_account,
            sequence,
        )
        .await
    }

    /// Revoke an existing attestation on-chain and return the confirmed
    /// transaction hash.
    ///
    /// # Parameters
    ///
    /// - `issuer` — the issuing account (must be authorized).
    /// - `attestation_id` — deterministic ID of the attestation to revoke.
    /// - `signing_key` — key used to sign the transaction.
    /// - `source_account` — the transaction source account (G… strkey).
    /// - `sequence` — the source account's current sequence number.
    pub async fn revoke_attestation(
        &self,
        issuer: &str,
        attestation_id: &str,
        signing_key: &SigningKey,
        source_account: &str,
        sequence: i64,
    ) -> Result<String> {
        let args = vec![scval_address(issuer)?, scval_symbol(attestation_id)];
        self.submit_and_poll(
            "revoke_attestation",
            args,
            signing_key,
            source_account,
            sequence,
        )
        .await
    }

    // ─── Admin operations (write) ──────────────────────────────────────────────
    //
    // State-changing admin entry points such as `register_bridge` and
    // `remove_bridge` can be submitted as real, signed transactions via
    // [`Self::submit_and_poll`]. The helpers below build the exact argument
    // vector the contract expects so it can be dropped into a transaction
    // builder.
    //
    // Contract entry point: `remove_bridge(admin: Address, bridge: Address)`
    //   - Requires `admin` authorization.
    //   - Removes the `Bridge(bridge)` key and its `BridgeList` entry.
    //   - Emits a `brg_rem` event.
    //   - Fails with `Unauthorized` if `admin` is not an admin.
    //   - After removal, `bridge_attestation` calls from `bridge` fail with
    //     `Unauthorized`.

    /// Build the argument vector for the `remove_bridge(admin, bridge)`
    /// contract entry point.
    ///
    /// The returned [`ScVal`]s can be passed to a transaction builder (e.g.
    /// `stellar-cli` or `soroban-client`) together with the contract ID and
    /// function name `"remove_bridge"` to submit a signed invocation.
    ///
    /// # Example
    ///
    /// ```rust,no_run
    /// # use trustlink_client::{TrustLinkClient, Networks};
    /// # #[tokio::main] async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = TrustLinkClient::new("C...", Networks::TESTNET)?;
    /// let args = client.remove_bridge_args("GADMIN...", "CBRIDGE...")?;
    /// // ... submit `remove_bridge` with `args` via your transaction builder.
    /// # Ok(()) }
    /// ```
    pub fn remove_bridge_args(
        &self,
        admin: &str,
        bridge: &str,
    ) -> Result<Vec<stellar_xdr::curr::ScVal>> {
        Ok(vec![scval_address(admin)?, scval_address(bridge)?])
    }

    /// Build the argument vector for the `register_bridge(admin, bridge)`
    /// contract entry point.
    ///
    /// See [`Self::remove_bridge_args`] for how to submit the invocation.
    pub fn register_bridge_args(
        &self,
        admin: &str,
        bridge: &str,
    ) -> Result<Vec<stellar_xdr::curr::ScVal>> {
        Ok(vec![scval_address(admin)?, scval_address(bridge)?])
    }

    /// Fetch contract-wide counters (total attestations, revocations, and
    /// registered issuers).
    pub async fn get_global_stats(&self) -> Result<GlobalStats> {
        use crate::xdr::{scval_to_string, scval_to_u64};
        use stellar_xdr::curr::ScVal;

        let val = self
            .rpc
            .simulate(&self.contract_id_hex, "get_global_stats", vec![])
            .await?;

        // The contract returns a Map with keys total_attestations,
        // total_revocations, total_issuers.
        let map = match &val {
            ScVal::Map(Some(m)) => m,
            other => {
                return Err(TrustLinkError::Conversion(format!(
                    "expected Map for GlobalStats, got {other:?}"
                )))
            }
        };

        let mut fields: std::collections::HashMap<String, &ScVal> =
            std::collections::HashMap::new();
        for entry in map.iter() {
            let key = scval_to_string(&entry.key)?;
            fields.insert(key, &entry.val);
        }

        let get = |name: &str| -> Result<&ScVal> {
            fields
                .get(name)
                .copied()
                .ok_or_else(|| TrustLinkError::MissingField(name.to_owned()))
        };

        Ok(GlobalStats {
            total_attestations: scval_to_u64(get("total_attestations")?)?,
            total_revocations: scval_to_u64(get("total_revocations")?)?,
            total_issuers: scval_to_u64(get("total_issuers")?)?,
        })
    }
}
