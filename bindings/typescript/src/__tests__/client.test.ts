import { describe, it, expect, vi, beforeEach } from "vitest";
import { TrustLinkClient } from "../client";

const CONTRACT_ID = "C" + "A".repeat(55);

describe("TrustLinkClient", () => {
  it("constructs with default options", () => {
    const client = new TrustLinkClient({
      contractId: CONTRACT_ID,
      rpcUrl: "https://soroban-testnet.stellar.org",
    });
    expect(client).toBeInstanceOf(TrustLinkClient);
  });

  it("constructs with custom resilience options", () => {
    const client = new TrustLinkClient({
      contractId: CONTRACT_ID,
      rpcUrl: "https://soroban-testnet.stellar.org",
      resilience: { maxRetries: 5, backoffMs: 100, circuitBreakerThreshold: 2 },
    });
    expect(client).toBeInstanceOf(TrustLinkClient);
  });
});

describe("TrustLinkClient attestation variants", () => {
  const ISSUER = "G" + "A".repeat(55);
  const SUBJECT = "G" + "B".repeat(55);

  let client: TrustLinkClient;
  let invokeSpy: ReturnType<typeof vi.spyOn>;

  beforeEach(() => {
    client = new TrustLinkClient({
      contractId: CONTRACT_ID,
      rpcUrl: "https://soroban-testnet.stellar.org",
    });
    // Spy on the internal invocation helper used by all create* wrappers.
    invokeSpy = vi
      .spyOn(client as unknown as { invokeContract: (...args: unknown[]) => Promise<unknown> }, "invokeContract")
      .mockResolvedValue("tx-hash");
  });

  it("createAttestationValidFrom calls create_attestation_valid_from with serialized args", async () => {
    const validFrom = 1_700_000_000;
    const result = await client.createAttestationValidFrom({
      issuer: ISSUER,
      subject: SUBJECT,
      claim: "KYC",
      validFrom,
    });

    expect(result).toBe("tx-hash");
    expect(invokeSpy).toHaveBeenCalledTimes(1);
    expect(invokeSpy).toHaveBeenCalledWith(
      "create_attestation_valid_from",
      expect.objectContaining({
        issuer: ISSUER,
        subject: SUBJECT,
        claim: "KYC",
        valid_from: validFrom,
      }),
    );
  });

  it("createAttestationVersioned calls create_attestation_versioned", async () => {
    const result = await client.createAttestationVersioned({
      issuer: ISSUER,
      subject: SUBJECT,
      claim: "KYC",
      version: 2,
    });

    expect(result).toBe("tx-hash");
    expect(invokeSpy).toHaveBeenCalledTimes(1);
    expect(invokeSpy).toHaveBeenCalledWith(
      "create_attestation_versioned",
      expect.objectContaining({
        issuer: ISSUER,
        subject: SUBJECT,
        claim: "KYC",
        version: 2,
      }),
    );
  });

  it("createAttestationJurisdiction calls create_attestation_jurisdiction", async () => {
    const result = await client.createAttestationJurisdiction({
      issuer: ISSUER,
      subject: SUBJECT,
      claim: "KYC",
      jurisdiction: "US",
    });

    expect(result).toBe("tx-hash");
    expect(invokeSpy).toHaveBeenCalledTimes(1);
    expect(invokeSpy).toHaveBeenCalledWith(
      "create_attestation_jurisdiction",
      expect.objectContaining({
        issuer: ISSUER,
        subject: SUBJECT,
        claim: "KYC",
        jurisdiction: "US",
      }),
    );
  });

  it.each(["USA", "us", "", "U", "12", "U1"])(
    "createAttestationJurisdiction rejects invalid jurisdiction %j without an RPC call",
    async (invalid) => {
      await expect(
        client.createAttestationJurisdiction({
          issuer: ISSUER,
          subject: SUBJECT,
          claim: "KYC",
          jurisdiction: invalid,
        }),
      ).rejects.toThrow(/InvalidJurisdictionError|jurisdiction/i);

      expect(invokeSpy).not.toHaveBeenCalled();
    },
  );
});