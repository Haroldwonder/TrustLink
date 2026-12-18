import { describe, expect, it, vi } from "vitest";
import { Keypair, scValToNative } from "@stellar/stellar-sdk";
import { TrustLinkClient } from "../src/client";
import type { ExpirationHook } from "../src/types";
import { InvalidAddressError } from "../src/validation";

const CONTRACT_ID = "CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABSC4";

describe("getExpirationHook", () => {
  it("returns the hook when the contract returns Some(ExpirationHook)", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const subject = Keypair.random().publicKey();

    const hook: ExpirationHook = {
      callback_contract: "CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABSC4",
      notify_days_before: 7,
    };

    const simulate = vi.spyOn(client as any, "simulate").mockResolvedValue(hook);

    await expect(client.getExpirationHook(subject)).resolves.toEqual(hook);

    const [method, ...args] = simulate.mock.calls[0];
    expect(method).toBe("get_expiration_hook");
    expect(args.map((arg: any) => scValToNative(arg))).toEqual([subject]);
  });

  it("returns null when the contract returns None", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const subject = Keypair.random().publicKey();

    const simulate = vi.spyOn(client as any, "simulate").mockResolvedValue(null);

    await expect(client.getExpirationHook(subject)).resolves.toBeNull();

    const [method, ...args] = simulate.mock.calls[0];
    expect(method).toBe("get_expiration_hook");
    expect(args.map((arg: any) => scValToNative(arg))).toEqual([subject]);
  });

  it("throws InvalidAddressError for a malformed subject address", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });

    await expect(client.getExpirationHook("not-an-address")).rejects.toThrow(
      InvalidAddressError
    );
  });

  it("throws InvalidAddressError for an empty subject address", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });

    await expect(client.getExpirationHook("")).rejects.toThrow(InvalidAddressError);
  });
});
