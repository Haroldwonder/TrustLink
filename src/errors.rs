//! Error definitions for TrustLink.
//!
//! All contract error codes are defined here and re-exported from the crate root.
//!
//! This enum is limited to 50 variants by Soroban's #[contracterror] constraint.
//! Rarely-used errors or errors that apply to specific entry points only should
//! be consolidated where semantically equivalent.
//!
//! ## Merged variants (removed to stay under the 50-case limit)
//!
//! | Removed variant                           | Maps to               | Former code |
//! |-------------------------------------------|-----------------------|-------------|
//! | `CannotDelegateToSelf`                    | `Unauthorized`        | 42          |
//! | `AlreadyApproved`                         | `AlreadySigned`       | 43          |
//! | `CouncilProposalExecuted`                 | `ProposalFinalized`   | 44          |
//! | `ConflictError`                           | `DuplicateAttestation`| 50          |
//! | duplicate `InvalidAttestation`            | `InvalidAttestation`  | 51          |
//! | `IssuerPendingRequestLimitExceeded`       | `LimitExceeded`       | 52          |
//! | `SubjectIssuerPendingRequestLimitExceeded`| `LimitExceeded`       | 53          |

use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Error {
    // Core state errors (1-10)
    AlreadyInitialized = 1,
    NotInitialized = 2,
    /// Caller lacks required permissions. Includes rejection when `issuer` equals `subject` in
    /// `create_attestation`, when a delegate-to-self is attempted, and when an invalid admin
    /// transfer target is supplied.
    Unauthorized = 3,
    NotFound = 4,
    /// Duplicate attestation. Also returned when a bridged source transaction has already been
    /// relayed, when a template with the same ID already exists, or when duplicate IDs appear
    /// in a batch input.
    DuplicateAttestation = 5,
    AlreadyRevoked = 6,
    Expired = 7,
    InvalidValidFrom = 8,
    InvalidExpiration = 9,
    MetadataTooLong = 10,

    // Validation errors (11-30)
    InvalidTimestamp = 11,
    InvalidFee = 12,
    FeeTokenRequired = 13,
    TooManyTags = 14,
    TagTooLong = 15,
    /// Threshold must be >= 1 and <= number of required signers.
    InvalidThreshold = 16,
    /// The signer is not in the proposal's required_signers list.
    NotRequiredSigner = 17,
    /// The signer has already co-signed this proposal. Also returned when an action has already
    /// been approved.
    AlreadySigned = 18,
    /// The proposal has already been finalized. Also returned when a council proposal has already
    /// been executed.
    ProposalFinalized = 19,
    /// The proposal has expired without reaching threshold.
    ProposalExpired = 20,
    /// The revocation reason exceeds the maximum allowed length of 128 characters.
    ReasonTooLong = 21,
    /// Endorser cannot endorse their own attestation.
    CannotEndorseOwn = 22,
    /// Endorser has already endorsed this attestation.
    AlreadyEndorsed = 23,
    /// The contract is paused; write operations are temporarily disabled.
    ContractPaused = 24,
    /// Subject is not on the issuer's whitelist and the issuer has whitelist mode enabled.
    SubjectNotWhitelisted = 25,
    /// Claim type string is empty, too long, or contains disallowed characters.
    InvalidClaimType = 26,
    /// Jurisdiction code is not a valid ISO 3166-1 alpha-2 code.
    InvalidJurisdiction = 27,
    /// Issuer has exceeded the minimum issuance interval (rate limit).
    RateLimited = 28,
    /// Storage limit exceeded for issuer or subject. Also returned when issuer or subject-issuer
    /// pending request counts exceed their configured limits.
    LimitExceeded = 29,
    /// The proposal has been cancelled by the proposer.
    ProposalCancelled = 30,

    // Attestation/dispute state errors (31-36)
    /// Dispute has already been raised for this attestation.
    AlreadyDisputed = 31,
    /// Attestation is in an invalid state (revoked, deleted, expired, or otherwise cannot be
    /// transferred, disputed, endorsed, or renewed).
    InvalidAttestation = 32,
    /// Attestation is not disputed.
    NotDisputed = 33,
    /// Metadata does not match required format or constraints.
    InvalidMetadata = 34,
    /// Constraint violation for claim type.
    ConstraintViolation = 35,
    /// Source reference string is missing or empty.
    InvalidSourceReference = 36,

    // Request lifecycle (37-39)
    /// Request has already been processed.
    RequestAlreadyProcessed = 37,
    /// Request has expired.
    RequestExpired = 38,
    /// Duplicate request.
    DuplicateRequest = 39,

    // Admin and governance (40-41)
    /// Cannot remove the last admin.
    LastAdminCannotBeRemoved = 40,
    /// Invalid fee token.
    InvalidFeeToken = 41,

    // Codes 42, 43, 44 are retired (formerly CannotDelegateToSelf, AlreadyApproved,
    // CouncilProposalExecuted — merged into Unauthorized, AlreadySigned, ProposalFinalized).
    // Do not reuse these codes.

    // Council/governance operations (45-46)
    /// Timelock period has not elapsed yet.
    TimelockNotReady = 45,
    /// `chunk_size` passed to `set_chunk_size` is 0 or otherwise out of range.
    InvalidChunkSize = 46,

    // Template and registry (47-48)
    /// Claim type is not in the registry when registration is required.
    NotRegisteredClaimType = 47,
    /// Issue #1579: Template ID is empty, too long, or contains disallowed characters.
    InvalidTemplateId = 48,

    // Code 49 is intentionally reserved (retired from prior use); do not reuse it.

    // New variants using freed codes 50-52 (formerly ConflictError, duplicate InvalidAttestation,
    // IssuerPendingRequestLimitExceeded — merged into DuplicateAttestation / LimitExceeded).
    /// Proposal quorum has not been reached.
    QuorumNotReached = 50,
    /// Feature not yet implemented.
    NotImplemented = 51,
    /// The caller's `expected_version` argument does not match the contract's currently deployed
    /// version, as returned by `get_version()`. Returned by state-changing entry points that opt
    /// into the version-guard pattern documented on
    /// [`crate::validation::Validation::require_version_match`].
    VersionMismatch = 52,

    // Code 53 is retired (formerly SubjectIssuerPendingRequestLimitExceeded — merged into
    // LimitExceeded). Do not reuse this code.

    /// Claim type has been deprecated; new attestations cannot be issued for it.
    ClaimTypeDeprecated = 54,
    /// Issue #1519: An admin setter received an out-of-range value (e.g. zero multisig TTL,
    /// unbounded chunk size, zero limits, revocation_weight > 100, or an invalid TTL value).
    InvalidConfigValue = 55,
}
