import { describe, it, expect, vi } from "vitest";
import { scValToNative } from "@stellar/stellar-sdk";
import { TrustLinkClient } from "../client";
import {
  InvalidAddressError,
  InvalidClaimTypeError,
  TrustLinkError,
} from "../validation";

// Both `new Contract(id)` and `nativeToScVal(..., { type: "address" })` verify
// the strkey checksum, so these must be real encoded keys — not "GAAA…" placeholders.
const CONTRACT_ID = "CAAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQC526";
const SUBJECT_A = "GAAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQDZ7H";
const SUBJECT_B = "GABAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEJXA";
const SUBJECT_C = "GABQGAYDAMBQGAYDAMBQGAYDAMBQGAYDAMBQGAYDAMBQGAYDAMBQHGPC";

const CLAIM_TYPE = "KYC_PASSED";

const makeClient = () =>
  new TrustLinkClient({
    contractId: CONTRACT_ID,
    rpcUrl: "https://soroban-testnet.stellar.org",
  });

describe("TrustLinkClient.hasValidClaimBatch", () => {
  it("preserves subject order in the request and in the results", async () => {
    const client = makeClient();

    // Stand-in for on-chain state: only B and C hold the claim.
    const chainState: Record<string, boolean> = {
      [SUBJECT_A]: false,
      [SUBJECT_B]: true,
      [SUBJECT_C]: true,
    };

    const simulate = vi
      .spyOn(client as any, "simulate")
      .mockImplementation(async (...callArgs: unknown[]) => {
        const [method, args] = callArgs as [string, any[]];
        expect(method).toBe("has_valid_claim_batch");
        const [subjectsArg, claimTypeArg] = args;
        expect(scValToNative(claimTypeArg)).toBe(CLAIM_TYPE);
        // Answer positionally, exactly as the contract does.
        return (scValToNative(subjectsArg) as string[]).map(
          (subject) => chainState[subject]
        );
      });

    const inOrder = await client.hasValidClaimBatch(
      [SUBJECT_A, SUBJECT_B, SUBJECT_C],
      CLAIM_TYPE
    );
    expect(inOrder).toEqual([false, true, true]);

    // Same chain state, different input order → results follow the input.
    const shuffled = await client.hasValidClaimBatch(
      [SUBJECT_C, SUBJECT_A, SUBJECT_B],
      CLAIM_TYPE
    );
    expect(shuffled).toEqual([true, false, true]);

    // The addresses travel to the contract in the caller's order.
    const firstCallArgs = simulate.mock.calls[0][1] as any[];
    expect(scValToNative(firstCallArgs[0])).toEqual([
      SUBJECT_A,
      SUBJECT_B,
      SUBJECT_C,
    ]);

    expect(simulate).toHaveBeenCalledTimes(2);
    simulate.mockRestore();
  });

  it("returns one entry per subject, including duplicates", async () => {
    const client = makeClient();
    const simulate = vi
      .spyOn(client as any, "simulate")
      .mockResolvedValue([true, false, true]);

    const result = await client.hasValidClaimBatch(
      [SUBJECT_B, SUBJECT_A, SUBJECT_B],
      CLAIM_TYPE
    );

    expect(result).toEqual([true, false, true]);
    expect(result).toHaveLength(3);
    simulate.mockRestore();
  });

  it("validates every subject address before simulating", async () => {
    const client = makeClient();
    const simulate = vi.spyOn(client as any, "simulate");

    await expect(
      client.hasValidClaimBatch([SUBJECT_A, "not-an-address"], CLAIM_TYPE)
    ).rejects.toThrow(InvalidAddressError);
    await expect(
      client.hasValidClaimBatch([SUBJECT_A, ""], CLAIM_TYPE)
    ).rejects.toThrow(InvalidAddressError);

    expect(simulate).not.toHaveBeenCalled();
    simulate.mockRestore();
  });

  it("rejects a non-array and an empty subjects list", async () => {
    const client = makeClient();

    await expect(
      client.hasValidClaimBatch(SUBJECT_A as unknown as string[], CLAIM_TYPE)
    ).rejects.toThrow(TrustLinkError);
    await expect(client.hasValidClaimBatch([], CLAIM_TYPE)).rejects.toThrow(
      "subjects must not be empty"
    );
  });

  it("rejects an invalid claim type", async () => {
    const client = makeClient();

    await expect(
      client.hasValidClaimBatch([SUBJECT_A], "1BAD")
    ).rejects.toThrow(InvalidClaimTypeError);
  });
});
