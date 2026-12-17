"""
GENERATED FILE — DO NOT EDIT BY HAND.
Run `node scripts/generate-error-codes.mjs` (or `make generate`) to regenerate.
Source of truth: src/errors.rs
"""

from typing import Dict

# Map of contract error code -> error name, generated from src/errors.rs.
CONTRACT_ERRORS: Dict[int, str] = {
    1: "AlreadyInitialized",
    2: "NotInitialized",
    3: "Unauthorized",  # Caller lacks required permissions. Includes rejection when `issuer` equals `subject` in `create_attestation`.
    4: "NotFound",
    5: "DuplicateAttestation",
    6: "AlreadyRevoked",
    7: "Expired",
    8: "InvalidValidFrom",
    9: "InvalidExpiration",
    10: "MetadataTooLong",
    11: "InvalidTimestamp",
    12: "InvalidFee",
    13: "FeeTokenRequired",
    14: "TooManyTags",
    15: "TagTooLong",
    16: "InvalidThreshold",  # Threshold must be >= 1 and <= number of required signers.
    17: "NotRequiredSigner",  # The signer is not in the proposal's required_signers list.
    18: "AlreadySigned",  # The signer has already co-signed this proposal.
    19: "ProposalFinalized",  # The proposal has already been finalized.
    20: "ProposalExpired",  # The proposal has expired without reaching threshold.
    21: "ReasonTooLong",  # The revocation reason exceeds the maximum allowed length of 128 characters.
    22: "CannotEndorseOwn",  # Endorser cannot endorse their own attestation.
    23: "AlreadyEndorsed",  # Endorser has already endorsed this attestation.
    24: "ContractPaused",  # The contract is paused; write operations are temporarily disabled.
    25: "SubjectNotWhitelisted",  # Subject is not on the issuer's whitelist and the issuer has whitelist mode enabled.
    26: "InvalidClaimType",  # Claim type string is empty, too long, or contains disallowed characters.
    27: "InvalidJurisdiction",  # Jurisdiction code is not a valid ISO 3166-1 alpha-2 code.
    28: "RateLimited",  # Issuer has exceeded the minimum issuance interval (rate limit).
    29: "LimitExceeded",  # Storage limit exceeded for issuer or subject.
    30: "ProposalCancelled",  # The proposal has been cancelled by the proposer.
    31: "AlreadyDisputed",  # Dispute has already been raised for this attestation.
    32: "InvalidAttestation",  # Attestation is in an invalid state (revoked, deleted, or otherwise cannot be transferred/disputed).
    33: "NotDisputed",  # Attestation is not disputed.
    34: "InvalidMetadata",  # Metadata does not match required format or constraints.
    35: "ConstraintViolation",  # Constraint violation for claim type.
    36: "InvalidSourceReference",  # Source reference string is missing or empty.
    37: "RequestAlreadyProcessed",  # Request has already been processed.
    38: "RequestExpired",  # Request has expired.
    39: "DuplicateRequest",  # Duplicate request.
    40: "LastAdminCannotBeRemoved",  # Cannot remove the last admin.
    41: "InvalidFeeToken",  # Invalid fee token.
    42: "CannotDelegateToSelf",  # Cannot delegate to self.
    43: "AlreadyApproved",  # Already approved.
    44: "CouncilProposalExecuted",  # Council proposal has already been executed.
    45: "TimelockNotReady",  # Timelock period has not elapsed yet.
    46: "InvalidChunkSize",  # `chunk_size` passed to `set_chunk_size` is 0 or otherwise out of range.
    47: "NotRegisteredClaimType",  # Claim type is not in the registry when registration is required.
    48: "InvalidTemplateId",  # Issue #1579: Template ID is empty, too long, or contains disallowed characters.
    50: "ConflictError",  # Issue #1566: A resource with this identifier already exists (e.g., template already exists).
    52: "IssuerPendingRequestLimitExceeded",  # Issuer has too many pending requests (rate limit exceeded).
    53: "SubjectIssuerPendingRequestLimitExceeded",  # Subject-issuer pair has too many pending requests (rate limit exceeded).
    54: "ClaimTypeDeprecated",  # Claim type has been deprecated; new attestations cannot be issued for it.
    55: "InvalidConfigValue",  # Issue #1519: An admin setter received an out-of-range value (e.g. zero multisig TTL, unbounded chunk size, zero limits, revocation_weight > 100).
}
