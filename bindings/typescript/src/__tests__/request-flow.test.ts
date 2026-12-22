import { describe, it, expect, vi, beforeEach } from "vitest";
import { TrustLinkClient } from "../client";

const CONTRACT_ID = "C" + "A".repeat(55);
const VALID_SUBJECT = "G" + "B".repeat(55);
const VALID_ISSUER = "G" + "C".repeat(55);
const VALID_REQUEST_ID = "req_" + "a".repeat(32);
const VALID_EVIDENCE_HASH = "a".repeat(64);

describe("TrustLinkClient - Request Flow", () => {
  let client: TrustLinkClient;

  beforeEach(() => {
    client = new TrustLinkClient({
      contractId: CONTRACT_ID,
      rpcUrl: "https://soroban-testnet.stellar.org",
    });
  });

  describe("requestAttestation", () => {
    it("submits a request without evidence hash", async () => {
      const mockSigner = {
        publicKey: () => VALID_SUBJECT,
      } as any;

      const invokeSpy = vi.spyOn(client as any, "invoke").mockResolvedValue(VALID_REQUEST_ID);

      const result = await client.requestAttestation(
        mockSigner,
        VALID_ISSUER,
        "KYC_PASSED"
      );

      expect(result).toBe(VALID_REQUEST_ID);
      expect(invokeSpy).toHaveBeenCalledWith(
        "request_attestation",
        expect.any(Array),
        mockSigner
      );
    });

    it("submits a request with evidence hash", async () => {
      const mockSigner = {
        publicKey: () => VALID_SUBJECT,
      } as any;

      const invokeSpy = vi.spyOn(client as any, "invoke").mockResolvedValue(VALID_REQUEST_ID);

      const result = await client.requestAttestation(
        mockSigner,
        VALID_ISSUER,
        "KYC_PASSED",
        VALID_EVIDENCE_HASH
      );

      expect(result).toBe(VALID_REQUEST_ID);
      expect(invokeSpy).toHaveBeenCalled();
    });

    it("throws on invalid evidence hash length", async () => {
      const mockSigner = {
        publicKey: () => VALID_SUBJECT,
      } as any;

      await expect(
        client.requestAttestation(
          mockSigner,
          VALID_ISSUER,
          "KYC_PASSED",
          "too-short"
        )
      ).rejects.toThrow();
    });

    it("throws on invalid evidence hash characters", async () => {
      const mockSigner = {
        publicKey: () => VALID_SUBJECT,
      } as any;

      await expect(
        client.requestAttestation(
          mockSigner,
          VALID_ISSUER,
          "KYC_PASSED",
          "g" + "a".repeat(63) // Invalid hex char
        )
      ).rejects.toThrow();
    });

    it("throws on invalid issuer address", async () => {
      const mockSigner = {
        publicKey: () => VALID_SUBJECT,
      } as any;

      await expect(
        client.requestAttestation(
          mockSigner,
          "invalid",
          "KYC_PASSED"
        )
      ).rejects.toThrow();
    });

    it("throws on invalid claim type", async () => {
      const mockSigner = {
        publicKey: () => VALID_SUBJECT,
      } as any;

      await expect(
        client.requestAttestation(
          mockSigner,
          VALID_ISSUER,
          ""
        )
      ).rejects.toThrow();
    });
  });

  describe("fulfillRequest", () => {
    it("fulfills a pending request", async () => {
      const mockSigner = {
        publicKey: () => VALID_ISSUER,
      } as any;

      const mockAttestationId = "att_" + "b".repeat(32);
      const invokeSpy = vi.spyOn(client as any, "invoke").mockResolvedValue(mockAttestationId);

      const result = await client.fulfillRequest(
        mockSigner,
        VALID_REQUEST_ID,
        BigInt(9999999999)
      );

      expect(result).toBe(mockAttestationId);
      expect(invokeSpy).toHaveBeenCalledWith(
        "fulfill_request",
        expect.any(Array),
        mockSigner
      );
    });

    it("fulfills without expiration", async () => {
      const mockSigner = {
        publicKey: () => VALID_ISSUER,
      } as any;

      const invokeSpy = vi.spyOn(client as any, "invoke").mockResolvedValue("att_id");

      await client.fulfillRequest(mockSigner, VALID_REQUEST_ID);

      expect(invokeSpy).toHaveBeenCalled();
    });
  });

  describe("rejectRequest", () => {
    it("rejects a pending request with reason", async () => {
      const mockSigner = {
        publicKey: () => VALID_ISSUER,
      } as any;

      const invokeSpy = vi.spyOn(client as any, "invoke").mockResolvedValue("txhash");

      await client.rejectRequest(
        mockSigner,
        VALID_REQUEST_ID,
        "Insufficient documentation"
      );

      expect(invokeSpy).toHaveBeenCalledWith(
        "reject_request",
        expect.any(Array),
        mockSigner
      );
    });

    it("rejects without reason", async () => {
      const mockSigner = {
        publicKey: () => VALID_ISSUER,
      } as any;

      const invokeSpy = vi.spyOn(client as any, "invoke").mockResolvedValue("txhash");

      await client.rejectRequest(mockSigner, VALID_REQUEST_ID);

      expect(invokeSpy).toHaveBeenCalled();
    });
  });

  describe("cancelRequest", () => {
    it("cancels a pending request", async () => {
      const mockSigner = {
        publicKey: () => VALID_SUBJECT,
      } as any;

      const invokeSpy = vi.spyOn(client as any, "invoke").mockResolvedValue("txhash");

      await client.cancelRequest(mockSigner, VALID_REQUEST_ID);

      expect(invokeSpy).toHaveBeenCalledWith(
        "cancel_request",
        expect.any(Array),
        mockSigner
      );
    });
  });

  describe("cleanupExpiredRequests", () => {
    it("cleans up expired requests", async () => {
      const mockSigner = {
        publicKey: () => VALID_ISSUER,
      } as any;

      const invokeSpy = vi.spyOn(client as any, "invoke").mockResolvedValue("txhash");

      await client.cleanupExpiredRequests(mockSigner);

      expect(invokeSpy).toHaveBeenCalledWith(
        "cleanup_expired_requests",
        expect.any(Array),
        mockSigner
      );
    });
  });

  describe("getAttestationRequest", () => {
    it("returns a request by ID", async () => {
      const mockRequest = {
        id: VALID_REQUEST_ID,
        subject: VALID_SUBJECT,
        issuer: VALID_ISSUER,
        claim_type: "KYC_PASSED",
        timestamp: BigInt(1234567890),
        expires_at: BigInt(9999999999),
        status: "Pending",
        rejection_reason: null,
        evidence_hash: null,
      };

      const simulateSpy = vi.spyOn(client as any, "simulate").mockResolvedValue(mockRequest);

      const result = await client.getAttestationRequest(VALID_REQUEST_ID);

      expect(result.id).toBe(VALID_REQUEST_ID);
      expect(simulateSpy).toHaveBeenCalledWith(
        "get_attestation_request",
        expect.any(Array)
      );
    });
  });

  describe("getPendingRequests", () => {
    it("returns pending requests with pagination", async () => {
      const mockRequests = [
        {
          id: "req_1",
          subject: VALID_SUBJECT,
          issuer: VALID_ISSUER,
          claim_type: "KYC_PASSED",
          timestamp: BigInt(1234567890),
          expires_at: BigInt(9999999999),
          status: "Pending",
          rejection_reason: null,
          evidence_hash: null,
        },
      ];

      const simulateSpy = vi.spyOn(client as any, "simulate").mockResolvedValue(mockRequests);

      const result = await client.getPendingRequests(VALID_ISSUER, 0, 10);

      expect(Array.isArray(result)).toBe(true);
      expect(simulateSpy).toHaveBeenCalledWith(
        "get_pending_requests",
        expect.any(Array)
      );
    });

    it("throws on invalid start parameter", async () => {
      await expect(
        client.getPendingRequests(VALID_ISSUER, -1, 10)
      ).rejects.toThrow();
    });

    it("throws on invalid limit parameter", async () => {
      await expect(
        client.getPendingRequests(VALID_ISSUER, 0, 0)
      ).rejects.toThrow();
    });

    it("throws on invalid issuer address", async () => {
      await expect(
        client.getPendingRequests("invalid", 0, 10)
      ).rejects.toThrow();
    });
  });

  describe("getRequestsBySubject", () => {
    it("returns requests by subject with pagination", async () => {
      const mockRequests = [
        {
          id: "req_1",
          subject: VALID_SUBJECT,
          issuer: VALID_ISSUER,
          claim_type: "KYC_PASSED",
          timestamp: BigInt(1234567890),
          expires_at: BigInt(9999999999),
          status: "Pending",
          rejection_reason: null,
          evidence_hash: null,
        },
      ];

      const simulateSpy = vi.spyOn(client as any, "simulate").mockResolvedValue(mockRequests);

      const result = await client.getRequestsBySubject(VALID_SUBJECT, 0, 10);

      expect(Array.isArray(result)).toBe(true);
      expect(simulateSpy).toHaveBeenCalledWith(
        "get_requests_by_subject",
        expect.any(Array)
      );
    });

    it("throws on invalid start parameter", async () => {
      await expect(
        client.getRequestsBySubject(VALID_SUBJECT, -1, 10)
      ).rejects.toThrow();
    });

    it("throws on invalid limit parameter", async () => {
      await expect(
        client.getRequestsBySubject(VALID_SUBJECT, 0, -1)
      ).rejects.toThrow();
    });

    it("throws on invalid subject address", async () => {
      await expect(
        client.getRequestsBySubject("invalid", 0, 10)
      ).rejects.toThrow();
    });
  });
});