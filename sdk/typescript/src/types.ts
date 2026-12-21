/**
 * TypeScript types mirroring the TrustLink Soroban contract data structures.
 */

// Error code table is generated from src/errors.rs — do not hand-edit this import.
// Run `node scripts/generate-error-codes.mjs` (or `make generate`) to regenerate.
import { ERROR_CODES } from "./generated/error-codes";

export interface Attestation {
  id: string;
  issuer: string;
  subject: string;
  claim_type: string;
  timestamp: bigint;
  expiration: bigint | null;
  revoked: boolean;
  metadata: string | null;
  valid_from: bigint | null;
  origin: AttestationOrigin;
  source_chain: string | null;
  source_tx: string | null;
  tags: string[] | null;
  jurisdiction: string | null;
  revocation_reason: string | null;
  deleted: boolean;
}

export type AttestationStatus = "Valid" | "Expired" | "Revoked" | "Pending";

export type AttestationOrigin = "Native" | "Imported" | "Bridged";

export type IssuerTier = "Basic" | "Verified" | "Premium";

export interface Delegation {
  delegator: string;
  delegate: string;
  claim_types: string[] | null;
  expires_at: bigint | null;
}

export interface IssuerStats {
  total_issued: bigint;
}

export interface IssuerMetadata {
  name: string;
  url: string;
  description: string;
}

export interface FeeConfig {
  attestation_fee: bigint;
  fee_collector: string;
  fee_token: string | null;
}

export interface TtlConfig {
  ttl_days: number;
}

export interface StorageLimits {
  max_attestations_per_subject: number;
  max_attestations_per_issuer: number;
  max_tags_per_attestation: number;
  max_tag_length: number;
  max_metadata_length: number;
}

export interface ContractConfig {
  ttl_config: TtlConfig;
  limits: StorageLimits;
  fee_config: FeeConfig;
  contract_name: string;
  contract_version: string;
  contract_description: string;
  multisig_ttl_days: number;
}

export interface ContractMetadata {
  name: string;
  version: string;
  description: string;
}

export interface ClaimTypeInfo {
  claim_type: string;
  description: string;
}

/**
 * Result of a batched `has_valid_claim_batch` query: one entry per subject,
 * in the same order as the input subjects array.
 */
export interface ClaimBatchResult {
  subjects: string[];
  claim_type: string;
  results: boolean[];
}

export interface GlobalStats {
  total_attestations: bigint;
  total_revocations: bigint;
  total_issuers: bigint;
}

export interface HealthStatus {
  initialized: boolean;
  admin_set: boolean;
  issuer_count: bigint;
  total_attestations: bigint;
}

export interface MultiSigProposal {
  id: string;
  proposer: string;
  subject: string;
  claim_type: string;
  required_signers: string[];
  threshold: number;
  signers: string[];
  created_at: bigint;
  expires_at: bigint;
  finalized: boolean;
  cancelled: boolean;
}

export interface Council {
  members: string[];
  threshold: number;
  created_at: number;
}

export interface CouncilProposal {
  id: string;
  proposer: string;
  action: string;
  payload: string;
  approvals: string[];
  threshold: number;
  created_at: number;
  expires_at: number;
  executed: boolean;
}

export interface Endorsement {
  attestation_id: string;
  endorser: string;
  timestamp: bigint;
}

export interface Template {
  id: string;
  issuer: string;
  name: string;
  claim_type: string;
  description: string | null;
}

export type AuditAction = "Created" | "Revoked" | "Renewed" | "Updated" | "Transferred";

export interface AuditEntry {
  action: AuditAction;
  actor: string;
  timestamp: bigint;
  details: string | null;
}

export interface ExpirationHook {
  callback_contract: string;
  notify_days_before: number;
}

export type RequestStatus = "Pending" | "Fulfilled" | "Rejected";

export interface AttestationRequest {
  id: string;
  subject: string;
  issuer: string;
  claim_type: string;
  timestamp: bigint;
  expires_at: bigint;
  status: RequestStatus;
  rejection_reason: string | null;
}

/**
 * A point-in-time snapshot of an attestation's mutable fields, saved before
 * each amendment so callers can reconstruct the full version history.
 */
export interface AttestationVersionSnapshot {
  version: number;
  metadata: string | null;
  amended_at: bigint;
  amended_by: string;
}

/**
 * Configurable parameters for issuer reputation decay, applied at read time
 * inside `get_confidence_score`.
 */
export interface DecayConfig {
  /** Number of days of inactivity after which the score is halved (0 disables inactivity decay). */
  half_life_days: number;
  /** Scaling factor (0–100) applied to the revocation ratio before subtracting from the score. */
  revocation_weight: number;
}

/**
 * Status of a dispute record.
 * Mirrors the contract's `DisputeStatus` enum discriminants (`Open = 0`, `Upheld = 1`, `Rejected = 2`).
 */
