import { describe, expect, it, vi } from "vitest";
import { Keypair, scValToNative } from "@stellar/stellar-sdk";
import { TrustLinkClient } from "../src/client";

describe("getDelegation", () => {
  it.each([null, { delegator: "delegator", delegate: "delegate", claim_types: ["KYC"], expires_at: 123n }])("returns the simulated decoded value", async (value) => {
    const client = new TrustLinkClient({ contractId: "CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABSC4", network: "testnet" });
    const delegator = Keypair.random().publicKey();
    const delegate = Keypair.random().publicKey();
    const simulate = vi.spyOn(client as any, "simulate").mockResolvedValue(value);
    await expect(client.getDelegation(delegator, delegate, "KYC")).resolves.toEqual(value);
    const [method, ...args] = simulate.mock.calls[0];
    expect(method).toBe("get_delegation");
    expect(args.map((arg: any) => scValToNative(arg))).toEqual([delegator, delegate, "KYC"]);
  });
});
