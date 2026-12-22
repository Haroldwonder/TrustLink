"""TrustLink contract client for Python."""

from typing import Optional, List, Any
from stellar_sdk import (
    Account,
    Keypair,
    Networks,
    Server,
    StrKey,
    TransactionBuilder,
    BASE_FEE,
    xdr,
)

from .types import (
    Attestation,
    AttestationRequest,
    AttestationStatus,
    AttestationTemplate,
    ClaimTypeInfo,
    ContractConfig,
    ContractMetadata,
    Delegation,
    Endorsement,
    FeeConfig,
    GlobalStats,
    HealthStatus,
    IssuerStats,
    MultiSigProposal,
    TrustLinkError,
    ContractError,
    CONTRACT_ERRORS,
    decode_contract_error,
)
from . import _base
from ._retry import with_retry


class TrustLinkClient:
    """Client for interacting with TrustLink contract.

    All read-only methods automatically retry on transient RPC failures using
    exponential backoff (default: 3 attempts, starting at 200 ms).

    To opt out of retries on a specific call, pass ``retry_attempts=1``::

        client.has_valid_claim(subject, "KYC_PASSED", retry_attempts=1)

    To change the defaults for all calls, pass keyword arguments to the
    constructor::

        client = TrustLinkClient(
            contract_id, rpc_url,
            retry_attempts=5,
            retry_base_ms=500,
        )

    The client can also be used as a context manager, which closes the
    underlying HTTP session on exit::

        with TrustLinkClient(contract_id, rpc_url) as client:
            client.has_valid_claim(subject, "KYC_PASSED")
    """

    def __init__(
        self,
        contract_id: str,
        rpc_url: str,
        network_passphrase: str = Networks.TESTNET_NETWORK_PASSPHRASE,
        *,
        retry_attempts: int = 3,
        retry_base_ms: float = 200.0,
        retry_max_ms: float = 10_000.0,
    ):
        """Initialize TrustLink client.

        Args:
            contract_id: Deployed contract address (C...)
            rpc_url: Stellar RPC server URL
            network_passphrase: Network passphrase (defaults to testnet)
            retry_attempts: Max retry attempts for transient read failures
                (default: 3). Pass 1 to disable automatic retries.
            retry_base_ms: Initial backoff delay in milliseconds (default: 200).
            retry_max_ms: Maximum backoff cap in milliseconds (default: 10 000).
        """
        self.contract_id = contract_id
        self.rpc_url = rpc_url
        self.network_passphrase = network_passphrase
        self.server = Server(rpc_url)
        self._retry_attempts = retry_attempts
        self._retry_base_ms = retry_base_ms
        self._retry_max_ms = retry_max_ms

    # ─── Lifecycle ─────────────────────────────────────────────────────────────

    def close(self) -> None:
        """Close the underlying HTTP session.

        Safe to call multiple times; subsequent calls are no-ops.
        """
        session = getattr(self.server, "session", None)
        if session is not None:
            session.close()

    def __enter__(self) -> "TrustLinkClient":
        """Enter the context manager, returning this client."""
        return self

    def __exit__(self, exc_type: Any, exc_val: Any, exc_tb: Any) -> None:
        """Exit the context manager, closing the HTTP session."""
        self.close()

    # ─── Read Operations ───────────────────────────────────────────────────────

    def get_subject_attestations(
        self, subject: str, offset: int = 0, limit: int = 50,
        *, retry_attempts: Optional[int] = None,
    ) -> List[Attestation]:
        """Get attestations for a subject.

        Args:
            subject: Subject address
            offset: Pagination offset
            limit: Pagination limit
            retry_attempts: Override default retry count for this call.

        Returns:
            List of attestations
        """
        return self._simulate_with_retry(
            retry_attempts,
            "get_subject_attestations",
            self._addr(subject),
            self._u32(offset),
            self._u32(limit),
        )

    def has_valid_claim(
        self, subject: str, claim_type: str,
        *, retry_attempts: Optional[int] = None,
    ) -> bool:
        """Check if subject has valid claim.

        Args:
            subject: Subject address
            claim_type: Claim type identifier
            retry_attempts: Override default retry count for this call.

        Returns:
            True if subject has valid claim
        """
        return self._simulate_with_retry(
            retry_attempts,
            "has_valid_claim", self._addr(subject), self._str(claim_type)
        )

    def has_valid_claim_batch(
        self, subjects: List[str], claim_type: str,
        *, retry_attempts: Optional[int] = None,
    ) -> List[bool]:
        """Check if each subject has a valid claim of the given type.

        Args:
            subjects: List of subject addresses
            claim_type: Claim type identifier
            retry_attempts: Override default retry count for this call.

        Returns:
            List of booleans in the same order as ``subjects``
        """
        if not isinstance(subjects, list):
            raise TrustLinkError("subjects must be a list")
        for subject in subjects:
            if not isinstance(subject, str) or not subject:
                raise TrustLinkError("Each subject must be a non-empty string")
            if not StrKey.is_valid_account_id(subject):
                raise TrustLinkError(f"Invalid subject address: {subject}")
        if not isinstance(claim_type, str) or not claim_type:
            raise TrustLinkError("claim_type must be a non-empty string")
        if not subjects:
            return []
        result = self._simulate_with_retry(
            retry_attempts,
            "has_valid_claim_batch",
            self._vec_addr(subjects),
            self._str(claim_type),
        )
        return self._decode_bool_vec(result)

    def has_valid_claim_from_issuer(
        self, subject: str, claim_type: str, issuer: str,
        *, retry_attempts: Optional[int] = None,
    ) -> bool:
        """Check if subject has valid claim from specific issuer.

        Args:
            subject: Subject address
            claim_type: Claim type identifier
            issuer: Issuer address
            retry_attempts: Override default retry count for this call.

        Returns:
            True if subject has valid claim from issuer
        """
        return self._simulate_with_retry(
            retry_attempts,
            "has_valid_claim_from_issuer",
            self._addr(subject),
            self._str(claim_type),
            self._addr(issuer),
        )

    def has_any_claim(
        self, subject: str, claim_types: List[str],
        *, retry_attempts: Optional[int] = None,
    ) -> bool:
        """Check if subject has any of the claim types.

        Args:
            subject: Subject address
            claim_types: List of claim type identifiers (empty list always returns False)
            retry_attempts: Override default retry count for this call.

        Returns:
            True if subject has at least one of the claim types
        """
        if not isinstance(claim_types, list):
            raise TrustLinkError("claim_types must be a list")
        for ct in claim_types:
            if not isinstance(ct, str) or not ct:
                raise TrustLinkError("Each claim type must be a non-empty string")
        if not claim_types:
            return False
        return self._simulate_with_retry(
            retry_attempts,
            "has_any_claim",
            self._addr(subject),
            self._vec_str(claim_types),
        )

    def has_all_claims(
        self, subject: str, claim_types: List[str],
        *, retry_attempts: Optional[int] = None,
    ) -> bool:
        """Check if subject has all claim types.

        Args:
            subject: Subject address
            claim_types: List of claim type identifiers (empty list always returns True)
            retry_attempts: Override default retry count for this call.

        Returns:
            True if subject has every claim type in the list
        """
        if not isinstance(claim_types, list):
            raise TrustLinkError("claim_types must be a list")
        for ct in claim_types:
            if not isinstance(ct, str) or not ct:
                raise TrustLinkError("Each claim type must be a non-empty string")
        if not claim_types:
            return True
        return self._simulate_with_retry(
            retry_attempts,
            "has_all_claims",
            self._addr(subject),
            self._vec_str(claim_types),
        )

    def get_attestation(
        self, attestation_id: str,
        *, retry_attempts: Optional[int] = None,
    ) -> Attestation:
        """Get specific attestation.

        Args:
            attestation_id: Attestation ID
            retry_attempts: Override default retry count for this call.

        Returns:
            Attestation record
        """
        return self._simulate_with_retry(
            retry_attempts,
            "get_attestation", self._str(attestation_id)
        )

    def get_attestation_status(
        self, attestation_id: str,
        *, retry_attempts: Optional[int] = None,
    ) -> AttestationStatus:
        """Get attestation status.

        Args:
            attestation_id: Attestation ID
            retry_attempts: Override default retry count for this call.

        Returns:
            Attestation status (Valid, Expired, or Revoked)
        """
        return self._simulate_with_retry(
            retry_attempts,
            "get_attestation_status", self._str(attestation_id)
        )

    def get_issuer_attestations(
        self, issuer: str, offset: int = 0, limit: int = 50,
        *, retry_attempts: Optional[int] = None,
    ) -> List[Attestation]:
        """Get attestations issued by issuer.

        Args:
            issuer: Issuer address
            offset: Pagination offset
            limit: Pagination limit
            retry_attempts: Override default retry count for this call.

        Returns:
            List of attestations
        """
        return self._simulate_with_retry(
            retry_attempts,
            "get_issuer_attestations",
            self._addr(issuer),
            self._u32(offset),
            self._u32(limit),
        )

    def list_claim_types(
        self, offset: int = 0, limit: int = 50,
        *, retry_attempts: Optional[int] = None,
    ) -> List[ClaimTypeInfo]:
        """List registered claim types.

        Args:
            offset: Pagination offset
            limit: Pagination limit
            retry_attempts: Override default retry count for this call.

        Returns:
            List of claim type info
        """
        return self._simulate_with_retry(
            retry_attempts,
            "list_claim_types", self._u32(offset), self._u32(limit)
        )

    def get_global_stats(
        self, *, retry_attempts: Optional[int] = None,
    ) -> GlobalStats:
        """Get contract-wide statistics.

        Args:
            retry_attempts: Override default retry count for this call.

        Returns:
            Global statistics
        """
        return self._simulate_with_retry(retry_attempts, "get_global_stats")

    def is_issuer(
        self, address: str,
        *, retry_attempts: Optional[int] = None,
    ) -> bool:
        """Check if address is registered issuer.

        Args:
            address: Address to check
            retry_attempts: Override default retry count for this call.

        Returns:
            True if address is registered issuer
        """
        return self._simulate_with_retry(
            retry_attempts,
            "is_issuer", self._addr(address)
        )

    def get_template(
        self, issuer: str, template_id: str,
        *, retry_attempts: Optional[int] = None,
    ) -> AttestationTemplate:
        """Get a named attestation template.

        Args:
            issuer: Issuer address
            template_id: Template identifier
            retry_attempts: Override default retry count for this call.

        Returns:
            AttestationTemplate record
        """
        return self._simulate_with_retry(
            retry_attempts,
            "get_template", self._addr(issuer), self._str(template_id)
        )

    def list_templates(
        self, issuer: str, start: int = 0, limit: int = 50,
        *, retry_attempts: Optional[int] = None,
    ) -> List[str]:
        """List template IDs registered for an issuer.

        Args:
            issuer: Issuer address
            start: Pagination offset
            limit: Pagination limit
            retry_attempts: Override default retry count for this call.

        Returns:
            List of template IDs
        """
        return self._simulate_with_retry(
            retry_attempts,
            "list_templates",
            self._addr(issuer),
            self._u32(start),
            self._u32(limit),
        )

    def get_delegation(
        self, delegator: str, delegate: str, claim_type: str,
        *, retry_attempts: Optional[int] = None,
    ) -> Optional[Delegation]:
        """Get a delegation record.

        Args:
            delegator: Delegating issuer address
            delegate: Delegate address
            claim_type: Delegated claim type
            retry_attempts: Override default retry count for this call.

        Returns:
            Delegation record, or None if not found
        """
        return self._simulate_with_retry(
            retry_attempts,
            "get_delegation",
            self._addr(delegator),
            self._addr(delegate),
            self._str(claim_type),
        )

    def get_valid_claims(
        self, subject: str,
        *, retry_attempts: Optional[int] = None,
    ) -> List[str]:
        """Get all valid claim IDs for a subject.

        Args:
            subject: Subject address
            retry_attempts: Override default retry count for this call.

        Returns:
            List of valid claim IDs
        """
        return self._simulate_with_retry(
            retry_attempts,
            "get_valid_claims", self._addr(subject)
        )

    def get_valid_claim_count(
        self, subject: str,
        *, retry_attempts: Optional[int] = None,
    ) -> int:
        """Get count of valid claims for a subject.

        Args:
            subject: Subject address
            retry_attempts: Override default retry count for this call.

        Returns:
            Number of valid (non-revoked, non-expired) claims
        """
        return self._simulate_with_retry(
            retry_attempts,
            "get_valid_claim_count", self._addr(subject)
        )

    def get_config(
        self, *, retry_attempts: Optional[int] = None,
    ) -> ContractConfig:
        """Get contract configuration.

        Args:
            retry_attempts: Override default retry count for this call.

        Returns:
            Contract configuration including admin address and flags
        """
        return self._simulate_with_retry(retry_attempts, "get_config")

    def get_contract_metadata(
        self, *, retry_attempts: Optional[int] = None,
    ) -> ContractMetadata:
        """Get contract metadata.

        Args:
            retry_attempts: Override default retry count for this call.

        Returns:
            Contract metadata including name, description, and version
        """
        return self._simulate_with_retry(retry_attempts, "get_contract_metadata")

    def get_version(
        self, *, retry_attempts: Optional[int] = None,
    ) -> str:
        """Get contract version string.

        Args:
            retry_attempts: Override default retry count for this call.

        Returns:
            Semantic version string (e.g. "0.1.0")
        """
        return self._simulate_with_retry(retry_attempts, "get_version")

    def get_multisig_proposal(
        self, proposal_id: str,
        *, retry_attempts: Optional[int] = None,
    ) -> MultiSigProposal:
        """Get multi-sig attestation proposal.

        Args:
            proposal_id: Proposal ID
            retry_attempts: Override default retry count for this call.

        Returns:
            MultiSigProposal with cosigner count and finalization status
        """
        return self._simulate_with_retry(
            retry_attempts,
            "get_multisig_proposal", self._str(proposal_id)
        )

    def list_open_proposals(
        self, subject: str, start: int = 0, limit: int = 50,
        *, retry_attempts: Optional[int] = None,
    ) -> List[MultiSigProposal]:
        """List open multi-sig proposals for a subject.

        Args:
            subject: Subject address
            start: Pagination offset
            limit: Pagination limit
            retry_attempts: Override default retry count for this call.

        Returns:
            List of open MultiSigProposal records
        """
        if not isinstance(start, int) or start < 0:
            raise TrustLinkError("start must be a non-negative integer")
        if not isinstance(limit, int) or limit < 0:
            raise TrustLinkError("limit must be a non-negative integer")
        result = self._simulate_with_retry(
            retry_attempts,
            "list_open_proposals",
            self._addr(subject),
            self._u32(start),
            self._u32(limit),
        )
        return self._decode_proposal_vec(result)

    def get_multisig_ttl(
        self, *, retry_attempts: Optional[int] = None,
    ) -> int:
        """Get the multi-sig proposal TTL (in ledgers).

        Args:
            retry_attempts: Override default retry count for this call.

        Returns:
            TTL as an integer
        """
        result = self._simulate_with_retry(retry_attempts, "get_multisig_ttl")
        return self._decode_u64(result)

    def is_whitelisted(
        self, issuer: str, subject: str,
        *, retry_attempts: Optional[int] = None,
    ) -> bool:
        """Check if subject is whitelisted by issuer.

        Args:
            issuer: Issuer address
            subject: Subject address
            retry_attempts: Override default retry count for this call.

        Returns:
            True if subject is whitelisted
        """
        return self._simulate_with_retry(
            retry_attempts,
            "is_whitelisted", self._addr(issuer), self._addr(subject)
        )

    # ─── Bundle Reads ──────────────────────────────────────────────────────────

    def get_bundle(
        self, bundle_id: str,
        *, retry_attempts: Optional[int] = None,
    ) -> Any:
        """Get an attestation bundle by ID.

        Args:
            bundle_id: Bundle ID
            retry_attempts: Override default retry count for this call.

        Returns:
            Decoded bundle record
        """
        return self._simulate_with_retry(
            retry_attempts,
            "get_bundle", self._str(bundle_id)
        )

    def get_bundle_attestations(
        self, bundle_id: str,
        *, retry_attempts: Optional[int] = None,
    ) -> List[Attestation]:
        """Get all attestations belonging to a bundle.

        Args:
            bundle_id: Bundle ID
            retry_attempts: Override default retry count for this call.

        Returns:
            List of attestations in the bundle
        """
        return self._simulate_with_retry(
            retry_attempts,
            "get_bundle_attestations", self._str(bundle_id)
        )

    def is_bundle_valid(
        self, bundle_id: str,
        *, retry_attempts: Optional[int] = None,
    ) -> bool:
        """Check whether a bundle is valid (all members valid).

        Args:
            bundle_id: Bundle ID
            retry_attempts: Override default retry count for this call.

        Returns:
            True if the bundle is valid
        """
        return self._simulate_with_retry(
            retry_attempts,
            "is_bundle_valid", self._str(bundle_id)
        )

    def get_issuer_bundles(
        self, issuer: str, offset: int = 0, limit: int = 50,
        *, retry_attempts: Optional[int] = None,
    ) -> List[Any]:
        """Get bundles created by an issuer.

        Args:
            issuer: Issuer address
            offset: Pagination offset
            limit: Pagination limit
            retry_attempts: Override default retry count for this call.

        Returns:
            List of bundle records
        """
        return self._simulate_with_retry(
            retry_attempts,
            "get_issuer_bundles",
            self._addr(issuer),
            self._u32(offset),
            self._u32(limit),
        )

    def get_subject_bundles(
        self, subject: str, offset: int = 0, limit: int = 50,
        *, retry_attempts: Optional[int] = None,
    ) -> List[Any]:
        """Get bundles for a subject.

        Args:
            subject: Subject address
            offset: Pagination offset
            limit: Pagination limit
            retry_attempts: Override default retry count for this call.

        Returns:
            List of bundle records
        """
        return self._simulate_with_retry(
            retry_attempts,
            "get_subject_bundles",
            self._addr(subject),
            self._u32(offset),
            self._u32(limit),
        )

    # ─── Endorsement Reads ─────────────────────────────────────────────────────

    def get_endorsement_count(
        self, attestation_id: str,
        *, retry_attempts: Optional[int] = None,
    ) -> int:
        """Get the number of endorsements for an attestation.

        Args:
            attestation_id: Attestation ID
            retry_attempts: Override default retry count for this call.

        Returns:
            Endorsement count
        """
        return self._simulate_with_retry(
            retry_attempts,
            "get_endorsement_count", self._str(attestation_id)
        )

    def list_endorsements_by_endorser(
        self, endorser: str, start: int = 0, limit: int = 50,
        *, retry_attempts: Optional[int] = None,
    ) -> List[Endorsement]:
        """List endorsements made by an endorser.

        Args:
            endorser: Endorser address
            start: Pagination offset
            limit: Pagination limit
            retry_attempts: Override default retry count for this call.

        Returns:
            List of Endorsement records
        """
        return self._simulate_with_retry(
            retry_attempts,
            "list_endorsements_by_endorser",
            self._addr(endorser),
            self._u32(start),
            self._u32(limit),
        )

    # ─── Contract Status Reads ─────────────────────────────────────────────────

    def is_paused(
        self, *, retry_attempts: Optional[int] = None,
    ) -> bool:
        """Check whether the contract is paused.

        Args:
            retry_attempts: Override default retry count for this call.

        Returns:
            True if the contract is paused
        """
        return self._simulate_with_retry(retry_attempts, "is_paused")

    def health_check(
        self, *, retry_attempts: Optional[int] = None,
    ) -> HealthStatus:
        """Get contract health status.

        Args:
            retry_attempts: Override default retry count for this call.

        Returns:
            HealthStatus record
        """
        return self._simulate_with_retry(retry_attempts, "health_check")

    def get_fee_config(
        self, *, retry_attempts: Optional[int] = None,
    ) -> FeeConfig:
        """Get the contract fee configuration.

        Args:
            retry_attempts: Override default retry count for this call.

        Returns:
            FeeConfig record
        """
        return self._simulate_with_retry(retry_attempts, "get_fee_config")

    def get_admin(
        self, *, retry_attempts: Optional[int] = None,
    ) -> str:
        """Get the contract admin address.

        Args:
            retry_attempts: Override default retry count for this call.

        Returns:
            Admin address
        """
        return self._simulate_with_retry(retry_attempts, "get_admin")

    # ─── Attestation Request Reads ─────────────────────────────────────────────

    def get_attestation_request(
        self, request_id: str,
        *, retry_attempts: Optional[int] = None,
    ) -> AttestationRequest:
        """Get an attestation request by ID.

        Args:
            request_id: Request ID
            retry_attempts: Override default retry count for this call.

        Returns:
            AttestationRequest record
        """
        return self._simulate_with_retry(
            retry_attempts,
            "get_attestation_request", self._str(request_id)
        )

    def get_pending_requests(
        self, issuer: str, offset: int = 0, limit: int = 50,
        *, retry_attempts: Optional[int] = None,
    ) -> List[AttestationRequest]:
        """Get pending attestation requests for an issuer.

        Args:
            issuer: Issuer address
            offset: Pagination offset
            limit: Pagination limit
            retry_attempts: Override default retry count for this call.

        Returns:
            List of pending AttestationRequest records
        """
        return self._simulate_with_retry(
            retry_attempts,
            "get_pending_requests",
            self._addr(issuer),
            self._u32(offset),
            self._u32(limit),
        )

    def get_requests_by_subject(
        self, subject: str, offset: int = 0, limit: int = 50,
        *, retry_attempts: Optional[int] = None,
    ) -> List[AttestationRequest]:
        """Get attestation requests made by a subject.

        Args:
            subject: Subject address
            offset: Pagination offset
            limit: Pagination limit
            retry_attempts: Override default retry count for this call.

        Returns:
            List of AttestationRequest records
        """
        return self._simulate_with_retry(
            retry_attempts,
            "get_requests_by_subject",
            self._addr(subject),
            self._u32(offset),
            self._u32(limit),
        )

    # ─── Write Operations ──────────────────────────────────────────────────────
    # Write operations are NOT retried automatically — retrying a submitted
    # transaction can cause double-submission.  Callers who need idempotency
    # on writes must implement their own logic.

    def create_attestation(
        self,
        issuer_secret: str,
        subject: str,
        claim_type: str,
        expiration: Optional[int] = None,
        metadata: Optional[str] = None,
    ) -> None:
        """Create attestation.

        Args:
            issuer_secret: Issuer secret key
            subject: Subject address
            claim_type: Claim type identifier
            expiration: Optional expiration timestamp
            metadata: Optional metadata
        """
        self._invoke(
            issuer_secret,
            "create_attestation",
            self._addr(Keypair.from_secret(issuer_secret).public_key),
            self._addr(subject),
            self._str(claim_type),
            self._opt_u64(expiration),
            self._opt_str(metadata),
            self._null(),  # tags
        )

    def revoke_attestation(
        self,
        issuer_secret: str,
        attestation_id: str,
        reason: Optional[str] = None,
    ) -> None:
        """Revoke attestation.

        Args:
            issuer_secret: Issuer secret key
            attestation_id: Attestation ID
            reason: Optional revocation reason
        """
        self._invoke(
            issuer_secret,
            "revoke_attestation",
            self._addr(Keypair.from_secret(issuer_secret).public_key),
            self._str(attestation_id),
            self._opt_str(reason),
        )

    def register_issuer(self, admin_secret: str, issuer: str) -> None:
        """Register issuer (admin only).

        Args:
            admin_secret: Admin secret key
            issuer: Issuer address to register
        """
        admin_addr = Keypair.from_secret(admin_secret).public_key
        self._invoke(
            admin_secret,
            "register_issuer",
            self._addr(admin_addr),
            self._addr(issuer),
        )

    def remove_issuer(self, admin_secret: str, issuer: str) -> None:
        """Remove issuer (admin only).

        Args:
            admin_secret: Admin secret key
            issuer: Issuer address to remove
        """
        admin_addr = Keypair.from_secret(admin_secret).public_key
        self._invoke(
            admin_secret,
            "remove_issuer",
            self._addr(admin_addr),
            self._addr(issuer),
        )

    def remove_bridge(self, admin_secret: str, bridge: str) -> None:
        """Remove a registered bridge contract (admin only).

        Once removed, the bridge can no longer mint ``Bridged`` attestations;
        any subsequent ``bridge_attestation`` call from it fails with
        ``Unauthorized``.

        Args:
            admin_secret: Admin secret key
            bridge: Bridge contract address to remove
        """
        admin_addr = Keypair.from_secret(admin_secret).public_key
        self._invoke(
            admin_secret,
            "remove_bridge",
            self._addr(admin_addr),
            self._addr(bridge),
        )

    def propose_attestation(
        self,
        issuer_secret: str,
        subject: str,
        claim_type: str,
        required_signers: List[str],
        threshold: int,
    ) -> str:
        """Propose multi-sig attestation.

        Args:
            issuer_secret: Proposer secret key
            subject: Subject address
            claim_type: Claim type identifier
            required_signers: List of required signer addresses
            threshold: Signature threshold

        Returns:
            Proposal ID
        """
        issuer_addr = Keypair.from_secret(issuer_secret).public_key
        return self._invoke(
            issuer_secret,
            "propose_attestation",
            self._addr(issuer_addr),
            self._addr(subject),
            self._str(claim_type),
            self._vec_addr(required_signers),
            self._u32(threshold),
        )

    def cosign_attestation(self, issuer_secret: str, proposal_id: str) -> None:
        """Co-sign multi-sig proposal.

        Args:
            issuer_secret: Co-signer secret key
            proposal_id: Proposal ID
        """
        issuer_addr = Keypair.from_secret(issuer_secret).public_key
        self._invoke(
            issuer_secret,
            "cosign_attestation",
            self._addr(issuer_addr),
            self._str(proposal_id),
        )

    def cancel_multisig_proposal(
        self, proposer_secret: str, proposal_id: str,
    ) -> Any:
        """Cancel an open multi-sig proposal.

        Args:
            proposer_secret: Proposer secret key
            proposal_id: Proposal ID to cancel

        Returns:
            Transaction submission response
        """
        proposer_addr = Keypair.from_secret(proposer_secret).public_key
        return self._invoke(
            proposer_secret,
            "cancel_multisig_proposal",
            self._addr(proposer_addr),
            self._str(proposal_id),
        )

    def add_to_whitelist(self, issuer_secret: str, subject: str) -> None:
        """Add subject to issuer's whitelist.

        Args:
            issuer_secret: Issuer secret key
            subject: Subject address to whitelist
        """
        issuer_addr = Keypair.from_secret(issuer_secret).public_key
        self._invoke(
            issuer_secret,
            "add_to_whitelist",
            self._addr(issuer_addr),
            self._addr(subject),
        )

    def enable_whitelist_mode(self, issuer_secret: str, enabled: bool) -> None:
        """Toggle whitelist mode for issuer.

        Args:
            issuer_secret: Issuer secret key
            enabled: True to enable whitelist mode, False to disable
        """
        issuer_addr = Keypair.from_secret(issuer_secret).public_key
        self._invoke(
            issuer_secret,
            "enable_whitelist_mode",
            self._addr(issuer_addr),
            xdr.SCVal(
                type=xdr.SCValType.SC_VAL_TYPE_BOOL,
                b=enabled,
            ),
        )

    def create_attestation_bundle(
        self,
        issuer_secret: str,
        subject: str,
        claim_types: List[str],
        expiration: Optional[int] = None,
        metadata: Optional[str] = None,
    ) -> str:
        """Create an attestation bundle.

        Args:
            issuer_secret: Issuer secret key
            subject: Subject address
            claim_types: List of claim type identifiers
            expiration: Optional expiration timestamp
            metadata: Optional metadata

        Returns:
            Bundle ID
        """
        issuer_addr = Keypair.from_secret(issuer_secret).public_key
        return self._invoke(
            issuer_secret,
            "create_attestation_bundle",
            self._addr(issuer_addr),
            self._addr(subject),
            self._vec_str(claim_types),
            self._opt_u64(expiration),
            self._opt_str(metadata),
        )

    def endorse_attestation(
        self, endorser_secret: str, attestation_id: str,
    ) -> None:
        """Endorse an attestation.

        Args:
            endorser_secret: Endorser secret key
            attestation_id: Attestation ID to endorse
        """
        endorser_addr = Keypair.from_secret(endorser_secret).public_key
        self._invoke(
            endorser_secret,
            "endorse_attestation",
            self._addr(endorser_addr),
            self._str(attestation_id),
        )

    def request_attestation(
        self,
        subject_secret: str,
        issuer: str,
        claim_type: str,
        expires_at: int,
    ) -> str:
        """Request an attestation from an issuer.

        Args:
            subject_secret: Subject secret key
            issuer: Issuer address
            claim_type: Claim type identifier
            expires_at: Expiration timestamp for the request

        Returns:
            Request ID
        """
        subject_addr = Keypair.from_secret(subject_secret).public_key
        return self._invoke(
            subject_secret,
            "request_attestation",
            self._addr(subject_addr),
            self._addr(issuer),
            self._str(claim_type),
            self._u64(expires_at),
        )

    def fulfill_request(
        self,
        issuer_secret: str,
        request_id: str,
        claim_type: str,
        expiration: Optional[int] = None,
        metadata: Optional[str] = None,
    ) -> None:
        """Fulfill a pending attestation request.

        Args:
            issuer_secret: Issuer secret key
            request_id: Request ID
            claim_type: Claim type identifier
            expiration: Optional expiration timestamp
            metadata: Optional metadata
        """
        issuer_addr = Keypair.from_secret(issuer_secret).public_key
        self._invoke(
            issuer_secret,
            "fulfill_request",
            self._addr(issuer_addr),
            self._str(request_id),
            self._str(claim_type),
            self._opt_u64(expiration),
            self._opt_str(metadata),
        )

    def reject_request(
        self,
        issuer_secret: str,
        request_id: str,
        reason: str,
    ) -> None:
        """Reject a pending attestation request.

        Args:
            issuer_secret: Issuer secret key
            request_id: Request ID
            reason: Rejection reason
        """
        issuer_addr = Keypair.from_secret(issuer_secret).public_key
        self._invoke(
            issuer_secret,
            "reject_request",
            self._addr(issuer_addr),
            self._str(request_id),
            self._str(reason),
        )

    def cancel_request(
        self, subject_secret: str, request_id: str,
    ) -> None:
        """Cancel a pending attestation request.

        Args:
            subject_secret: Subject secret key
            request_id: Request ID
        """
        subject_addr = Keypair.from_secret(subject_secret).public_key
        self._invoke(
            subject_secret,
            "cancel_request",
            self._addr(subject_addr),
            self._str(request_id),
        )

    # ─── Internal Helpers ──────────────────────────────────────────────────────

    def _simulate_with_retry(
        self,
        retry_attempts: Optional[int],
        method: str,
        *args: Any,
    ) -> Any:
        """Simulate *method* with automatic retry on transient failures.

        Uses ``retry_attempts`` if given, otherwise falls back to the
        instance-level default set in the constructor.
        """
        attempts = retry_attempts if retry_attempts is not None else self._retry_attempts
        return with_retry(
            self._simulate,
            method,
            *args,
            max_attempts=attempts,
            base_ms=self._retry_base_ms,
            max_ms=self._retry_max_ms,
        )

    def _simulate(self, method: str, *args: Any) -> Any:
        """Simulate contract call (read-only)."""
        dummy_keypair = Keypair.random()
        account = Account(dummy_keypair.public_key, 0)
        tx = (
            TransactionBuilder(
                account,
                base_fee=BASE_FEE,
                network_passphrase=self.network_passphrase,
            )
            .add_text_memo("sim")
            .append_invoke_host_function_op(
                host_function=xdr.HostFunction(
                    type=xdr.HostFunctionType.HOST_FUNCTION_TYPE_INVOKE_CONTRACT,
                    args=[
                        xdr.SCVal(type=xdr.SCValType.SC_VAL_TYPE_ADDRESS, address=xdr.SCAddress(
                            type=xdr.SCAddressType.SC_ADDRESS_TYPE_CONTRACT,
                            contract_id=xdr.Hash(StrKey.decode_contract(self.contract_id)),
                        )),
                        xdr.SCVal(type=xdr.SCValType.SC_VAL_TYPE_SYMBOL, sym=method.encode()),
                        *args,
                    ],
                ),
                auth=[],
            )
            .set_timeout(30)
            .build()
        )

        result = self.server.simulate_transaction(tx)
        if hasattr(result, "error"):
            raise decode_contract_error(str(result.error)) or TrustLinkError(
                f"Simulation error: {result.error}"
            )

        if not hasattr(result, "result") or not result.result:
            raise TrustLinkError(f"No result from {method}")

        return result.result.retval

    def _invoke(self, secret: str, method: str, *args: Any) -> Any:
        """Invoke contract method (state-changing)."""
        keypair = Keypair.from_secret(secret)
        account = self.server.load_account(keypair.public_key)

        tx = (
            TransactionBuilder(
                account,
                base_fee=BASE_FEE,
                network_passphrase=self.network_passphrase,
            )
            .add_text_memo("invoke")
            .append_invoke_host_function_op(
                host_function=xdr.HostFunction(
                    type=xdr.HostFunctionType.HOST_FUNCTION_TYPE_INVOKE_CONTRACT,
                    args=[
                        xdr.SCVal(type=xdr.SCValType.SC_VAL_TYPE_ADDRESS, address=xdr.SCAddress(
                            type=xdr.SCAddressType.SC_ADDRESS_TYPE_CONTRACT,
                            contract_id=xdr.Hash(StrKey.decode_contract(self.contract_id)),
                        )),
                        xdr.SCVal(type=xdr.SCValType.SC_VAL_TYPE_SYMBOL, sym=method.encode()),
                        *args,
                    ],
                ),
                auth=[],
            )
            .set_timeout(30)
            .build()
        )

        sim_result = self.server.simulate_transaction(tx)
        if hasattr(sim_result, "error"):
            raise decode_contract_error(str(sim_result.error)) or TrustLinkError(
                f"Simulation error: {sim_result.error}"
            )

        tx = self.server.prepare_transaction(tx)
        tx.sign(keypair)

        response = self.server.submit_transaction(tx)
        if response.get("status") == "ERROR":
            raise TrustLinkError(f"Transaction failed: {response}")

        return response

    # ─── Decoding Helpers ──────────────────────────────────────────────────────

    @staticmethod
    def _decode_u64(val: Any) -> int:
        """Decode an SCVal u64 into a Python int."""
        if isinstance(val, int):
            return val
        u64 = getattr(val, "u64", None)
        if u64 is not None:
            return int(u64)
        raise TrustLinkError(f"Expected u64 SCVal, got {val!r}")

    @staticmethod
    def _decode_bool_vec(val: Any) -> List[bool]:
        """Decode an SCVal Vec<Bool> into a list of Python bools."""
        if isinstance(val, list):
            return [bool(v) for v in val]
        vec = getattr(val, "vec", None)
        if vec is None:
            raise TrustLinkError(f"Expected Vec<Bool> SCVal, got {val!r}")
        out: List[bool] = []
        for item in vec:
            b = getattr(item, "b", None)
            if b is None:
                raise TrustLinkError(f"Expected Bool SCVal element, got {item!r}")
            out.append(bool(b))
        return out

    @staticmethod
    def _decode_proposal_vec(val: Any) -> List[MultiSigProposal]:
        """Decode an SCVal Vec<MultiSigProposal> into Python objects."""
        if isinstance(val, list):
            return list(val)
        vec = getattr(val, "vec", None)
        if vec is None:
            raise TrustLinkError(f"Expected Vec<MultiSigProposal> SCVal, got {val!r}")
        out: List[MultiSigProposal] = []
        for item in vec:
            if isinstance(item, MultiSigProposal):
                out.append(item)
                continue
            decoder = getattr(MultiSigProposal, "from_scval", None)
            if callable(decoder):
                out.append(decoder(item))
            else:
                out.append(item)
        return out

    # ─── SCVal Helpers (delegate to _base) ────────────────────────────────────

    _str = staticmethod(_base.sc_str)
    _addr = staticmethod(_base.sc_addr)
    _u32 = staticmethod(_base.sc_u32)
    _u64 = staticmethod(_base.sc_u64)
    _opt_str = staticmethod(_base.sc_opt_str)
    _opt_u64 = staticmethod(_base.sc_opt_u64)
    _vec_str = staticmethod(_base.sc_vec_str)
    _vec_addr = staticmethod(_base.sc_vec_addr)
    _null = staticmethod(_base.sc_null)