export enum DisputeStatus {
  /** Dispute is currently open and unresolved. */
  Open = 0,
  /** Dispute was upheld (subject's claim was valid). */
  Upheld = 1,
  /** Dispute was rejected (issuer's attestation was valid). */
  Rejected = 2,
}

/**
 * A dispute record raised by a subject against one of their attestations.
 * Records remain after resolution to maintain an audit trail.
 */
export interface DisputeRecord {
  attestation_id: string;
  subject: string;
  reason: string;
  disputed_at: bigint;
  status: DisputeStatus;
  resolved_by: string | null;
  resolved_at: bigint | null;
  resolution_note: string | null;
}

/**
 * Metadata for a bundle of attestations issued atomically.
 */
export interface AttestationBundle {
  id: string;
  issuer: string;
  subject: string;
  claim_types: string[];
  timestamp: bigint;
  attestation_ids: string[];
  all_valid: boolean;
}

export class TrustLinkError extends Error {
  constructor(public readonly code: number, name: string, message?: string) {
    super(message ?? name);
    this.name = name;
    Object.setPrototypeOf(this, new.target.prototype);
  }
}

export class AlreadyInitializedError extends TrustLinkError {
  constructor() { super(1, "AlreadyInitialized"); }
}
export class NotInitializedError extends TrustLinkError {
  constructor() { super(2, "NotInitialized"); }
}
export class UnauthorizedError extends TrustLinkError {
  constructor() { super(3, "Unauthorized"); }
}
export class NotFoundError extends TrustLinkError {
  constructor() { super(4, "NotFound"); }
}
export class DuplicateAttestationError extends TrustLinkError {
  constructor() { super(5, "DuplicateAttestation"); }
}
export class AlreadyRevokedError extends TrustLinkError {
  constructor() { super(6, "AlreadyRevoked"); }
}
export class ExpiredError extends TrustLinkError {
  constructor() { super(7, "Expired"); }
}
export class InvalidValidFromError extends TrustLinkError {
  constructor() { super(8, "InvalidValidFrom"); }
}
export class InvalidExpirationError extends TrustLinkError {
  constructor() { super(9, "InvalidExpiration"); }
}
export class MetadataTooLongError extends TrustLinkError {
  constructor() { super(10, "MetadataTooLong"); }
}
export class InvalidTimestampError extends TrustLinkError {
  constructor() { super(11, "InvalidTimestamp"); }
}
export class InvalidFeeError extends TrustLinkError {
  constructor() { super(12, "InvalidFee"); }
}
export class FeeTokenRequiredError extends TrustLinkError {
  constructor() { super(13, "FeeTokenRequired"); }
}
export class TooManyTagsError extends TrustLinkError {
  constructor() { super(14, "TooManyTags"); }
}
export class TagTooLongError extends TrustLinkError {
  constructor() { super(15, "TagTooLong"); }
}
export class InvalidThresholdError extends TrustLinkError {
  constructor() { super(16, "InvalidThreshold"); }
}
export class NotRequiredSignerError extends TrustLinkError {
  constructor() { super(17, "NotRequiredSigner"); }
}
export class AlreadySignedError extends TrustLinkError {
  constructor() { super(18, "AlreadySigned"); }
}
export class ProposalFinalizedError extends TrustLinkError {
  constructor() { super(19, "ProposalFinalized"); }
}
export class ProposalExpiredError extends TrustLinkError {
  constructor() { super(20, "ProposalExpired"); }
}
export class ReasonTooLongError extends TrustLinkError {
  constructor() { super(21, "ReasonTooLong"); }
}
export class CannotEndorseOwnError extends TrustLinkError {
  constructor() { super(22, "CannotEndorseOwn"); }
}
export class AlreadyEndorsedError extends TrustLinkError {
  constructor() { super(23, "AlreadyEndorsed"); }
}
export class ContractPausedError extends TrustLinkError {
  constructor() { super(24, "ContractPaused"); }
}
export class SubjectNotWhitelistedError extends TrustLinkError {
  constructor() { super(25, "SubjectNotWhitelisted"); }
}
export class InvalidClaimTypeError extends TrustLinkError {
  constructor() { super(26, "InvalidClaimType"); }
}
export class InvalidJurisdictionError extends TrustLinkError {
  constructor() { super(27, "InvalidJurisdiction"); }
}
export class RateLimitedError extends TrustLinkError {
  constructor() { super(28, "RateLimited"); }
}
export class LimitExceededError extends TrustLinkError {
  constructor() { super(29, "LimitExceeded"); }
}
export class ProposalCancelledError extends TrustLinkError {
  constructor() { super(30, "ProposalCancelled"); }
}
export class InvalidSourceReferenceError extends TrustLinkError {
  constructor() { super(44, "InvalidSourceReference"); }
}

