import { handleMsSign } from "./ms-sign";
function fixture(initial: string[] = ["issuer"]) {
  let proposal: any = { signers: initial, threshold: 2, finalized: false, signatureCount: initial.length };
  const db = { multisigProposal: {
    findUnique: jest.fn(async () => proposal),
    update: jest.fn(async ({ data }) => { proposal = { ...proposal, ...data }; return proposal; }),
  } };
  return { db, read: () => proposal, missing: () => { proposal = null; } };
}
it("accepts a realistic co-sign payload and finalizes at threshold", async () => {
  const f = fixture();
  await handleMsSign(f.db as any, "proposal-1", 2, "cosigner");
  expect(f.read()).toMatchObject({ signers: ["issuer", "cosigner"], signatureCount: 2, finalized: true });
});
it("does not duplicate signers on replay", async () => {
  const f = fixture();
  await handleMsSign(f.db as any, "proposal-1", 2, "cosigner");
  await handleMsSign(f.db as any, "proposal-1", 2, "cosigner");
  expect(f.read().signers).toEqual(["issuer", "cosigner"]);
});
it("skips out-of-order co-signs for a missing proposal", async () => {
  const f = fixture(); f.missing();
  await expect(handleMsSign(f.db as any, "missing", 1, "cosigner")).resolves.toBeUndefined();
  expect(f.db.multisigProposal.update).not.toHaveBeenCalled();
});
it("keeps a proposal pending below threshold", async () => {
  const f = fixture([]);
  await handleMsSign(f.db as any, "proposal-1", 1, "cosigner");
  expect(f.read().finalized).toBe(false);
});
