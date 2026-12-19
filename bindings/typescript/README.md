# TrustLink TypeScript Bindings

TypeScript client bindings for the TrustLink Soroban smart contract on Stellar.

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

## License

MIT
