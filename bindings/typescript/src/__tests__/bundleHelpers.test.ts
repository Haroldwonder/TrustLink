import { describe, expect, it } from "vitest";
import { verifyAttestationsInSameBundle, verifyBundleClaimTypes } from "../bundleHelpers";
import type { Attestation, AttestationBundle } from "../types";
const att = (bundle_id?: string) => ({ bundle_id } as Attestation);

describe("bundle verification", () => {
  it("rejects empty, missing and mixed bundle IDs", () => {
    expect(verifyAttestationsInSameBundle([])).toBeNull();
    expect(verifyAttestationsInSameBundle([att(), att("a")])).toBeNull();
    expect(verifyAttestationsInSameBundle([att("a"), att()])).toBeNull();
    expect(verifyAttestationsInSameBundle([att("a"), att("b")])).toBeNull();
  });
  it("returns the common bundle ID", () => {
    expect(verifyAttestationsInSameBundle([att("a"), att("a")])).toBe("a");
  });
  it("requires the exact claim order and length", () => {
    const bundle = { claim_types: ["a", "b"] } as AttestationBundle;
    expect(verifyBundleClaimTypes(bundle, ["a", "b"])).toBe(true);
    for (const claims of [[], ["a"], ["b", "a"], ["a", "b", "c"]])
      expect(verifyBundleClaimTypes(bundle, claims)).toBe(false);
  });
});
