import { describe, it, expect, vi, beforeEach } from "vitest";
import { TrustLinkClient } from "../client";

const CONTRACT_ID = "C" + "A".repeat(55);
const VALID_ISSUER = "G" + "B".repeat(55);
const VALID_SUBJECT = "G" + "C".repeat(55);

describe("TrustLinkClient - Whitelist", () => {
  let client: TrustLinkClient;

  beforeEach(() => {
    client = new TrustLinkClient({
      contractId: CONTRACT_ID,
      rpcUrl: "https://soroban-testnet.stellar.org",
    });
  });

  describe("addToWhitelist", () => {
    it("adds subject to whitelist", async () => {
      const mockSigner = {
        publicKey: () => VALID_ISSUER,
      } as any;

      const invokeSpy = vi.spyOn(client as any, "invoke").mockResolvedValue("txhash");

      await client.addToWhitelist(mockSigner, VALID_SUBJECT);

      expect(invokeSpy).toHaveBeenCalledWith(
        "add_to_whitelist",
        expect.arrayContaining([
          expect.anything(),
          expect.anything(),
        ]),
        mockSigner
      );
    });

    it("throws on invalid subject address", async () => {
      const mockSigner = {
        publicKey: () => VALID_ISSUER,
      } as any;

      await expect(
        client.addToWhitelist(mockSigner, "invalid-address")
      ).rejects.toThrow();
    });
  });

  describe("bulkAddToWhitelist", () => {
    it("bulk adds subjects to whitelist", async () => {
      const mockSigner = {
        publicKey: () => VALID_ISSUER,
      } as any;

      const subjects = [
        "G" + "D".repeat(55),
        "G" + "E".repeat(55),
        "G" + "F".repeat(55),
      ];

      const invokeSpy = vi.spyOn(client as any, "invoke").mockResolvedValue("txhash");

      await client.bulkAddToWhitelist(mockSigner, subjects);

      expect(invokeSpy).toHaveBeenCalled();
    });

    it("throws on invalid subject in array", async () => {
      const mockSigner = {
        publicKey: () => VALID_ISSUER,
      } as any;

      await expect(
        client.bulkAddToWhitelist(mockSigner, ["invalid", VALID_SUBJECT])
      ).rejects.toThrow();
    });
  });

  describe("removeFromWhitelist", () => {
    it("removes subject from whitelist", async () => {
      const mockSigner = {
        publicKey: () => VALID_ISSUER,
      } as any;

      const invokeSpy = vi.spyOn(client as any, "invoke").mockResolvedValue("txhash");

      await client.removeFromWhitelist(mockSigner, VALID_SUBJECT);

      expect(invokeSpy).toHaveBeenCalledWith(
        "remove_from_whitelist",
        expect.anything(),
        mockSigner
      );
    });
  });

  describe("isWhitelisted", () => {
    it("returns boolean for whitelist status", async () => {
      const simulateSpy = vi.spyOn(client as any, "simulate").mockResolvedValue(true);

      const result = await client.isWhitelisted(VALID_ISSUER, VALID_SUBJECT);

      expect(typeof result).toBe("boolean");
      expect(simulateSpy).toHaveBeenCalledWith(
        "is_whitelisted",
        expect.anything()
      );
    });

    it("throws on invalid issuer address", async () => {
      await expect(
        client.isWhitelisted("invalid", VALID_SUBJECT)
      ).rejects.toThrow();
    });

    it("throws on invalid subject address", async () => {
      await expect(
        client.isWhitelisted(VALID_ISSUER, "invalid")
      ).rejects.toThrow();
    });
  });

  describe("isWhitelistEnabled", () => {
    it("returns boolean for whitelist mode", async () => {
      const simulateSpy = vi.spyOn(client as any, "simulate").mockResolvedValue(true);

      const result = await client.isWhitelistEnabled(VALID_ISSUER);

      expect(typeof result).toBe("boolean");
      expect(simulateSpy).toHaveBeenCalledWith(
        "is_whitelist_enabled",
        expect.anything()
      );
    });
  });

  describe("setWhitelistEnabled", () => {
    it("enables whitelist mode", async () => {
      const mockSigner = {
        publicKey: () => VALID_ISSUER,
      } as any;

      const invokeSpy = vi.spyOn(client as any, "invoke").mockResolvedValue("txhash");

      await client.setWhitelistEnabled(mockSigner, true);

      expect(invokeSpy).toHaveBeenCalledWith(
        "set_whitelist_enabled",
        expect.anything(),
        mockSigner
      );
    });

    it("disables whitelist mode", async () => {
      const mockSigner = {
        publicKey: () => VALID_ISSUER,
      } as any;

      const invokeSpy = vi.spyOn(client as any, "invoke").mockResolvedValue("txhash");

      await client.setWhitelistEnabled(mockSigner, false);

      expect(invokeSpy).toHaveBeenCalled();
    });
  });
});