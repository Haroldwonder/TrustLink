import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest';
import Fastify, { FastifyInstance } from 'fastify';
import { buildRestServer } from './rest-server.js';
import { PrismaClient } from '@prisma/client';

// Mock the PrismaClient so we can control query results and inspect calls.
const mockFindMany = vi.fn();
const mockCount = vi.fn();

const mockPrisma = {
  attestation: {
    findMany: mockFindMany,
    count: mockCount,
  },
} as unknown as PrismaClient;

// Helper to build a CSV row matching the export format.
function makeAttestation(overrides: Record<string, unknown> = {}) {
  return {
    id: 'att-1',
    issuer: 'GABC',
    subject: 'GDEF',
    claimType: 'github',
    claimData: '{"username":"alice"}',
    signature: 'sig',
    createdAt: new Date('2024-01-01T00:00:00.000Z'),
    ...overrides,
  };
}

describe('GET /export/attestations', () => {
  let app: FastifyInstance;
  const originalEnv = { ...process.env };

  beforeEach(async () => {
    vi.clearAllMocks();
    process.env = { ...originalEnv };
    delete process.env.GRAPHQL_API_KEYS;
    delete process.env.EXPORT_MAX_RANGE_SECONDS;
    delete process.env.EXPORT_MAX_ROWS;
    delete process.env.EXPORT_BATCH_SIZE;

    app = await buildRestServer({ prisma: mockPrisma });
  });

  afterEach(async () => {
    await app.close();
    process.env = { ...originalEnv };
  });

  it('requires authorization when API keys are configured', async () => {
    process.env.GRAPHQL_API_KEYS = 'secret-key';

    const unauthorized = await app.inject({
      method: 'GET',
      url: '/export/attestations',
    });
    expect(unauthorized.statusCode).toBe(401);

    mockFindMany.mockResolvedValue([]);
    mockCount.mockResolvedValue(0);

    const authorized = await app.inject({
      method: 'GET',
      url: '/export/attestations',
      headers: { 'x-api-key': 'secret-key' },
    });
    expect(authorized.statusCode).toBe(200);
  });

  it('streams a filtered CSV in batches', async () => {
    process.env.EXPORT_BATCH_SIZE = '2';

    const rows = [
      makeAttestation({ id: 'att-1' }),
      makeAttestation({ id: 'att-2' }),
      makeAttestation({ id: 'att-3' }),
    ];

    // Simulate cursor pagination: first call returns 2 rows, second returns 1.
    mockFindMany
      .mockResolvedValueOnce(rows.slice(0, 2))
      .mockResolvedValueOnce(rows.slice(2))
      .mockResolvedValue([]);
    mockCount.mockResolvedValue(rows.length);

    const response = await app.inject({
      method: 'GET',
      url: '/export/attestations?issuer=GABC&subject=GDEF&claim_type=github&from=2024-01-01T00:00:00.000Z&to=2024-01-02T00:00:00.000Z',
    });

    expect(response.statusCode).toBe(200);
    expect(response.headers['content-type']).toContain('text/csv');

    const lines = response.body.trim().split('\n');
    // Header + 3 rows
    expect(lines.length).toBe(4);
    expect(lines[0]).toContain('id');
    expect(lines[0]).toContain('issuer');
    expect(lines[0]).toContain('subject');
    expect(lines[0]).toContain('claimType');
    expect(response.body).toContain('att-1');
    expect(response.body).toContain('att-2');
    expect(response.body).toContain('att-3');

    // Cursor pagination: findMany called more than once.
    expect(mockFindMany.mock.calls.length).toBeGreaterThan(1);

    // Verify filters were passed.
    const firstCallArgs = mockFindMany.mock.calls[0][0];
    expect(firstCallArgs.where).toMatchObject({
      issuer: 'GABC',
      subject: 'GDEF',
      claimType: 'github',
    });
    expect(firstCallArgs.where.createdAt).toBeDefined();
  });

  it('returns 400 when from > to', async () => {
    const response = await app.inject({
      method: 'GET',
      url: '/export/attestations?from=2024-01-02T00:00:00.000Z&to=2024-01-01T00:00:00.000Z',
    });

    expect(response.statusCode).toBe(400);
  });

  it('returns 400 when the range exceeds EXPORT_MAX_RANGE_SECONDS', async () => {
    process.env.EXPORT_MAX_RANGE_SECONDS = '60';

    const response = await app.inject({
      method: 'GET',
      url: '/export/attestations?from=2024-01-01T00:00:00.000Z&to=2024-01-02T00:00:00.000Z',
    });

    expect(response.statusCode).toBe(400);
  });

  it('returns 400 when the row count exceeds EXPORT_MAX_ROWS', async () => {
    process.env.EXPORT_MAX_ROWS = '2';

    mockCount.mockResolvedValue(5);
    mockFindMany.mockResolvedValue([]);

    const response = await app.inject({
      method: 'GET',
      url: '/export/attestations',
    });

    expect(response.statusCode).toBe(400);
  });
});