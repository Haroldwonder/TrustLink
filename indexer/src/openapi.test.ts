import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest';
import type { FastifyInstance } from 'fastify';

// Mock PrismaClient before importing the server
vi.mock('@prisma/client', () => {
  class MockPrismaClient {
    $connect = vi.fn().mockResolvedValue(undefined);
    $disconnect = vi.fn().mockResolvedValue(undefined);
    attestation = {
      findMany: vi.fn().mockResolvedValue([]),
      findUnique: vi.fn().mockResolvedValue(null),
      count: vi.fn().mockResolvedValue(0),
    };
    issuer = {
      findMany: vi.fn().mockResolvedValue([]),
      findUnique: vi.fn().mockResolvedValue(null),
    };
    subject = {
      findMany: vi.fn().mockResolvedValue([]),
      findUnique: vi.fn().mockResolvedValue(null),
    };
    $queryRaw = vi.fn().mockResolvedValue([{ '?column?': 1 }]);
  }
  return { PrismaClient: MockPrismaClient };
});

import { buildRestServer } from './server';

describe('OpenAPI spec and /version endpoint', () => {
  let app: FastifyInstance;
  const originalContractId = process.env.CONTRACT_ID;
  const originalNetwork = process.env.NETWORK;

  beforeAll(async () => {
    process.env.CONTRACT_ID = 'CDTESTCONTRACTID';
    process.env.NETWORK = 'testnet';
    app = await buildRestServer();
    await app.ready();
  });

  afterAll(async () => {
    await app.close();
    if (originalContractId === undefined) {
      delete process.env.CONTRACT_ID;
    } else {
      process.env.CONTRACT_ID = originalContractId;
    }
    if (originalNetwork === undefined) {
      delete process.env.NETWORK;
    } else {
      process.env.NETWORK = originalNetwork;
    }
  });

  it('serves a valid OpenAPI 3 document at /docs/openapi.json', async () => {
    const res = await app.inject({
      method: 'GET',
      url: '/docs/openapi.json',
    });

    expect(res.statusCode).toBe(200);
    const spec = res.json();

    expect(typeof spec.openapi).toBe('string');
    expect(spec.openapi.startsWith('3.')).toBe(true);
    expect(spec.info).toBeDefined();
    expect(typeof spec.info.title).toBe('string');
    expect(spec.info.title.length).toBeGreaterThan(0);
    expect(spec.paths).toBeDefined();
    expect(typeof spec.paths).toBe('object');
  });

  it('documents the main routes', async () => {
    const res = await app.inject({
      method: 'GET',
      url: '/docs/openapi.json',
    });

    expect(res.statusCode).toBe(200);
    const spec = res.json();
    const paths = spec.paths as Record<string, unknown>;

    const expectedPaths = [
      '/attestations/{subject}',
      '/issuers/{address}/attestations',
      '/subjects/{address}/claims/{claim_type}/valid',
      '/export/attestations',
      '/version',
      '/health',
    ];

    for (const p of expectedPaths) {
      expect(paths[p], `expected path ${p} to be documented`).toBeDefined();
    }
  });

  it('defines a schema for each documented path parameter', async () => {
    const res = await app.inject({
      method: 'GET',
      url: '/docs/openapi.json',
    });

    expect(res.statusCode).toBe(200);
    const spec = res.json();
    const paths = spec.paths as Record<
      string,
      Record<string, { parameters?: Array<{ name: string; in: string; schema?: unknown }> }>
    >;

    for (const [pathKey, pathItem] of Object.entries(paths)) {
      const paramNames = Array.from(pathKey.matchAll(/\{([^}]+)\}/g)).map((m) => m[1]);
      if (paramNames.length === 0) continue;

      for (const [method, operation] of Object.entries(pathItem)) {
        if (!operation || typeof operation !== 'object') continue;
        if (!['get', 'post', 'put', 'patch', 'delete'].includes(method.toLowerCase())) continue;

        const params = operation.parameters ?? [];
        for (const paramName of paramNames) {
          const param = params.find((p) => p.in === 'path' && p.name === paramName);
          expect(
            param,
            `expected path parameter "${paramName}" on ${method.toUpperCase()} ${pathKey}`
          ).toBeDefined();
          expect(
            param?.schema,
            `expected schema for path parameter "${paramName}" on ${method.toUpperCase()} ${pathKey}`
          ).toBeDefined();
        }
      }
    }
  });

  it('serves Swagger UI at /docs', async () => {
    const res = await app.inject({
      method: 'GET',
      url: '/docs',
    });

    expect(res.statusCode).toBe(200);
    expect(res.headers['content-type']).toContain('text/html');
    expect(res.body).toContain('swagger-ui');
  });

  it('returns version, contractId and network from /version', async () => {
    const res = await app.inject({
      method: 'GET',
      url: '/version',
    });

    expect(res.statusCode).toBe(200);
    const body = res.json();

    expect(body).toHaveProperty('version');
    expect(typeof body.version).toBe('string');
    expect(body.version.length).toBeGreaterThan(0);

    expect(body).toHaveProperty('contractId');
    expect(body.contractId).toBe('CDTESTCONTRACTID');

    expect(body).toHaveProperty('network');
    expect(body.network).toBe('testnet');
  });
});