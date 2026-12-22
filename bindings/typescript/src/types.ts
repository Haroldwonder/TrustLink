/**
 * TrustLink Contract — TypeScript type definitions
 *
 * Auto-generated from src/types.rs and src/errors.rs.
 * Do NOT edit by hand — run `make bindings` to regenerate.
 */

import { xdr } from "@stellar/stellar-sdk";

// ─── Enums ────────────────────────────────────────────────────────────────────

export enum AttestationStatus {
  Valid = "Valid",
  Expired = "Expired",
  Revoked = "Revoked",
  Pending = "Pending",
}

export enum AuditAction {
  Created = "Created",
  Revoked = "Revoked",
  Renewed = "Renewed",
  Updated = "Updated",
}

export enum AttestationOrigin {
  Native = "Native",
  Imported = "Imported",
  Bridged = "Bridged",
}

/** Trust tier assigned to a registered issuer. */
export enum IssuerTier {
  Basic = 0,
  Verified = 1,
  Premium = 2,
}

export interface Delegation {
  delegator: string;
  delegate: string;
  claim_type: string;
  expiration: bigint | null;
}

// ─── Structs ──────────────────────────────────────────────────────────────────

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
  revocation_reason: string | null;
  /** True when the subject has requested GDPR deletion. */
  deleted: boolean;
  /** Optional: shared bundle ID if this attestation was created as part of a bundle. */
  bundle_id: string | null;
}

export interface AuditEntry {
  action: AuditAction;
  actor: string;
  timestamp: bigint;
  details: string | null;
}

export interface AttestationVersion {
  /** Version number of this attestation */
  version: number;
  /** Attestation ID this version belongs to */
  attestation_id: string;
  /** Issuer who created this version */
  issuer: string;
  /** Subject of the attestation */
  subject: string;
  /** Claim type of the attestation */
  claim_type: string;
  /** Timestamp when this version was created */
  timestamp: bigint;
  /** Expiration timestamp, if any */
  expiration: bigint | null;
  /** Metadata attached to this version, if any */
  metadata: string | null;
  /** Optional: shared bundle ID if created as part of a bundle */
  bundle_id: string | null;
}

export interface CreateAttestationValidFromParams {
  issuer: string;
  subject: string;
  claim_type: string;
  timestamp: bigint;
  expiration: bigint | null;
  valid_from: bigint;
  metadata: string | null;
  tags: string[] | null;
  bundle_id: string | null;
}

export interface CreateAttestationVersionedParams {
  issuer: string;
  subject: string;
  claim_type: string;
  timestamp: bigint;
  expiration: bigint | null;
  metadata: string | null;
  tags: string[] | null;
  bundle_id: string | null;
}

export interface CreateAttestationJurisdictionParams {
  issuer: string;
  subject: string;
  claim_type: string;
  timestamp: bigint;
  expiration: bigint | null;
  /** ISO 3166-1 alpha-2 country code (validated client-side) */
  jurisdiction: string;
  metadata: string | null;
  tags: string[] | null;
  bundle_id: string | null;
}

export interface AttestationBundle {
  /** Unique bundle identifier */
  id: string;
  /** Issuer who created the bundle */
  issuer: string;
  /** Subject to whom all attestations were issued */
  subject: string;
  /** List of claim types in the bundle (fixed order) */
  claim_types: string[];
  /** Timestamp when the bundle was created */
  timestamp: bigint;
  /** IDs of all attestations in this bundle */
  attestation_ids: string[];
  /** Whether all attestations in the bundle are still valid */
  all_valid: boolean;
}

export interface ClaimTypeInfo {
  claim_type: string;
  description: string;
}

export interface ContractConfig {
  ttl_config: TtlConfig;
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

export interface Endorsement {
  attestation_id: string;
  endorser: string;
  timestamp: bigint;
}

export interface ExpirationHook {
  callback_contract: string;
  notify_days_before: number;
}

export interface FeeConfig {
  attestation_fee: bigint;
  fee_collector: string;
  fee_token: string | null;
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

export interface IssuerMetadata {
  name: string;
  url: string;
  description: string;
}

export interface IssuerStats {
  total_issued: bigint;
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

/** Status of an attestation request. */
export enum RequestStatus {
  Pending = "Pending",
  Fulfilled = "Fulfilled",
  Rejected = "Rejected",
  Cancelled = "Cancelled",
  Expired = "Expired",
}

/** A pull-based attestation request submitted by a subject to a registered issuer. */
export interface AttestationRequest {
  id: string;
  subject: string;
  issuer: string;
  claim_type: string;
  timestamp: bigint;
  expires_at: bigint;
  status: RequestStatus;
  rejection_reason: string | null;
  /** Optional SHA-256 hash of supporting documents (64 hex chars). */
  evidence_hash: string | null;
}

export interface TtlConfig {
  ttl_days: number;
}

/** Revocation list format selector */
export enum RevocationListFormat {
  /** Simple list of revoked attestation IDs */
  SimpleList = 0,
  /** Compact bitstring encoding (Status List 2021 compatible) */
  Bitstring = 1,
}

/** Revocation list export response */
export interface RevocationList {
  /** The issuer that created this revocation list */
  issuer: string;
  /** The claim type these revocations apply to (null = all claim types) */
  claim_type: string | null;
  /** Unix timestamp when this list was generated */
  generated_at: bigint;
  /** List of revoked attestation IDs */
  revoked_attestation_ids: string[];
  /** Optional: bitstring encoding for compact representation */
  bitstring: Uint8Array | null;
  /** Total count of attestations (valid + revoked) at the time of export */
  total_attestation_count: bigint;
  /** Count of revoked attestations in this list */
  revoked_count: bigint;
}

// ─── Errors ───────────────────────────────────────────────────────────────────

// Error code table is generated from src/errors.rs — do not hand-edit.
// Run `node scripts/generate-error-codes.mjs` (or `make generate`) to regenerate.
export { ERROR_CODES as CONTRACT_ERRORS } from "./generated/error-codes";

export enum ContractErrorCode {
  AlreadyInitialized = 1,
  NotInitialized = 2,
  Unauthorized = 3,
  NotFound = 4,
  DuplicateAttestation = 5,
  AlreadyRevoked = 6,
  Expired = 7,
  InvalidValidFrom = 8,
  InvalidExpiration = 9,
  MetadataTooLong = 10,
  InvalidTimestamp = 11,
  InvalidFee = 12,
  FeeTokenRequired = 13,
  TooManyTags = 14,
  TagTooLong = 15,
  InvalidThreshold = 16,
  NotRequiredSigner = 17,
  AlreadySigned = 18,
  ProposalFinalized = 19,
  ProposalExpired = 20,
  ReasonTooLong = 21,
  CannotEndorseOwn = 22,
  AlreadyEndorsed = 23,
  ContractPaused = 24,
  SubjectNotWhitelisted = 25,
  InvalidClaimType = 26,
  InvalidJurisdiction = 27,
  RateLimited = 28,
  LimitExceeded = 29,
  ProposalCancelled = 30,
  InvalidSourceReference = 44,
}

// ─── XDR helpers ──────────────────────────────────────────────────────────────

/** Decode a contract error code from an XDR ScVal. */
export function decodeContractError(
  scVal: xdr.ScVal,
): ContractErrorCode | undefined {
  if (scVal.switch() === xdr.ScValType.scvError()) {
    const err = scVal.error();
    if (err.switch() === xdr.ScErrorType.sceContract()) {
      return err.code() as ContractErrorCode;
    }
  }
  return undefined;
}
