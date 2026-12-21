export { TrustLinkClient, CouncilOperation, AttestationTemplate, CouncilProposal } from './client';
export default from './client';
/**
 * TrustLink Contract — TypeScript bindings
 *
 * Auto-generated from src/lib.rs, src/types.rs, and src/errors.rs.
 * Do NOT edit by hand — run `make bindings` to regenerate.
 *
 * @example
 * ```ts
 * import { TrustLinkClient, Networks } from "@trustlink/contract";
 *
 * const client = new TrustLinkClient({
 *   contractId: "C...",
 *   rpcUrl: "https://soroban-testnet.stellar.org",
 *   networkPassphrase: Networks.TESTNET,
 * });
 *
 * const hasKyc = await client.hasValidClaim(userAddress, "KYC_PASSED");
 * ```
 */

export * from "./types";
export * from "./client";
export * from "./validation";
export * from "./events";
export * from "./eventSubscriptions";
export * from "./bundleHelpers";
export { CircuitBreaker, withRetry } from "./resilience";
export type { RetryOptions, CircuitBreakerOptions, ResilienceConfig } from "./resilience";

// Explicit re-exports for the attestation variant API (issue #1900).
// These are also covered by the wildcard re-exports above, but are listed
// explicitly so the public surface is discoverable and stable.
export { InvalidJurisdictionError, validateJurisdiction } from "./validation";
export type {
  CreateAttestationValidFromParams,
  CreateAttestationVersionedParams,
  CreateAttestationJurisdictionParams,
} from "./types";