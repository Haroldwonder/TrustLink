import type { PrismaClient } from "@prisma/client";
import { reconcileAttestations, scheduleReconciliationJob, OnChainAttestation } from "./reconciliation";
const row = { id: "a", issuer: "issuer", subject: "subject", claimType: "KYC", timestamp: 10n, expiration: null, isRevoked: false, metadata: null };
const chain: OnChainAttestation = { id: "a", issuer: "issuer", subject: "subject", claim_type: "KYC", timestamp: 10n, expiration: null, revoked: false, metadata: null };
const findMany = jest.fn();
const db = { attestation: { findMany } } as unknown as PrismaClient;
beforeEach(() => { findMany.mockReset().mockResolvedValue([row]); jest.spyOn(console, "log").mockImplementation(() => {}); jest.spyOn(console, "error").mockImplementation(() => {}); });
afterEach(() => { jest.restoreAllMocks(); jest.useRealTimers(); });
it("reports no drift for matching state", async () => {
  expect(await reconcileAttestations(db, async () => chain)).toEqual({ checked: 1, missingOnChain: 0, drifts: [] });
});
it("detects claim and revocation drift", async () => {
  const result = await reconcileAttestations(db, async () => ({ ...chain, claim_type: "OTHER", revoked: true }));
  expect(result.drifts[0].fields).toEqual(["claimType", "isRevoked"]);
});
it("reports missing on-chain records", async () => {
  const result = await reconcileAttestations(db, async () => null);
  expect(result.missingOnChain).toBe(1);
  expect(result.drifts[0].fields).toEqual(["missing_on_chain"]);
});
it("queries and fetches only explicitly requested IDs", async () => {
  const fetcher = jest.fn().mockResolvedValue(chain);
  await reconcileAttestations(db, fetcher, { attestationIds: ["a"] });
  expect(findMany).toHaveBeenCalledWith({ where: { id: { in: ["a"] } } });
  expect(fetcher.mock.calls).toEqual([["a"]]);
});
it("schedules on the interval and stops when cleared", async () => {
  jest.useFakeTimers(); findMany.mockResolvedValue([]);
  const timer = scheduleReconciliationJob(db, { contractId: "CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAABSC4", rpcUrl: "http://localhost:8000", intervalMinutes: 1, runImmediately: false });
  expect(findMany).not.toHaveBeenCalled();
  await jest.advanceTimersByTimeAsync(60_000);
  expect(findMany).toHaveBeenCalledTimes(1);
  clearInterval(timer);
  await jest.advanceTimersByTimeAsync(120_000);
  expect(findMany).toHaveBeenCalledTimes(1);
});
