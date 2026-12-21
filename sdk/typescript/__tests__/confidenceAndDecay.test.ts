import { scValToNative, xdr } from "@stellar/stellar-sdk";
import { TrustLinkClient } from "../src/client";
import type { DecayConfig } from "../src/types";
import { TrustLinkValidationError } from "../src/validation";

const CONTRACT_ID = "CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABSC4";

describe("TrustLinkClient confidence score and decay config reads", () => {
  test("getConfidenceScore returns the numeric score for a valid attestation", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const simulate = jest.spyOn(client as any, "simulate").mockResolvedValue(85);

    await expect(client.getConfidenceScore("att-123")).resolves.toBe(85);

    expect(simulate).toHaveBeenCalledTimes(1);
    const [method, ...args] = simulate.mock.calls[0];
    expect(method).toBe("get_confidence_score");
    expect(args.map((arg: xdr.ScVal) => scValToNative(arg))).toEqual(["att-123"]);
  });

  test("getConfidenceScore returns null for an unknown or invalid attestation", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const simulate = jest.spyOn(client as any, "simulate").mockResolvedValue(null);

    await expect(client.getConfidenceScore("unknown-att")).resolves.toBeNull();

    expect(simulate).toHaveBeenCalledTimes(1);
    const [method, ...args] = simulate.mock.calls[0];
    expect(method).toBe("get_confidence_score");
    expect(args.map((arg: xdr.ScVal) => scValToNative(arg))).toEqual(["unknown-att"]);
  });

  test("getConfidenceScore throws TrustLinkValidationError for invalid attestation ID", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const simulate = jest.spyOn(client as any, "simulate");

    await expect(client.getConfidenceScore("")).rejects.toThrow(TrustLinkValidationError);
    await expect(client.getConfidenceScore("   ")).rejects.toThrow(TrustLinkValidationError);
    expect(simulate).not.toHaveBeenCalled();
  });

  test("getDecayConfig returns the active DecayConfig", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const config: DecayConfig = {
      half_life_days: 90,
      revocation_weight: 50,
    };
    const simulate = jest.spyOn(client as any, "simulate").mockResolvedValue(config);

    await expect(client.getDecayConfig()).resolves.toEqual(config);

    expect(simulate).toHaveBeenCalledTimes(1);
    expect(simulate.mock.calls[0]).toEqual(["get_decay_config"]);
  });

  test("isDecayConfigSet returns true when custom config is stored", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const simulate = jest.spyOn(client as any, "simulate").mockResolvedValue(true);

    await expect(client.isDecayConfigSet()).resolves.toBe(true);

    expect(simulate).toHaveBeenCalledTimes(1);
    expect(simulate.mock.calls[0]).toEqual(["is_decay_config_set"]);
  });

  test("isDecayConfigSet returns false when defaults apply", async () => {
    const client = new TrustLinkClient({ contractId: CONTRACT_ID, network: "testnet" });
    const simulate = jest.spyOn(client as any, "simulate").mockResolvedValue(false);

    await expect(client.isDecayConfigSet()).resolves.toBe(false);

    expect(simulate).toHaveBeenCalledTimes(1);
    expect(simulate.mock.calls[0]).toEqual(["is_decay_config_set"]);
  });
});
