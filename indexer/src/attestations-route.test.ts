jest.mock("./metrics", () => ({
  getMetrics: jest.fn().mockResolvedValue(""),
}));

import { buildRestServer } from "./rest";

function makeAttestation(subject: string, id = "att-1") {
  return {
    id,
    issuer: "GISSUER",
    subject,
    claimType: "KYC_PASSED",
    timestamp: 1_700_000_000,
    expiration: null,
    isRevoked: false,
    revocationReason: null,
    metadata: null,
    imported: false,
    bridged: false,
    sourceChain: null,
    sourceTx: null,
    createdAt: new Date("2024-01-01T00:00:00.000Z"),
    updatedAt: new Date("2024-01-01T00:00:00.000Z"),
  };
}

describe("GET /attestations/:subject route regression", () => {
  const subject = "GSUBJECT123";

  it("returns attestations for the requested subject via real HTTP route", async () => {
    const findMany = jest.fn().mockResolvedValue([makeAttestation(subject)]);
    const app = buildRestServer({ attestation: { findMany } } as never);

    const response = await app.inject({
      method: "GET",
      url: `/attestations/${subject}`,
    });

    expect(response.statusCode).toBe(200);
    expect(findMany).toHaveBeenCalledWith({
      where: { subject },
      orderBy: { timestamp: "desc" },
    });

    const body = JSON.parse(response.body) as Array<{ subject: string }>;
    expect(body).toHaveLength(1);
    expect(body[0]?.subject).toBe(subject);
  });

  it("uses req.params.subject, not req.params.address", async () => {
    const findMany = jest.fn().mockResolvedValue([]);
    const app = buildRestServer({ attestation: { findMany } } as never);

    await app.inject({
      method: "GET",
      url: `/attestations/${subject}`,
    });

    const call = findMany.mock.calls[0]?.[0] as { where: { subject?: string; address?: string } };
    expect(call.where.subject).toBe(subject);
    expect(call.where).not.toHaveProperty("address");
  });

  it("filters by claim_type, issuer, and revoked query parameters", async () => {
    const findMany = jest.fn().mockResolvedValue([makeAttestation(subject)]);
    const app = buildRestServer({ attestation: { findMany } } as never);

    const response = await app.inject({
      method: "GET",
      url: `/attestations/${subject}?claim_type=KYC_PASSED&issuer=GISSUER&revoked=false`,
    });

    expect(response.statusCode).toBe(200);
    expect(findMany).toHaveBeenCalledWith(
      expect.objectContaining({
        where: {
          subject,
          claimType: "KYC_PASSED",
          issuer: "GISSUER",
          isRevoked: false,
        },
        orderBy: [{ timestamp: "desc" }, { id: "desc" }],
      }),
    );
  });

  it("filters revoked=true and rejects invalid revoked values with 400", async () => {
    const findMany = jest.fn().mockResolvedValue([]);
    const app = buildRestServer({ attestation: { findMany } } as never);

    const revokedTrue = await app.inject({
      method: "GET",
      url: `/attestations/${subject}?revoked=true`,
    });
    expect(revokedTrue.statusCode).toBe(200);
    expect(findMany).toHaveBeenCalledWith(
      expect.objectContaining({
        where: { subject, isRevoked: true },
      }),
    );

    const invalidRevoked = await app.inject({
      method: "GET",
      url: `/attestations/${subject}?revoked=maybe`,
    });
    expect(invalidRevoked.statusCode).toBe(400);
    expect(JSON.parse(invalidRevoked.body).error).toContain("revoked");
  });
});

describe("GET /subjects/:address/claims/:claim_type/valid", () => {
  it("rejects an expired attestation even when its expiration exceeds the ledger sequence", async () => {
    const nowSeconds = 1_700_000_000;
    const expiredExpiration = BigInt(nowSeconds - 1);
    const ledgerSequence = 1_000_000;
    expect(expiredExpiration).toBeGreaterThan(BigInt(ledgerSequence));

    const expiredAttestation = {
      ...makeAttestation("GSUBJECT123"),
      expiration: expiredExpiration,
    };
    const findFirst = jest.fn().mockImplementation(({ where }) => {
      const expirationFilter = where.OR?.find(
        (condition: { expiration: null | { gt: bigint } }) => condition.expiration !== null,
      );
      if (!expirationFilter || expiredExpiration > expirationFilter.expiration.gt) {
        return Promise.resolve(expiredAttestation);
      }
      return Promise.resolve(null);
    });
    const app = buildRestServer({ attestation: { findFirst } } as never);
    const nowSpy = jest.spyOn(Date, "now").mockReturnValue(nowSeconds * 1000);

    try {
      const response = await app.inject({
        method: "GET",
        url: "/subjects/GSUBJECT123/claims/KYC_PASSED/valid",
      });

      expect(response.statusCode).toBe(200);
      expect(JSON.parse(response.body)).toEqual({ valid: false });
      expect(findFirst).toHaveBeenCalledWith({
        where: {
          subject: "GSUBJECT123",
          claimType: "KYC_PASSED",
          isRevoked: false,
          OR: [
            { expiration: null },
            { expiration: { gt: BigInt(nowSeconds) } },
          ],
        },
      });
    } finally {
      nowSpy.mockRestore();
      await app.close();
    }
  });
});
