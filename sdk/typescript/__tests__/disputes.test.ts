import { Keypair, scValToNative, xdr } from "@stellar/stellar-sdk";
import { TrustLinkClient } from "../src/client";
import { DisputeStatus, type DisputeRecord } from "../src/types";
import {
  InvalidAddressError,
  InvalidClaimTypeError,
  TrustLinkValidationError,
} from "../src/validation";

const CONTRACT_ID = "CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABSC4";

describe("TrustLinkClient dispute read methods", () => {
  test("getDispute returns a DisputeRecord when one exists", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const subject = Keypair.random().publicKey();
    const record: DisputeRecord = {
      attestation_id: "att-123",
      subject,
      reason: "Incorrect expiration date",
      disputed_at: 1_700_000_500n,
      status: DisputeStatus.Open,
      resolved_by: null,
      resolved_at: null,
      resolution_note: null,
    };

    const simulate = jest.spyOn(client as any, "simulate").mockResolvedValue(record);

    await expect(client.getDispute("att-123")).resolves.toEqual(record);

    expect(simulate).toHaveBeenCalledTimes(1);
    const [method, ...args] = simulate.mock.calls[0];
    expect(method).toBe("get_dispute");
    expect(args.map((arg: xdr.ScVal) => scValToNative(arg))).toEqual(["att-123"]);
  });

  test("getDispute returns null when no dispute exists", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const simulate = jest.spyOn(client as any, "simulate").mockResolvedValue(null);

    await expect(client.getDispute("att-clean")).resolves.toBeNull();

    const [method, ...args] = simulate.mock.calls[0];
    expect(method).toBe("get_dispute");
    expect(args.map((arg: xdr.ScVal) => scValToNative(arg))).toEqual(["att-clean"]);
  });

  test("getDispute throws TrustLinkValidationError for invalid attestation ID", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const simulate = jest.spyOn(client as any, "simulate");

    await expect(client.getDispute("")).rejects.toThrow(TrustLinkValidationError);
    await expect(client.getDispute("   ")).rejects.toThrow(TrustLinkValidationError);
    expect(simulate).not.toHaveBeenCalled();
  });

  test("hasValidUndisputedClaim calls has_valid_undisputed_claim with subject and claimType", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const subject = Keypair.random().publicKey();
    const simulate = jest.spyOn(client as any, "simulate").mockResolvedValue(true);

    await expect(client.hasValidUndisputedClaim(subject, "KYC_PASSED")).resolves.toBe(true);

    expect(simulate).toHaveBeenCalledTimes(1);
    const [method, ...args] = simulate.mock.calls[0];
    expect(method).toBe("has_valid_undisputed_claim");
    expect(args.map((arg: xdr.ScVal) => scValToNative(arg))).toEqual([subject, "KYC_PASSED"]);
  });

  test("hasValidUndisputedClaim validates subject and claimType", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const subject = Keypair.random().publicKey();
    const simulate = jest.spyOn(client as any, "simulate");

    await expect(client.hasValidUndisputedClaim("bad-address", "KYC_PASSED")).rejects.toThrow(
      InvalidAddressError
    );
    await expect(client.hasValidUndisputedClaim(subject, "")).rejects.toThrow(
      InvalidClaimTypeError
    );
    expect(simulate).not.toHaveBeenCalled();
  });

  test("hasUndisputedClaimFrom calls has_undisputed_claim_from with subject, claimType, and issuer", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const subject = Keypair.random().publicKey();
    const issuer = Keypair.random().publicKey();
    const simulate = jest.spyOn(client as any, "simulate").mockResolvedValue(false);

    await expect(
      client.hasUndisputedClaimFrom(subject, "KYC_PASSED", issuer)
    ).resolves.toBe(false);

    expect(simulate).toHaveBeenCalledTimes(1);
    const [method, ...args] = simulate.mock.calls[0];
    expect(method).toBe("has_undisputed_claim_from");
    expect(args.map((arg: xdr.ScVal) => scValToNative(arg))).toEqual([
      subject,
      "KYC_PASSED",
      issuer,
    ]);
  });

  test("hasUndisputedClaimFrom validates subject, claimType, and issuer", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const subject = Keypair.random().publicKey();
    const issuer = Keypair.random().publicKey();
    const simulate = jest.spyOn(client as any, "simulate");

    await expect(
      client.hasUndisputedClaimFrom("bad-subject", "KYC_PASSED", issuer)
    ).rejects.toThrow(InvalidAddressError);
    await expect(
      client.hasUndisputedClaimFrom(subject, "123_INVALID", issuer)
    ).rejects.toThrow(InvalidClaimTypeError);
    await expect(
      client.hasUndisputedClaimFrom(subject, "KYC_PASSED", "bad-issuer")
    ).rejects.toThrow(InvalidAddressError);
    expect(simulate).not.toHaveBeenCalled();
  });
});