/**
 * Named error class registry — typed classes keyed by error name.
 * Named classes give call-sites `instanceof` checking while the
 * code→name mapping is authoritative in the generated ERROR_CODES table.
 */
const NAMED_ERROR_CLASSES: Record<string, new () => TrustLinkError> = {
  AlreadyInitialized: AlreadyInitializedError,
  NotInitialized: NotInitializedError,
  Unauthorized: UnauthorizedError,
  NotFound: NotFoundError,
  DuplicateAttestation: DuplicateAttestationError,
  AlreadyRevoked: AlreadyRevokedError,
  Expired: ExpiredError,
  InvalidValidFrom: InvalidValidFromError,
  InvalidExpiration: InvalidExpirationError,
  MetadataTooLong: MetadataTooLongError,
  InvalidTimestamp: InvalidTimestampError,
  InvalidFee: InvalidFeeError,
  FeeTokenRequired: FeeTokenRequiredError,
  TooManyTags: TooManyTagsError,
  TagTooLong: TagTooLongError,
  InvalidThreshold: InvalidThresholdError,
  NotRequiredSigner: NotRequiredSignerError,
  AlreadySigned: AlreadySignedError,
  ProposalFinalized: ProposalFinalizedError,
  ProposalExpired: ProposalExpiredError,
  ReasonTooLong: ReasonTooLongError,
  CannotEndorseOwn: CannotEndorseOwnError,
  AlreadyEndorsed: AlreadyEndorsedError,
  ContractPaused: ContractPausedError,
  SubjectNotWhitelisted: SubjectNotWhitelistedError,
  InvalidClaimType: InvalidClaimTypeError,
  InvalidJurisdiction: InvalidJurisdictionError,
  RateLimited: RateLimitedError,
  LimitExceeded: LimitExceededError,
  ProposalCancelled: ProposalCancelledError,
  InvalidSourceReference: InvalidSourceReferenceError,
};

/**
 * Build the code→class lookup from the generated ERROR_CODES table so that
 * any future code/name added to src/errors.rs will be picked up automatically
 * after re-running `make generate`.
 */
const ERROR_BY_CODE: Record<number, new () => TrustLinkError> = Object.fromEntries(
  Object.entries(ERROR_CODES)
    .filter(([, name]) => name in NAMED_ERROR_CLASSES)
    .map(([code, name]) => [Number(code), NAMED_ERROR_CLASSES[name]])
);

const ERROR_BY_NAME: Record<string, new () => TrustLinkError> = NAMED_ERROR_CLASSES;

/**
 * Parse a contract simulation error string into a typed TrustLinkError.
 * Returns null if the error string does not match a known contract error.
 */
export function parseTrustLinkError(errorMessage: string): TrustLinkError | null {
  const codeMatch = errorMessage.match(/Error\(Contract,\s*#(\d+)\)/);
  if (codeMatch) {
    const Cls = ERROR_BY_CODE[parseInt(codeMatch[1], 10)];
    if (Cls) return new Cls();
  }
  for (const [name, Cls] of Object.entries(ERROR_BY_NAME)) {
    if (errorMessage.includes(name)) return new Cls();
  }
  return null;
}

/** Return the canonical error name for a numeric contract error code, or null. */
export function classifyErrorCode(code: number): string | null {
  const Cls = ERROR_BY_CODE[code];
  if (!Cls) return null;
  return new Cls().name;
}

/** All known contract error codes mapped by this SDK (code → name). */
export function knownErrorCodes(): Record<number, string> {
  const out: Record<number, string> = {};
  for (const [code, Cls] of Object.entries(ERROR_BY_CODE)) {
    out[Number(code)] = new Cls().name;
  }
  return out;
}

/**
 * Structured export of all data held about a subject, suitable for a
 * GDPR/CCPA data-portability response.
 */
export interface SubjectDataExport {
  subject: string;
  exportedAt: string;
  attestations: Array<{
    attestation: Attestation;
    auditLog: AuditEntry[];
    endorsements: Endorsement[];
  }>;
  requestHistory: AttestationRequest[];
  summary: {
    totalAttestations: number;
    activeAttestations: number;
    revokedAttestations: number;
    deletedAttestations: number;
    totalEndorsements: number;
    totalAuditEntries: number;
  };
}

export interface AttestationTemplate {
  issuer: string;
  template_id: string;
  claim_type: string;
  metadata: string | null;
}

export type Network = "testnet" | "mainnet" | "local";

export interface TrustLinkClientOptions {
  contractId: string;
  network: Network;
  rpcUrl?: string;
  retry?: import("./resilience").RetryOptions;
  circuitBreaker?: import("./resilience").CircuitBreakerOptions;
  resilience?: import("./resilience").ResilienceConfig;
}
