# @trustlink/sdk

> **Not sure which TypeScript package to use?**
> See [docs/integration-guide.md — Which TypeScript package do I need?](../../docs/integration-guide.md#which-typescript-package-do-i-need) for a side-by-side comparison.

TypeScript SDK for the [TrustLink](https://github.com/afurious/TrustLink) on-chain attestation contract on Stellar.

[![npm version](https://badge.fury.io/js/@trustlink%2Fsdk.svg)](https://badge.fury.io/js/@trustlink%2Fsdk)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

## Installation

```bash
npm install @trustlink/sdk
```

## Quick start

```ts
import { TrustLinkClient } from "@trustlink/sdk";

const client = new TrustLinkClient({
  rpcUrl: "https://soroban-testnet.stellar.org",
  contractId: "C...",
});
```

## API reference

### Attestation range queries

#### `getAttestationsInRange(start, end)`

Returns all attestations whose `timestamp` falls within the closed interval
`[start, end]` (Unix seconds).

```ts
const attestations = await client.getAttestationsInRange(
  1_700_000_000,
  1_710_000_000
);
```

Maps to the contract's `get_attestations_in_range(start, end)` entry point.

#### `getAttestationsInRangeAfter(cursor, limit)`

Cursor-based pagination — returns up to `limit` attestations created **after**
the attestation identified by `cursor`. Use the last returned ID as the next
`cursor` to page through large result sets without re-fetching.

```ts
let cursor = "";
const pageSize = 20;

while (true) {
  const page = await client.getAttestationsInRangeAfter(cursor, pageSize);
  if (page.length === 0) break;
  // process page…
  cursor = page[page.length - 1].id;
}
```

Maps to the contract's `get_attestations_in_range_after(cursor, limit)` entry
point.

### Admin / council

#### `getCouncil()`

Returns the current admin-council configuration (members list, threshold,
creation timestamp).

```ts
const council = await client.getCouncil();
console.log(council.members, council.threshold);
```

#### `getCouncilProposal(proposalId)`

Returns a single council proposal including approvals and execution status.

```ts
const proposal = await client.getCouncilProposal("abc123");
console.log(proposal.action, proposal.approvals);
```

### Storage limits

#### `getLimits()`

Returns the `StorageLimits` configuration enforced by the contract.

```ts
const limits = await client.getLimits();
console.log(limits.max_attestations_per_subject);
```

```ts
interface StorageLimits {
  max_attestations_per_subject: number;
  max_attestations_per_issuer: number;
  max_tags_per_attestation: number;
  max_tag_length: number;
  max_metadata_length: number;
}
```

### Other methods

| Method | Description |
|--------|-------------|
| `getAttestation(id)` | Fetch a single attestation |
| `getAttestationStatus(id)` | Fetch live `AttestationStatus` |
| `hasValidClaimBatch(subjects, claimType)` | Batch validity check; returns `boolean[]` aligned with `subjects` |
| `getSubjectAttestations(subject)` | All attestation IDs for a subject |
| `getIssuerAttestations(issuer)` | All attestation IDs from an issuer |
| `getMultisigProposal(id)` | Fetch a multi-sig proposal |
| `getAdmin()` | Contract admin address |
| `getFeeConfig()` | Fee configuration |
| `getIssuerMetadata(issuer)` | Issuer name / URL / description |
| `getContractMetadata()` | Contract name / version / description |
| `getVersion()` | Contract version string |

## Types

All TypeScript types are exported from the package root:

```ts
import type {
  Attestation,
  AttestationStatus,
  Council,
  CouncilProposal,
  StorageLimits,
  MultiSigProposal,
  FeeConfig,
} from "@trustlink/sdk";
```
npm install @trustlink/sdk @stellar/stellar-sdk
```

The package is published to npm as [`@trustlink/sdk`](https://www.npmjs.com/package/@trustlink/sdk) with npm provenance attestation enabled.

**Requirements:**
- Node.js 16.0.0 or higher
- @stellar/stellar-sdk 12.0.0 or higher

## Quick Start

```typescript
import { TrustLinkClient } from "@trustlink/sdk";

const client = new TrustLinkClient({
  contractId: "CXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX",
  network: "testnet",
});

// Check if a wallet has a valid KYC attestation
const hasKyc = await client.hasValidClaim(
  "GABC...USER_ADDRESS",
  "KYC_PASSED"
);

if (hasKyc) {
  console.log("User is KYC verified");
}
```

## Networks

| Value       | RPC URL                                    |
|-------------|--------------------------------------------|
| `"testnet"` | `https://soroban-testnet.stellar.org`      |
| `"mainnet"` | Stellar mainnet RPC                        |
| `"local"`   | `http://localhost:8000/soroban/rpc`        |

You can also pass a custom RPC URL:

```typescript
const client = new TrustLinkClient({
  contractId: "C...",
  network: "testnet",
  rpcUrl: "https://my-custom-rpc.example.com",
});
```

## API Reference

### Claim Verification

```typescript
// Check a single claim type
await client.hasValidClaim(subject, "KYC_PASSED");

// Check claim from a specific issuer
await client.hasValidClaimFromIssuer(subject, "KYC_PASSED", issuerAddress);

// OR-logic: returns true if subject holds any of the listed claims
await client.hasAnyClaim(subject, ["KYC_PASSED", "ACCREDITED_INVESTOR"]);

// AND-logic: returns true only if subject holds ALL listed claims
await client.hasAllClaims(subject, ["KYC_PASSED", "AML_CLEARED"]);

// Check claim from an issuer of at least a given tier
await client.hasValidClaimFromTier(subject, "KYC_PASSED", "Verified");

// Batch check: one call for many subjects
const results = await client.hasValidClaimBatch(
  ["GABC...USER_1", "GABC...USER_2", "GABC...USER_3"],
  "KYC_PASSED"
);
// results is a boolean[] aligned with the input order:
// results[0] corresponds to subjects[0], results[1] to subjects[1], …
```

#### `hasValidClaimBatch(subjects, claimType)`

Checks whether each subject in `subjects` holds a valid (non-revoked,
non-expired) attestation of `claimType`, using a single call to the contract's
`has_valid_claim_batch` entry point instead of one call per subject.

```typescript
const subjects = ["GABC...USER_1", "GABC...USER_2", "GABC...USER_3"];
const results = await client.hasValidClaimBatch(subjects, "KYC_PASSED");

subjects.forEach((subject, i) => {
  console.log(subject, results[i] ? "verified" : "not verified");
});
```

The returned `boolean[]` is aligned with the input order — `results[i]`
corresponds to `subjects[i]` — and has the same length as `subjects`. The
`subjects` array must be non-empty and contain only valid Stellar addresses;
invalid input throws before any RPC call is made.

### Attestation Queries

```typescript
// Fetch a single attestation by ID
const attestation = await client.getAttestation(attestationId);

// Get status: "Valid" | "Expired" | "Revoked" | "Pending"
const status = await client.getAttestationStatus(attestationId);

// Most recent valid attestation for a subject + claim type
const att = await client.getAttestationByType(subject, "KYC_PASSED");

// Paginated list of attestations for a subject
const page = await client.getSubjectAttestations(subject, 0, 10);

// Paginated list of attestations issued by an issuer
const issued = await client.getIssuerAttestations(issuer, 0, 10);

// All valid claim IDs for a subject
const validClaims = await client.getValidClaims(subject);

// Attestations by tag (paginated)
const tagged = await client.getAttestationsByTag(subject, "premium");          // first 20 (default)
const page2  = await client.getAttestationsByTag(subject, "premium", 20, 20); // next 20

// Attestations by jurisdiction (paginated)
const euAtts = await client.getAttestationsByJurisdiction(subject, "EU", 0, 10);

// Audit log for an attestation
const log = await client.getAuditLog(attestationId);
```

### Verifiable Credential export

Convert a TrustLink attestation into a near-conformant
[W3C Verifiable Credentials Data Model 1.1](https://www.w3.org/TR/vc-data-model/)
JSON document for off-chain wallets and verifiers:

```typescript
import { toVerifiableCredential } from "@trustlink/sdk";

const attestation = await client.getAttestation(attestationId);
const vc = toVerifiableCredential(attestation);

// vc.issuer, vc.credentialSubject, vc.expirationDate, vc.credentialStatus, …
JSON.stringify(vc, null, 2);
```

**Mapped fields**

| TrustLink | VC property |
|-----------|-------------|
| `issuer` | `issuer` |
| `subject` | `credentialSubject.id` |
| `claim_type` | `type` + `credentialSubject.claimType` |
| `timestamp` | `issuanceDate` |
| `expiration` | `expirationDate` (omitted when null) |
| `revoked` / `revocation_reason` | `credentialStatus` |

**Unsupported / non-equivalent fields** (preserved under
`credentialSubject.trustlink`, ignored by standard VC verifiers):

- `origin`, `source_chain`, `source_tx` — bridge / provenance metadata
- `tags`, `jurisdiction` — TrustLink-specific classification
- `deleted` — soft-delete (distinct from revocation)
- No cryptographic `proof` — export is unsigned; add proofs out-of-band
- Issuer is a Stellar address, not a DID
- `valid_from` is placed on `credentialSubject.validFrom` (VC 1.1 has no top-level `validFrom`)
- `credentialStatus` uses `TrustLinkRevocationStatus`, not BitstringStatusList

### Pagination Helpers

Instead of manually tracking `start` offsets, use the async generator helpers to
iterate over every attestation without writing a pagination loop:

```typescript
// Iterate all attestations for a subject
for await (const attestation of client.iterateSubjectAttestations(subject)) {
  console.log(attestation.id, attestation.claim_type);
}

// Iterate all attestations issued by an issuer
for await (const attestation of client.iterateIssuerAttestations(issuer)) {
  console.log(attestation.id, attestation.subject);
}

// Collect all into an array
const all: Attestation[] = [];
for await (const a of client.iterateSubjectAttestations(subject)) {
  all.push(a);
}
```

Both helpers accept an optional `pageSize` argument (default `20`) that controls
how many attestations are fetched per RPC call:

```typescript
for await (const a of client.iterateSubjectAttestations(subject, 50)) {
  // fetches 50 at a time
}
```

Iteration stops as soon as a page returns fewer items than `pageSize` (not only
when it returns zero). This means the generator handles mid-iteration deletions
gracefully — it will not hang waiting for a page that will never be full.

```typescript
// iterateSubjectAttestations(subject: string, pageSize?: number): AsyncGenerator<Attestation>
// iterateIssuerAttestations(issuer: string, pageSize?: number): AsyncGenerator<Attestation>
```

### Count Queries

```typescript
await client.getSubjectAttestationCount(subject); // all (incl. revoked/expired)
await client.getIssuerAttestationCount(issuer);
await client.getValidClaimCount(subject);         // non-revoked, non-expired only
```

### Issuer & Registry

```typescript
await client.isIssuer(address);
await client.getIssuerStats(issuer);       // { total_issued: bigint }
await client.getIssuerTier(issuer);        // "Basic" | "Verified" | "Premium" | null
await client.getIssuerMetadata(issuer);    // { name, url, description } | null
await client.isBridge(address);
```

### Claim Type Registry

```typescript
await client.getClaimTypeDescription("KYC_PASSED");
await client.listClaimTypes(0, 20);
```

### Delegation

```typescript
const delegation = await client.getDelegation(
  delegatorAddress,
  delegateAddress,
  "KYC_PASSED"
);
// delegation is either null or { delegator, delegate, claim_type, expiration }
```

### Multi-Sig Proposals

```typescript
const proposal = await client.getMultisigProposal(proposalId);
// proposal.signers, proposal.threshold, proposal.finalized, proposal.expires_at
```

### Endorsements

```typescript
const endorsements = await client.getEndorsements(attestationId);
const count = await client.getEndorsementCount(attestationId);
```

### Delegations

```typescript
// List all delegations granted by a delegator (paginated)
const delegations = await client.listDelegationsByDelegator(delegatorAddress, 0, 20);
// delegations[0].delegate, delegations[0].claim_types, delegations[0].expires_at
```

### Whitelist

```typescript
// Check if an issuer has whitelist mode enabled
const enabled = await client.isWhitelistEnabled(issuerAddress);

// Check if a subject is on an issuer's whitelist
const listed = await client.isWhitelisted(issuerAddress, subjectAddress);
```

### Templates

```typescript
// List attestation templates registered by an issuer (paginated)
const templates = await client.listTemplates(issuerAddress, 0, 20);
// templates[0].id, templates[0].name, templates[0].claim_type, templates[0].description
```

### Attestation Version History

Each time an attestation is amended via `amend_attestation`, the contract saves a
snapshot of its previous metadata before overwriting it. Use
`getAttestationHistory(attestationId)` to inspect the superseded versions in order
(the current metadata lives on the attestation returned by `getAttestation()` and
is not included in the history array).

```typescript
const history = await client.getAttestationHistory(attestationId);

for (const snapshot of history) {
  console.log(
    `v${snapshot.version}: metadata=${snapshot.metadata} ` +
    `(amended by ${snapshot.amended_by} at ${snapshot.amended_at})`
  );
}
```

### Confidence Score & Decay Config

```typescript
// Fetch the current confidence score (0–100), or null if unknown / deleted / not valid
const score = await client.getConfidenceScore(attestationId);

// Inspect the active decay configuration (defaults apply if not explicitly set)
const decay = await client.getDecayConfig();
// { half_life_days: 90, revocation_weight: 50 }

// Check whether an admin has explicitly stored a custom decay configuration
const isCustom = await client.isDecayConfigSet();
```

#### How decay affects the confidence score

Only currently `Valid` (non-deleted, non-revoked, non-expired) attestations receive
a score; all others return `null`.

1. **Base score (0–100)**:
   - Issuer tier: `Premium` = `90`, `Verified` = `60`, `Basic` or unset = `30`.
   - Endorsement bonus: `min(endorsement_count * 2, 10)`.
   - `base_score = tier_score + endorsement_score`.
2. **Inactivity decay** (controlled by `half_life_days`, default `90`):
   - Disabled when `half_life_days === 0` (`activity_factor_bps = 10_000`).
   - Uses a linear approximation based on whole days since the issuer's last
     issuance: `penalty_bps = min(days_inactive * 5_000 / half_life_days, 10_000)`
     and `activity_factor_bps = 10_000 - penalty_bps`.
   - After `half_life_days` of inactivity, the score is halved; after
     `2 * half_life_days`, it reaches `0`.
3. **Revocation-ratio decay** (controlled by `revocation_weight`, `0–100`, default `50`):
   - Disabled when `revocation_weight === 0` or the issuer has `0` total issued
     attestations (`reputation_factor_bps = 10_000`).
   - Otherwise: `ratio_bps = min(revocations * 10_000 / total_issued, 10_000)`,
     `penalty_bps = min(ratio_bps * revocation_weight / 100, 10_000)`, and
     `reputation_factor_bps = 10_000 - penalty_bps`.
4. **Final score**:
   - `Math.floor(Math.floor(base_score * activity_factor_bps / 10_000) * reputation_factor_bps / 10_000)`.

### Disputes

Subjects can dispute attestations raised against them. Resolved dispute records
remain on-chain as an audit trail (`status` uses numeric `DisputeStatus`
discriminants: `Open = 0`, `Upheld = 1`, `Rejected = 2`).

```typescript
import { DisputeStatus } from "@trustlink/sdk";

// Fetch the dispute record for an attestation (or null if none exists)
const dispute = await client.getDispute(attestationId);
if (dispute && dispute.status === DisputeStatus.Open) {
  console.log(`Open dispute: ${dispute.reason}`);
}

// Verify a subject holds a valid claim with no open dispute
const validUndisputed = await client.hasValidUndisputedClaim(subject, "KYC_PASSED");

// Verify a subject holds a valid undisputed claim from a specific issuer
const undisputedFromIssuer = await client.hasUndisputedClaimFrom(
  subject,
  "KYC_PASSED",
  issuerAddress
);
```

### Bundles

Bundles group multiple attestations issued atomically under a single `bundleId`.

```typescript
// Fetch bundle metadata (AttestationBundle)
const bundle = await client.getBundle(bundleId);
console.log(bundle.claim_types, bundle.attestation_ids, bundle.all_valid);

// Fetch all Attestation records belonging to a bundle
const attestations = await client.getBundleAttestations(bundleId);

// Check whether all attestations in the bundle remain valid (none revoked or deleted)
const valid = await client.isBundleValid(bundleId);

// List bundle IDs created by an issuer or issued to a subject
const issuerBundleIds = await client.getIssuerBundles(issuerAddress);
const subjectBundleIds = await client.getSubjectBundles(subjectAddress);
```

### Contract Info

```typescript
await client.getAdmin();
await client.getVersion();
await client.isPaused();
await client.healthCheck();
await client.getGlobalStats();
await client.getContractMetadata();
await client.getConfig();      // Returns ContractConfig: TTL, limits, and fee config in one call
await client.getFeeConfig();
```

`getConfig()` returns a `ContractConfig` object combining TTL settings, storage limits, and fee
configuration in a single RPC call — useful for admin dashboards that would otherwise need three
separate calls:

```typescript
const config = await client.getConfig();
// config.ttl_config.ttl_days                        — attestation TTL in days
// config.limits.max_attestations_per_issuer         — issuer storage cap
// config.limits.max_attestations_per_subject        — subject storage cap
// config.fee_config.attestation_fee                 — fee amount (0 = disabled)
// config.fee_config.fee_collector                   — collector address
// config.fee_config.fee_token                       — fee token contract address or null
```

## TypeScript Types

All contract types are exported from the package:

```typescript
import type {
  Attestation,
  AttestationBundle,
  AttestationStatus,
  AttestationVersionSnapshot,
  AuditEntry,
  AuditAction,
  ClaimTypeInfo,
  ContractConfig,
  ContractMetadata,
  DecayConfig,
  DisputeRecord,
  Endorsement,
  ExpirationHook,
  FeeConfig,
  GlobalStats,
  HealthStatus,
  IssuerMetadata,
  IssuerStats,
  IssuerTier,
  MultiSigProposal,
  TtlConfig,
} from "@trustlink/sdk";

import { DisputeStatus, TrustLinkError } from "@trustlink/sdk";
```

The `TrustLinkError` enum maps every contract error code to a named constant:

```typescript
TrustLinkError.Unauthorized    // 3
TrustLinkError.NotFound        // 4
TrustLinkError.AlreadyRevoked  // 6
// ...
```

## Error Handling

```typescript
import { TrustLinkClient, TrustLinkError } from "@trustlink/sdk";

try {
  const attestation = await client.getAttestation("invalid-id");
} catch (error) {
  if (error.code === TrustLinkError.NotFound) {
    console.log("Attestation not found");
  } else {
    console.error("Unexpected error:", error);
  }
}
```

## Examples

### Integration with React

```typescript
import { useState, useEffect } from 'react';
import { TrustLinkClient } from '@trustlink/sdk';

function UserVerificationStatus({ userAddress }: { userAddress: string }) {
  const [hasKyc, setHasKyc] = useState<boolean | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const client = new TrustLinkClient({
      contractId: process.env.REACT_APP_TRUSTLINK_CONTRACT_ID!,
      network: "testnet",
    });

    client.hasValidClaim(userAddress, "KYC_PASSED")
      .then(setHasKyc)
      .catch(console.error)
      .finally(() => setLoading(false));
  }, [userAddress]);

  if (loading) return <div>Checking verification status...</div>;
  
  return (
    <div>
      {hasKyc ? (
        <span className="verified">✅ KYC Verified</span>
      ) : (
        <span className="unverified">❌ Not Verified</span>
      )}
    </div>
  );
}
```

### DeFi Integration

```typescript
import { TrustLinkClient } from '@trustlink/sdk';

class LendingProtocol {
  private trustlink: TrustLinkClient;

  constructor(contractId: string) {
    this.trustlink = new TrustLinkClient({
      contractId,
      network: "mainnet",
    });
  }

  async canBorrow(userAddress: string, amount: bigint): Promise<boolean> {
    // Check if user has required credentials
    const hasKyc = await this.trustlink.hasValidClaim(userAddress, "KYC_PASSED");
    
    if (amount > 100_000n) {
      // Large loans require accredited investor status
      const isAccredited = await this.trustlink.hasValidClaim(
        userAddress, 
        "ACCREDITED_INVESTOR"
      );
      return hasKyc && isAccredited;
    }
    
    return hasKyc;
  }
}
```

## Building from Source

```bash
cd sdk/typescript
npm install
npm run build
```

## Publishing to npm

The SDK is automatically published to npm when a new release is created on GitHub. To publish manually:

```bash
cd sdk/typescript
npm run build
npm publish --access public
```

> **Note:** Ensure you have the `NPM_TOKEN` secret configured in your repository settings for automated publishing.

## Contributing

See the main [CONTRIBUTING.md](../../CONTRIBUTING.md) for guidelines.

## License

MIT - see [LICENSE](../../LICENSE) for details.
