import type { Attestation } from "./types.js";

export const VC_CONTEXT_V1 = "https://www.w3.org/2018/credentials/v1";
// The inline extension context avoids depending on an unhosted context URL.
export const TRUSTLINK_VC_CONTEXT = {
  TrustLinkAttestation: "urn:trustlink:Attestation",
  TrustLinkRevocationStatus: "urn:trustlink:RevocationStatus",
  claimType: "urn:trustlink:claimType",
  trustlink: { "@id": "urn:trustlink:metadata", "@type": "@json" },
  validFrom: "urn:trustlink:validFrom",
  revoked: "urn:trustlink:revoked",
  revocationReason: "urn:trustlink:revocationReason",
};
export const TRUSTLINK_REVOCATION_STATUS_TYPE = "TrustLinkRevocationStatus";

export function unixSecondsToIso(value: bigint | number): string {
  const seconds = Number(value);
  if (!Number.isFinite(seconds)) throw new RangeError("Timestamp must be finite");
  return new Date(seconds * 1000).toISOString();
}

export interface VerifiableCredentialOptions { id?: string; }
export function toVerifiableCredential(attestation: Attestation, options: VerifiableCredentialOptions = {}) {
  return {
    "@context": [VC_CONTEXT_V1, TRUSTLINK_VC_CONTEXT],
    id: options.id ?? `urn:trustlink:attestation:${encodeURIComponent(attestation.id)}`,
    type: ["VerifiableCredential", "TrustLinkAttestation", attestation.claim_type],
    issuer: attestation.issuer,
    issuanceDate: unixSecondsToIso(attestation.timestamp),
    ...(attestation.expiration == null ? {} : { expirationDate: unixSecondsToIso(attestation.expiration) }),
    credentialSubject: {
      id: attestation.subject,
      claimType: attestation.claim_type,
      ...(attestation.valid_from == null ? {} : { validFrom: unixSecondsToIso(attestation.valid_from) }),
      trustlink: {
        origin: attestation.origin, source_chain: attestation.source_chain,
        source_tx: attestation.source_tx, tags: attestation.tags,
        jurisdiction: attestation.jurisdiction, deleted: attestation.deleted,
        metadata: attestation.metadata,
      },
    },
    credentialStatus: {
      id: `urn:trustlink:attestation:${encodeURIComponent(attestation.id)}#status`,
      type: TRUSTLINK_REVOCATION_STATUS_TYPE,
      revoked: attestation.revoked,
      revocationReason: attestation.revocation_reason,
    },
  };
}
