import { ApolloServer } from '@apollo/server';
import { makeExecutableSchema } from '@graphql-tools/schema';
import { describe, expect, it, vi } from 'vitest';
import { createGraphqlHttpHandler } from './graphql-server';
import type { GraphqlContext } from './graphql-server';

const typeDefs = /* GraphQL */ `
  type Query {
    hello: String
    node: Node
  }

  type Node {
    id: ID!
    child: Node
    name: String
  }
`;

const resolvers = {
  Query: {
    hello: () => 'world',
    node: () => ({ id: '1', name: 'root', child: { id: '2', name: 'child', child: null } }),
  },
  Node: {
    child: (parent: { child?: unknown }) => parent.child ?? null,
  },
};

const schema = makeExecutableSchema({ typeDefs, resolvers });

const buildContext = async (): Promise<GraphqlContext> => ({}) as GraphqlContext;

function createMockReq(body: unknown) {
  return {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body,
    on: vi.fn(),
  } as unknown as Parameters<ReturnType<typeof createGraphqlHttpHandler>>[0];
}

function createMockRes() {
  const res = {
    statusCode: 200,
    headers: {} as Record<string, string>,
    body: undefined as unknown,
    setHeader: vi.fn((name: string, value: string) => {
      res.headers[name.toLowerCase()] = value;
    }),
    getHeader: vi.fn((name: string) => res.headers[name.toLowerCase()]),
    end: vi.fn((chunk?: unknown) => {
      if (chunk !== undefined) {
        res.body = typeof chunk === 'string' ? JSON.parse(chunk) : chunk;
      }
    }),
    write: vi.fn(),
    status: vi.fn((code: number) => {
      res.statusCode = code;
      return res;
    }),
    json: vi.fn((payload: unknown) => {
      res.body = payload;
      return res;
    }),
  };
  return res as unknown as Parameters<ReturnType<typeof createGraphqlHttpHandler>>[1] & {
    statusCode: number;
    body: unknown;
  };
}

async function executeQuery(
  query: string,
  options: { maxDepth?: number; maxComplexity?: number } = {},
) {
  const apollo = new ApolloServer<GraphqlContext>({
    schema,
    introspection: true,
  });
  await apollo.start();

  const handler = createGraphqlHttpHandler({
    apollo,
    schema,
    maxDepth: options.maxDepth,
    maxComplexity: options.maxComplexity,
    buildContext,
  });

  const req = createMockReq({ query });
  const res = createMockRes();

  await handler(req, res);

  await apollo.stop();

  return res;
}

function getErrors(res: { body: unknown }): Array<{ message: string }> {
  const body = res.body as { errors?: Array<{ message: string }> } | undefined;
  return body?.errors ?? [];
}

describe('GraphQL depth and complexity limiting', () => {
  it('allows a shallow query', async () => {
    const res = await executeQuery('{ hello }', { maxDepth: 5, maxComplexity: 100 });

    expect(getErrors(res)).toHaveLength(0);
    expect(res.body).toMatchObject({ data: { hello: 'world' } });
  });

  it('rejects a query deeper than maxDepth', async () => {
    const deepQuery = '{ node { child { child { child { id } } } } }';

    const res = await executeQuery(deepQuery, { maxDepth: 2, maxComplexity: 100 });

    const errors = getErrors(res);
    expect(errors.length).toBeGreaterThan(0);
    expect(errors.map((e) => e.message).join(' ')).toMatch(/depth/i);
  });

  it('allows the same deep query when maxDepth is raised', async () => {
    const deepQuery = '{ node { child { child { child { id } } } } }';

    const res = await executeQuery(deepQuery, { maxDepth: 10, maxComplexity: 100 });

    expect(getErrors(res)).toHaveLength(0);
    expect(res.body).toMatchObject({
      data: {
        node: {
          child: {
            child: {
              child: { id: '2' },
            },
          },
        },
      },
    });
  });

  it('rejects a query over the complexity limit with a clear error', async () => {
    const complexQuery = '{ node { id name child { id name child { id name } } } }';

    const res = await executeQuery(complexQuery, { maxDepth: 10, maxComplexity: 1 });

    const errors = getErrors(res);
    expect(errors.length).toBeGreaterThan(0);
    expect(errors.map((e) => e.message).join(' ')).toMatch(/complexity/i);
  });
});