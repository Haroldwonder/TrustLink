import { describe, it, expect, vi, beforeEach } from "vitest";
import { TrustLinkClient } from "../client";

const CONTRACT_ID = "C" + "A".repeat(55);

describe("TrustLinkClient - Admin Dashboard Settings", () => {
  let client: TrustLinkClient;

  beforeEach(() => {
    client = new TrustLinkClient({
      contractId: CONTRACT_ID,
      rpcUrl: "https://soroban-testnet.stellar.org",
    });
  });

  describe("getChunkSize", () => {
    it("returns the chunk size for batch operations", async () => {
      const simulateSpy = vi.spyOn(client as any, "simulate").mockResolvedValue(100);

      const result = await client.getChunkSize();

      expect(typeof result).toBe("number");
      expect(result).toBe(100);
      expect(simulateSpy).toHaveBeenCalledWith("get_chunk_size", []);
    });
  });

  describe("getMaxAttestationsPerSubject", () => {
    it("returns a number when limit is set", async () => {
      const simulateSpy = vi.spyOn(client as any, "simulate").mockResolvedValue(50);

      const result = await client.getMaxAttestationsPerSubject();

      expect(typeof result).toBe("number");
      expect(result).toBe(50);
      expect(simulateSpy).toHaveBeenCalledWith("get_max_attestations_per_subject", []);
    });

    it("returns null when unlimited", async () => {
      const simulateSpy = vi.spyOn(client as any, "simulate").mockResolvedValue(null);

      const result = await client.getMaxAttestationsPerSubject();

      expect(result).toBeNull();
      expect(simulateSpy).toHaveBeenCalledWith("get_max_attestations_per_subject", []);
    });
  });

  describe("getMetadataHashOnly", () => {
    it("returns true when metadata hash only mode is enabled", async () => {
      const simulateSpy = vi.spyOn(client as any, "simulate").mockResolvedValue(true);

      const result = await client.getMetadataHashOnly();

      expect(result).toBe(true);
      expect(simulateSpy).toHaveBeenCalledWith("get_metadata_hash_only", []);
    });

    it("returns false when metadata hash only mode is disabled", async () => {
      const simulateSpy = vi.spyOn(client as any, "simulate").mockResolvedValue(false);

      const result = await client.getMetadataHashOnly();

      expect(result).toBe(false);
      expect(simulateSpy).toHaveBeenCalledWith("get_metadata_hash_only", []);
    });
  });
});