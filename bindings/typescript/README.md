# TrustLink TypeScript Bindings

TypeScript client bindings for the TrustLink Soroban smart contract on Stellar.
# TrustLink TypeScript Bindings (`@trustlink/contract`)

> **Not sure which TypeScript package to use?**
> See [docs/integration-guide.md — Which TypeScript package do I need?](../../docs/integration-guide.md#which-typescript-package-do-i-need) for a side-by-side comparison.
>
> **TL;DR** — most application developers should use [`@trustlink/sdk`](../../sdk/typescript/README.md) instead.

Low-level TypeScript bindings for the TrustLink Soroban smart contract.

This package exposes **`TrustLinkClient`** — a thin, typed wrapper that maps
directly to every contract entry point. It handles transaction building and
simulation but leaves signing and submission to you, making it suitable for
both browser wallets and server-side signers.

> **New to TrustLink?** If you just want to query attestations or verify claims,
> consider [`@trustlink/sdk`](../../sdk/typescript/README.md) instead — it adds
> automatic retry/circuit-breaker, pagination helpers, and a higher-level API
> on top of these bindings.
>
> See [Choosing a Package](#choosing-a-package) below for a side-by-side
> comparison.

---

## Installation

```bash
npm install @trustlink/typescript-bindings
```

## Usage

```typescript
import { TrustLinkClient, CouncilOperation } from '@trustlink/typescript-bindings';
import { SorobanRpc } from 'soroban-client';

// Initialize the client
const server = new SorobanRpc.Server('https://soroban-testnet.stellar.org');
const contractId = 'CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABSC4';
const client = new TrustLinkClient(contractId, server);
```

## Features

### Template Management (Issue #1890)

Create and manage attestation templates with reusable claim types:

```typescript
// Create a template
await client.createTemplate(issuer, 'KYC_PASSED', {
  templateId: 'KYC_PASSED',
  issuer: issuerAddress,
  claimType: 'KYC_PASSED',
  metadata: { level: 'standard' },
  createdAt: Date.now(),
});

// Get a template
const template = await client.getTemplate(issuer, 'KYC_PASSED');

// List templates
const templates = await client.listTemplates(issuer, 0, 50);

// Create attestation from template
const attestationId = await client.createAttestationFromTemplate(
  issuer,
  'KYC_PASSED',
  subject,
  undefined, // expirationOverride
  undefined  // metadataOverride
);

// Update template
await client.updateTemplate(issuer, 'KYC_PASSED', updatedTemplate);
```

**Validation:** Template IDs must be:
- Non-empty
- Alphanumeric with underscores only
- 64 characters or less

### Dispute Workflow (Issue #1891)

Allow subjects to dispute attestations and issuers/admins to resolve disputes:

```typescript
// Subject disputes an attestation
await client.disputeAttestation(
  subject,
  attestationId,
  'This information is incorrect'
);

// Issuer/admin resolves the dispute
await client.resolveDispute(
  resolver,
  attestationId,
  'Attestation corrected' // optional note
);
```

**Validation:**
- Dispute reason must be 500 characters or less
- Validated client-side before submission

### Admin-Council Proposal Methods (Issue #1892)

Manage governance proposals through the council timelock mechanism:

```typescript
// Create a proposal
const proposalId = await client.createCouncilProposal(
  proposer,
  CouncilOperation.UpdateTimelockDelay
);

// Approve the proposal
await client.approveCouncilProposal(approver, proposalId);

// Execute the proposal after timelock
await client.executeCouncilAction(executor, proposalId);

// Query proposal details
const proposal = await client.getCouncilProposal(proposalId);

// Get current timelock delay
const delay = await client.getCouncilTimelockDelay();

// Set timelock delay (admin only)
await client.setCouncilTimelockDelay(admin, 86400); // 24 hours
```

**Supported Operations:**
- `CouncilOperation.UpdateTimelockDelay`
- `CouncilOperation.TransferAdmin`
- `CouncilOperation.RevokeIssuer`
- `CouncilOperation.RegisterIssuer`

### Two-Step Admin Transfer (Issue #1893)

Safer admin transfer process with confirmation from the new admin:

```typescript
// Step 1: Current admin proposes transfer
await client.proposeAdminTransfer(currentAdmin, newAdmin);

// Step 2: New admin accepts transfer
await client.acceptAdminTransfer(newAdmin);

// (Optional) Cancel pending transfer
await client.cancelAdminTransfer(currentAdmin);

// Check pending transfer
const pending = await client.getPendingAdminTransfer();
```

**Deprecation Notice:**
The `transferAdmin()` method is deprecated in favor of the safer two-step flow:
- `proposeAdminTransfer()` → `acceptAdminTransfer()`

## Testing

```bash
# Run all tests
npm test

# Run with coverage
npm test -- --coverage
```

## Building

```bash
# Build TypeScript to JavaScript
npm run build

# Output goes to ./dist/
```

## Type Safety

This library is fully typed with TypeScript. All methods include:
- Full JSDoc documentation
- Type-safe parameter and return types
- IDE autocompletion support

## Error Handling

All contract invocations may throw errors. Example error types:
- `Error` for validation failures
- `SorobanRpc.Error` for contract execution failures

```typescript
try {
  await client.createTemplate(issuer, 'INVALID!', template);
} catch (error) {
  if (error instanceof Error) {
    console.error('Validation error:', error.message);
  }
}
```

## Methods Summary

#### Template Management
- `createTemplate(issuer, templateId, template)` - Create a new template
- `updateTemplate(issuer, templateId, template)` - Update existing template
- `getTemplate(issuer, templateId)` - Retrieve a specific template
- `listTemplates(issuer, start?, limit?)` - List issuer's templates with pagination
- `createAttestationFromTemplate(issuer, templateId, subject, expirationOverride?, metadataOverride?)` - Create attestation from template

#### Dispute Workflow
- `disputeAttestation(subject, attestationId, reason)` - Dispute an attestation
- `resolveDispute(resolver, attestationId, note?)` - Resolve a dispute

#### Council Operations
- `createCouncilProposal(proposer, operation)` - Create a governance proposal
- `approveCouncilProposal(approver, proposalId)` - Approve a proposal
- `executeCouncilAction(executor, proposalId)` - Execute an approved proposal
- `getCouncilProposal(proposalId)` - Get proposal details
- `getCouncilTimelockDelay()` - Get current timelock delay
- `setCouncilTimelockDelay(admin, seconds)` - Set new timelock delay

#### Two-Step Admin Transfer
- `proposeAdminTransfer(currentAdmin, newAdmin)` - Propose admin transfer
- `acceptAdminTransfer(newAdmin)` - Accept pending transfer
- `cancelAdminTransfer(currentAdmin)` - Cancel pending transfer
- `getPendingAdminTransfer()` - Get pending transfer details
- ~~`transferAdmin(currentAdmin, newAdmin)`~~ - **Deprecated**, use two-step flow
npm install @trustlink/bindings
```

Or link the local package during development:

```bash
npm install ../bindings/typescript
```

**Peer dependency:** `@stellar/stellar-sdk` ≥ 12.0.0

---

## Quick Start

```typescript
import { TrustLinkClient } from "@trustlink/bindings";
import { Keypair } from "@stellar/stellar-sdk";

const client = new TrustLinkClient({
  contractId: "CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCN8",
  rpcUrl: "https://soroban-testnet.stellar.org",
  // networkPassphrase defaults to Testnet
});

// ── Read: check whether a wallet has a valid KYC attestation ─────────────────
const hasKyc = await client.hasValidClaim(
  "GBRPYHIL2CI3WHZDTOOQFC6EB4CGQOFSNHERX3UNFOK2MAGNTQEFUPROTOCOL",
  "KYC_PASSED"
);
console.log("User has valid KYC:", hasKyc);

// ── Write: create an attestation (requires a signer Keypair) ─────────────────
const issuer = Keypair.fromSecret("S...");
const attestationId = await client.createAttestation(
  issuer,                         // Keypair that signs the transaction
  "GBRPYHIL...",                  // subject address
  "KYC_PASSED",                   // claim type
  undefined,                      // optional expiration (Unix timestamp as bigint)
  JSON.stringify({ level: "full" }) // optional metadata
);
console.log("Created attestation:", attestationId);
```

---

## Constructor

```typescript
new TrustLinkClient(options: TrustLinkClientOptions)
```

| Option               | Type     | Required | Description                                              |
|----------------------|----------|----------|----------------------------------------------------------|
| `contractId`         | `string` | Yes      | Deployed contract address (`C…`)                        |
| `rpcUrl`             | `string` | Yes      | Stellar Soroban RPC endpoint                            |
| `networkPassphrase`  | `string` | No       | Network passphrase. Defaults to `Networks.TESTNET`      |

---

## API Reference

All method names are **camelCase** and arguments are positional (not object
options). Return types are inferred from the contract ABI — see
[Types](#types) for the full list.

### Claim Verification (read-only)

```typescript
// Returns true if the subject holds at least one valid attestation of this
// claim type from any registered issuer.
await client.hasValidClaim(subject: string, claimType: string): Promise<boolean>

// Batch variant: one boolean per subject, in the same order as `subjects`.
await client.hasValidClaimBatch(
  subjects: string[],
  claimType: string
): Promise<boolean[]>

// Returns true only when the attestation was issued by the specific issuer.
await client.hasValidClaimFromIssuer(
  subject: string,
  claimType: string,
  issuer: string
): Promise<boolean>

// OR-logic: true if the subject holds ANY of the listed claim types.
await client.hasAnyClaim(subject: string, claimTypes: string[]): Promise<boolean>

// AND-logic: true only if the subject holds ALL of the listed claim types.
await client.hasAllClaims(subject: string, claimTypes: string[]): Promise<boolean>

// True if the subject holds a valid claim from an issuer at or above minTier.
await client.hasValidClaimFromTier(
  subject: string,
  claimType: string,
  minTier: IssuerTier
): Promise<boolean>
```

Example:

```typescript
const isVerified = await client.hasValidClaim(
  "GBRPYHIL2CI3WHZDTOOQFC6EB4CGQOFSNHERX3UNFOK2MAGNTQEFUPROTOCOL",
  "KYC_PASSED"
);

const passesAll = await client.hasAllClaims(
  "GBRPYHIL...",
  ["KYC_PASSED", "AML_CLEARED"]
);
```

### Attestation Queries (read-only)

```typescript
// Fetch a single attestation record by ID.
await client.getAttestation(attestationId: string): Promise<Attestation>

// Live status: "Valid" | "Expired" | "Revoked" | "Pending"
await client.getAttestationStatus(attestationId: string): Promise<AttestationStatus>

// Most recent valid attestation for subject + claim type.
await client.getAttestationByType(subject: string, claimType: string): Promise<Attestation>

// Paginated list of attestation IDs for a subject.
await client.getSubjectAttestations(subject: string, start: number, limit: number): Promise<string[]>

// Paginated list of attestation IDs created by an issuer.
await client.getIssuerAttestations(issuer: string, start: number, limit: number): Promise<string[]>

// Distinct claim types for which the subject holds a valid attestation.
await client.getValidClaims(subject: string): Promise<string[]>

// Full append-only audit trail for an attestation.
await client.getAuditLog(attestationId: string): Promise<AuditEntry[]>

// All attestations carrying a specific tag for a subject.
await client.getAttestationsByTag(subject: string, tag: string): Promise<string[]>
```

Example:

```typescript
const attestation = await client.getAttestation("att_abc123...");
console.log(attestation.claim_type, attestation.revoked, attestation.expiration);

const page = await client.getSubjectAttestations("GBRPYHIL...", 0, 10);
for (const id of page) {
  const status = await client.getAttestationStatus(id);
  console.log(id, status);
}
```

### Write Operations

Write methods require a `Keypair` signer and return the **transaction hash**
on success.

```typescript
// Create a new attestation. Returns the attestation ID.
await client.createAttestation(
  issuer: Keypair,
  subject: string,
  claimType: string,
  expiration?: bigint,   // Unix timestamp; omit or pass undefined for no expiry
  metadata?: string,     // arbitrary JSON/string; max 256 bytes
  tags?: string[]        // optional searchable tags
): Promise<string>

// Create a time-locked attestation that only becomes valid at validFrom.
await client.createAttestationValidFrom(
  issuer: Keypair,
  subject: string,
  claimType: string,
  validFrom: bigint,     // Unix timestamp when the attestation becomes valid
  expiration?: bigint,   // Unix timestamp; omit or pass undefined for no expiry
  metadata?: string,
  tags?: string[]
): Promise<string>

// Create a versioned attestation (tracks a schema/version identifier).
await client.createAttestationVersioned(
  issuer: Keypair,
  subject: string,
  claimType: string,
  version: number,
  expiration?: bigint,
  metadata?: string,
  tags?: string[]
): Promise<string>

// Create a jurisdiction-scoped attestation. The jurisdiction must be a valid
// ISO 3166-1 alpha-2 code (e.g. "US", "GB"); validated client-side before
// submission — invalid codes throw InvalidJurisdictionError.
await client.createAttestationJurisdiction(
  issuer: Keypair,
  subject: string,
  claimType: string,
  jurisdiction: string,  // ISO 3166-1 alpha-2 country code
  expiration?: bigint,
  metadata?: string,
  tags?: string[]
): Promise<string>

// Revoke an existing attestation.
await client.revokeAttestation(
  issuer: Keypair,
  attestationId: string,
  reason?: string        // optional human-readable reason; max 128 chars
): Promise<string>

// Renew (extend or clear) an expiration.
await client.renewAttestation(
  issuer: Keypair,
  attestationId: string,
  newExpiration?: bigint // pass undefined to remove the expiry
): Promise<string>

// Batch-create attestations for multiple subjects at once.
await client.createAttestationsBatch(
  issuer: Keypair,
  subjects: string[],
  claimType: string,
  expiration?: bigint
): Promise<string[]>    // returns IDs in subject order

// Batch-revoke multiple attestations atomically.
await client.revokeAttestationsBatch(
  issuer: Keypair,
  attestationIds: string[],
  reason?: string
): Promise<number>      // returns count revoked

// Import a historical attestation (admin only).
await client.importAttestation(
  admin: Keypair,
  issuer: string,
  subject: string,
  claimType: string,
  timestamp: bigint,
  expiration?: bigint
): Promise<string>

// Bridge an attestation from another chain.
await client.bridgeAttestation(
  bridge: Keypair,
  subject: string,
  claimType: string,
  sourceChain: string,
  sourceTx: string
): Promise<string>
```

### Pull-Based Attestation Requests

TrustLink supports a **pull-based request flow** where subjects主动向发行者请求证明，而不是等待发行者主动创建。这种模式在以下场景特别有用：

- Subject 希望主动请求 KYC/AML 证明
- 发行者需要先审查请求再决定是否签发
- 需要对请求进行工作流控制（批准/拒绝）

#### Request Lifecycle

```
Subject                  Issuer                   Contract
  │                         │                        │
  │──requestAttestation──▶│                         │
  │   (creates Pending)    │                         │  
  │                         │                         │
  │                         │◀─getPendingRequests──│
  │                         │   (issuer views queue) │
  │                         │                        │
  │                         │◀─getAttestationRequest│
  │                         │   (view single request)│
  │                         │                        │
  │                         │◀─getRequestsBySubject │
  │                         │   (subject's history)  │
  │                         │                        │
  │                         │                         │
  │◀──fulfillRequest───│   (creates attestation)   │
  │   (attestation ID)   │                         │
  │                         │                         │
  │◀──rejectRequest───│    (rejects with reason)   │
  │                         │                         │
  │──cancelRequest───▶│     (subject cancels)      │
```

#### Request Methods

```typescript
// Subject: Submit a new attestation request to an issuer
await client.requestAttestation(
  subject: Keypair,
  issuer: string,
  claimType: string,
  evidenceHash?: string     // Optional SHA-256 hash of supporting docs (64 hex chars)
): Promise<string>           // Returns request ID

// Issuer: Fulfill a pending request (creates attestation)
await client.fulfillRequest(
  issuer: Keypair,
  requestId: string,
  expiration?: bigint        // Optional expiration timestamp
): Promise<string>           // Returns the created attestation ID

// Issuer: Reject a pending request
await client.rejectRequest(
  issuer: Keypair,
  requestId: string,
  reason?: string            // Optional rejection reason
): Promise<string>

// Subject: Cancel a pending request
await client.cancelRequest(
  subject: Keypair,
  requestId: string
): Promise<string>

// Issuer: Clean up expired requests from the pending queue
await client.cleanupExpiredRequests(issuer: Keypair): Promise<string>
```

#### Query Methods

```typescript
// Get a single request by ID
await client.getAttestationRequest(requestId: string): Promise<AttestationRequest>

// Get pending requests for an issuer (paginated)
await client.getPendingRequests(
  issuer: string,
  start: number,
  limit: number
): Promise<AttestationRequest[]>

// Get all requests by a subject (paginated, newest first)
await client.getRequestsBySubject(
  subject: string,
  start: number,
  limit: number
): Promise<AttestationRequest[]>
```

#### Request Status

A request can have one of the following statuses:

- `Pending` - Request is waiting for issuer action
- `Fulfilled` - Issuer created an attestation (request linked in audit log)
- `Rejected` - Issuer rejected the request with a reason
- `Cancelled` - Subject cancelled the request
- `Expired` - Request TTL (7 days) has passed without action

#### Example

```typescript
const subject = Keypair.fromSecret("S...");

// 1. Subject requests KYC attestation
const requestId = await client.requestAttestation(
  subject,
  "GAQ...",  // issuer address
  "KYC_PASSED",
  "abc123..." // optional evidence hash
);
console.log("Request ID:", requestId);

// Later, issuer checks pending requests
const pending = await client.getPendingRequests("GAQ...", 0, 10);
console.log(pending.length, "pending requests");

// Issuer fulfills the request
const issuer = Keypair.fromSecret("S...");
const attestationId = await client.fulfillRequest(
  issuer,
  requestId,
  BigInt(Math.floor(Date.now() / 1000) + 365 * 24 * 60 * 60) // 1 year
);
console.log("Attestation created:", attestationId);
```

### Whitelist Mode

Issuers can enable whitelist mode to restrict attestations to pre-approved subjects only.

```typescript
// Issuer: Add a subject to the whitelist
await client.addToWhitelist(issuer: Keypair, subject: string): Promise<string>

// Issuer: Bulk add subjects to the whitelist (max 50)
await client.bulkAddToWhitelist(issuer: Keypair, subjects: string[]): Promise<string>

// Issuer: Remove a subject from the whitelist
await client.removeFromWhitelist(issuer: Keypair, subject: string): Promise<string>

// Check if a subject is whitelisted with an issuer
await client.isWhitelisted(issuer: string, subject: string): Promise<boolean>

// Check if an issuer has whitelist mode enabled
await client.isWhitelistEnabled(issuer: string): Promise<boolean>

// Issuer: Enable or disable whitelist mode
await client.setWhitelistEnabled(issuer: Keypair, enabled: boolean): Promise<string>
```

### Admin Dashboard Settings

```typescript
// Get the chunk size for batch operations
await client.getChunkSize(): Promise<number>

// Get the maximum attestations per subject (null = unlimited)
await client.getMaxAttestationsPerSubject(): Promise<number | null>

// Get whether metadata hash only mode is enabled
await client.getMetadataHashOnly(): Promise<boolean>
```

Example:

```typescript
import { Keypair } from "@stellar/stellar-sdk";

const issuer = Keypair.fromSecret("SXXXXXXXX...");

// Create an attestation that expires in one year
const oneYearFromNow = BigInt(Math.floor(Date.now() / 1000) + 365 * 24 * 60 * 60);
const id = await client.createAttestation(
  issuer,
  "GBRPYHIL2CI3...",
  "KYC_PASSED",
  oneYearFromNow,
  JSON.stringify({ provider: "acme-kyc", level: "enhanced" })
);
console.log("Attestation ID:", id);

// Revoke with a reason
await client.revokeAttestation(issuer, id, "Customer account closed");
```

### Specialized Attestation Variants

In addition to the plain `createAttestation`, the bindings expose wrappers for
three contract variants:

#### Time-locked attestations (`createAttestationValidFrom`)

The attestation is created immediately but only counts as valid once the
`validFrom` timestamp is reached (status `"Pending"` until then).

```typescript
const validFrom = BigInt(Math.floor(Date.now() / 1000) + 24 * 60 * 60); // tomorrow
const id = await client.createAttestationValidFrom(
  issuer,
  "GBRPYHIL2CI3...",
  "KYC_PASSED",
  validFrom,
  oneYearFromNow,
  JSON.stringify({ provider: "acme-kyc" })
);
console.log("Time-locked attestation:", id);
```

#### Versioned attestations (`createAttestationVersioned`)

Records a version number alongside the attestation, useful when claim schemas
or metadata formats evolve over time.

```typescript
const id = await client.createAttestationVersioned(
  issuer,
  "GBRPYHIL2CI3...",
  "KYC_PASSED",
  2, // schema version
  oneYearFromNow,
  JSON.stringify({ provider: "acme-kyc", schema: "v2" })
);
console.log("Versioned attestation:", id);
```

#### Jurisdiction-scoped attestations (`createAttestationJurisdiction`)

Scopes the attestation to a country. The `jurisdiction` argument must be a
valid **ISO 3166-1 alpha-2** code (two uppercase letters, e.g. `"US"`, `"GB"`,
`"DE"`). Validation happens **client-side** before any transaction is built;
an invalid code throws `InvalidJurisdictionError` without touching the network.

```typescript
import { InvalidJurisdictionError } from "@trustlink/bindings";

try {
  const id = await client.createAttestationJurisdiction(
    issuer,
    "GBRPYHIL2CI3...",
    "KYC_PASSED",
    "US", // ISO 3166-1 alpha-2
    oneYearFromNow
  );
  console.log("Jurisdiction attestation:", id);
} catch (err) {
  if (err instanceof InvalidJurisdictionError) {
    console.error("Bad country code:", err.message);
  } else {
    throw err;
  }
}
```

### Admin Operations

```typescript
await client.initialize(admin: Keypair, ttlDays?: number): Promise<string>
await client.transferAdmin(currentAdmin: Keypair, newAdmin: string): Promise<string>
await client.registerIssuer(admin: Keypair, issuer: string): Promise<string>
await client.removeIssuer(admin: Keypair, issuer: string): Promise<string>
await client.registerBridge(admin: Keypair, bridgeContract: string): Promise<string>
await client.registerClaimType(admin: Keypair, claimType: string, description: string): Promise<string>
await client.pause(admin: Keypair): Promise<string>
await client.unpause(admin: Keypair): Promise<string>
await client.setFee(admin: Keypair, fee: bigint, collector: string, feeToken?: string): Promise<string>
```

### Multi-Sig Proposals

```typescript
// Propose a multi-sig attestation; proposer auto-signs. Returns proposal ID.
await client.proposeAttestation(
  proposer: Keypair,
  subject: string,
  claimType: string,
  requiredSigners: string[],
  threshold: number
): Promise<string>

// Co-sign an open proposal.
await client.cosignAttestation(issuer: Keypair, proposalId: string): Promise<string>

// Cancel an unfinalized proposal (proposer only).
await client.cancelMultisigProposal(proposer: Keypair, proposalId: string): Promise<string>

// Inspect a proposal.
await client.getMultisigProposal(proposalId: string): Promise<MultiSigProposal>
```

### Issuer & Registry Queries

```typescript
await client.isIssuer(address: string): Promise<boolean>
await client.isBridge(address: string): Promise<boolean>
await client.getAdmin(): Promise<string>
await client.getVersion(): Promise<string>
await client.getConfig(): Promise<ContractConfig>
await client.getFeeConfig(): Promise<FeeConfig>
await client.getGlobalStats(): Promise<GlobalStats>
await client.isPaused(): Promise<boolean>
await client.getIssuerStats(issuer: string): Promise<IssuerStats>
await client.getIssuerMetadata(issuer: string): Promise<IssuerMetadata | null>
await client.getClaimTypeDescription(claimType: string): Promise<string | null>
await client.listClaimTypes(start: number, limit: number): Promise<string[]>
```

### Endorsements

```typescript
await client.endorseAttestation(endorser: Keypair, attestationId: string): Promise<string>
await client.getEndorsements(attestationId: string): Promise<Endorsement[]>
await client.getEndorsementCount(attestationId: string): Promise<number>
```

---

## Types

All contract types are exported from the package root:

```typescript
import type {
  Attestation,
  AttestationStatus,
  AuditEntry,
  ClaimTypeInfo,
  ContractConfig,
  ContractMetadata,
  Delegation,
  Endorsement,
  FeeConfig,
  GlobalStats,
  HealthStatus,
  IssuerMetadata,
  IssuerStats,
  IssuerTier,
  MultiSigProposal,
  TtlConfig,
} from "@trustlink/bindings";

import { TrustLinkClient } from "@trustlink/bindings";
```

Key type shapes:

```typescript
interface Attestation {
  id: string;
  issuer: string;
  subject: string;
  claim_type: string;
  timestamp: bigint;
  expiration: bigint | null;
  revoked: boolean;
  metadata: string | null;
  imported: boolean;
  bridged: boolean;
  source_chain: string | null;
  source_tx: string | null;
}

type AttestationStatus = "Valid" | "Expired" | "Revoked" | "Pending";

interface MultiSigProposal {
  id: string;
  subject: string;
  claim_type: string;
  proposer: string;
  signers: string[];
  threshold: number;
  finalized: boolean;
  expires_at: bigint;
}
```

---

## Error Handling

Every contract error is translated to an `Error` with a descriptive message:

```typescript
try {
  const att = await client.getAttestation("nonexistent-id");
} catch (err) {
  // err.message will be "NotFound" or "ContractError(4)" if unmapped
  console.error(err.message);
}
```

Contract error codes and their names are also exported:

```typescript
import { CONTRACT_ERRORS } from "@trustlink/bindings";
// CONTRACT_ERRORS[4] === "NotFound"
```

Client-side validation errors are also exported as dedicated error classes:

```typescript
import { InvalidJurisdictionError } from "@trustlink/bindings";
// Thrown by createAttestationJurisdiction when the jurisdiction is not a
// valid ISO 3166-1 alpha-2 code.
```

---

## Choosing a Package

| | `@trustlink/bindings` | `@trustlink/sdk` |
|---|---|---|
| **npm package** | `@trustlink/bindings` | `@trustlink/sdk` |
| **Class name** | `TrustLinkClient` | `TrustLinkClient` |
| **Purpose** | Thin contract wrapper; every entry point, no extra logic | Full-featured client for app developers |
| **Retry / backoff** | ✗ | ✓ (exponential backoff on reads) |
| **Circuit breaker** | ✗ | ✓ |
| **Pagination helpers** | ✗ | ✓ `iterateSubjectAttestations` / `iterateIssuerAttestations` |
| **Write operations** | ✓ (requires `Keypair`) | Simulation-only (returns raw tx for external signing) |
| **Best for** | Server-side signers, scripts, contract testing | Read-heavy frontends, dApp integrations |

**Rule of thumb:**
- Building a **frontend / dApp** that mainly reads data → use `@trustlink/sdk`.
- Building a **backend service** that creates or revokes attestations → use
  `@trustlink/bindings` (or use the SDK and call `invoke` directly for writes).
- Unsure? Start with `@trustlink/sdk`; drop down to `@trustlink/bindings` if
  you need direct control over signing or access to an entry point not yet
  surfaced by the SDK.

See [docs/integration-guide.md](../../docs/integration-guide.md) for a full
walkthrough of both packages.

---

## Regenerating Bindings

Bindings are generated from the contract ABI. After changing `src/lib.rs`, run:

```bash
make bindings
# or directly:
stellar contract bindings typescript \
  --output-dir bindings/typescript/src \
  --wasm target/wasm32-unknown-unknown/release/trustlink.wasm
```

Always commit updated bindings alongside contract changes.

---

## Development

```bash
npm install
npm run build
npm test
```

---

## License

MIT
