import { Keypair, scValToNative, xdr } from "@stellar/stellar-sdk";
import { TrustLinkClient } from "../src/client";
import type { Attestation, AttestationBundle } from "../src/types";
import { InvalidAddressError, TrustLinkValidationError } from "../src/validation";

const CONTRACT_ID = "CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABSC4";

describe("TrustLinkClient bundle read methods", () => {
  test("getBundle calls get_bundle with bundleId and returns AttestationBundle", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const issuer = Keypair.random().publicKey();
    const subject = Keypair.random().publicKey();
    const bundle: AttestationBundle = {
      id: "bundle-123",
      issuer,
      subject,
      claim_types: ["KYC_PASSED", "AML_CLEARED"],
      timestamp: 1_700_000_000n,
      attestation_ids: ["att-1", "att-2"],
      all_valid: true,
    };

    const simulate = jest.spyOn(client as any, "simulate").mockResolvedValue(bundle);

    await expect(client.getBundle("bundle-123")).resolves.toEqual(bundle);

    expect(simulate).toHaveBeenCalledTimes(1);
    const [method, ...args] = simulate.mock.calls[0];
    expect(method).toBe("get_bundle");
    expect(args.map((arg: xdr.ScVal) => scValToNative(arg))).toEqual(["bundle-123"]);
  });

  test("getBundleAttestations calls get_bundle_attestations with bundleId", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const issuer = Keypair.random().publicKey();
    const subject = Keypair.random().publicKey();
    const attestations: Attestation[] = [
      {
        id: "att-1",
        issuer,
        subject,
        claim_type: "KYC_PASSED",
        timestamp: 1_700_000_000n,
        expiration: null,
        revoked: false,
        metadata: null,
        valid_from: null,
        origin: "Native",
        source_chain: null,
        source_tx: null,
        tags: null,
        jurisdiction: null,
        revocation_reason: null,
        deleted: false,
      },
    ];

    const simulate = jest.spyOn(client as any, "simulate").mockResolvedValue(attestations);

    await expect(client.getBundleAttestations("bundle-123")).resolves.toEqual(attestations);

    expect(simulate).toHaveBeenCalledTimes(1);
    const [method, ...args] = simulate.mock.calls[0];
    expect(method).toBe("get_bundle_attestations");
    expect(args.map((arg: xdr.ScVal) => scValToNative(arg))).toEqual(["bundle-123"]);
  });

  test("isBundleValid calls is_bundle_valid with bundleId", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const simulate = jest.spyOn(client as any, "simulate").mockResolvedValue(true);

    await expect(client.isBundleValid("bundle-123")).resolves.toBe(true);

    expect(simulate).toHaveBeenCalledTimes(1);
    const [method, ...args] = simulate.mock.calls[0];
    expect(method).toBe("is_bundle_valid");
    expect(args.map((arg: xdr.ScVal) => scValToNative(arg))).toEqual(["bundle-123"]);
  });

  test("getIssuerBundles calls get_issuer_bundles with issuer address", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const issuer = Keypair.random().publicKey();
    const simulate = jest
      .spyOn(client as any, "simulate")
      .mockResolvedValue(["bundle-1", "bundle-2"]);

    await expect(client.getIssuerBundles(issuer)).resolves.toEqual(["bundle-1", "bundle-2"]);

    expect(simulate).toHaveBeenCalledTimes(1);
    const [method, ...args] = simulate.mock.calls[0];
    expect(method).toBe("get_issuer_bundles");
    expect(args.map((arg: xdr.ScVal) => scValToNative(arg))).toEqual([issuer]);
  });

  test("getSubjectBundles calls get_subject_bundles with subject address", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const subject = Keypair.random().publicKey();
    const simulate = jest.spyOn(client as any, "simulate").mockResolvedValue(["bundle-1"]);

    await expect(client.getSubjectBundles(subject)).resolves.toEqual(["bundle-1"]);

    expect(simulate).toHaveBeenCalledTimes(1);
    const [method, ...args] = simulate.mock.calls[0];
    expect(method).toBe("get_subject_bundles");
    expect(args.map((arg: xdr.ScVal) => scValToNative(arg))).toEqual([subject]);
  });

  test("bundle ID methods throw TrustLinkValidationError for empty or whitespace IDs", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const simulate = jest.spyOn(client as any, "simulate");

    await expect(client.getBundle("")).rejects.toThrow(TrustLinkValidationError);
    await expect(client.getBundle("   ")).rejects.toThrow(TrustLinkValidationError);
    await expect(client.getBundleAttestations("")).rejects.toThrow(TrustLinkValidationError);
    await expect(client.isBundleValid("   ")).rejects.toThrow(TrustLinkValidationError);
    expect(simulate).not.toHaveBeenCalled();
  });

  test("issuer and subject bundle methods throw InvalidAddressError for invalid addresses", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const simulate = jest.spyOn(client as any, "simulate");

    await expect(client.getIssuerBundles("not-an-address")).rejects.toThrow(InvalidAddressError);
    await expect(client.getSubjectBundles("")).rejects.toThrow(InvalidAddressError);
    expect(simulate).not.toHaveBeenCalled();
  });
});
