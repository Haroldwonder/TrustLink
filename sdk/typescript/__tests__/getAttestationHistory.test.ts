import { Keypair, scValToNative, xdr } from "@stellar/stellar-sdk";
import { TrustLinkClient } from "../src/client";
import type { AttestationVersionSnapshot } from "../src/types";
import { TrustLinkValidationError } from "../src/validation";

const CONTRACT_ID = "CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABSC4";

describe("TrustLinkClient.getAttestationHistory", () => {
  test("returns version snapshots for an amended attestation", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const issuer = Keypair.random().publicKey();
    const snapshots: AttestationVersionSnapshot[] = [
      {
        version: 1,
        metadata: null,
        amended_at: 1_700_000_100n,
        amended_by: issuer,
      },
      {
        version: 2,
        metadata: '{"tier":"verified"}',
        amended_at: 1_700_000_200n,
        amended_by: issuer,
      },
    ];

    const simulate = jest
      .spyOn(client as any, "simulate")
      .mockResolvedValue(snapshots);

    await expect(client.getAttestationHistory("att-123")).resolves.toEqual(snapshots);

    expect(simulate).toHaveBeenCalledTimes(1);
    const [method, ...args] = simulate.mock.calls[0];
    expect(method).toBe("get_attestation_history");
    expect(args.map((arg: xdr.ScVal) => scValToNative(arg))).toEqual(["att-123"]);
  });

  test("returns an empty array when the attestation has never been amended", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const simulate = jest.spyOn(client as any, "simulate").mockResolvedValue([]);

    await expect(client.getAttestationHistory("att-new")).resolves.toEqual([]);

    const [method, ...args] = simulate.mock.calls[0];
    expect(method).toBe("get_attestation_history");
    expect(args.map((arg: xdr.ScVal) => scValToNative(arg))).toEqual(["att-new"]);
  });

  test("throws TrustLinkValidationError for an empty or whitespace attestation ID", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const simulate = jest.spyOn(client as any, "simulate");

    await expect(client.getAttestationHistory("")).rejects.toThrow(TrustLinkValidationError);
    await expect(client.getAttestationHistory("   ")).rejects.toThrow(TrustLinkValidationError);
    expect(simulate).not.toHaveBeenCalled();
  });
});
