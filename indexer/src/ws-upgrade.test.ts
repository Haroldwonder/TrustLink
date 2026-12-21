import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest';
import type { IncomingMessage } from 'http';
import type { Duplex } from 'stream';
import { WebSocketServer } from 'ws';
import { createGraphqlUpgradeHandler } from './graphql-server';

function createMockSocket() {
  const socket = {
    write: vi.fn(),
    destroy: vi.fn(),
    end: vi.fn(),
  };
  return socket;
}

function createMockRequest(url: string, headers: Record<string, string> = {}) {
  return {
    url,
    headers,
    method: 'GET',
  } as unknown as IncomingMessage;
}

describe('createGraphqlUpgradeHandler', () => {
  const originalApiKeys = process.env.GRAPHQL_API_KEYS;

  beforeEach(() => {
    delete process.env.GRAPHQL_API_KEYS;
  });

  afterEach(() => {
    if (originalApiKeys === undefined) {
      delete process.env.GRAPHQL_API_KEYS;
    } else {
      process.env.GRAPHQL_API_KEYS = originalApiKeys;
    }
  });

  it('routes /graphql upgrades to the WebSocketServer without destroying the socket', () => {
    const wsServer = new WebSocketServer({ noServer: true });
    const handleUpgradeSpy = vi
      .spyOn(wsServer, 'handleUpgrade')
      .mockImplementation(() => undefined);

    const handler = createGraphqlUpgradeHandler(wsServer);
    const socket = createMockSocket();
    const request = createMockRequest('/graphql');

    handler(request, socket as unknown as Duplex, Buffer.alloc(0));

    expect(handleUpgradeSpy).toHaveBeenCalledTimes(1);
    expect(handleUpgradeSpy.mock.calls[0][0]).toBe(request);
    expect(handleUpgradeSpy.mock.calls[0][1]).toBe(socket);
    expect(socket.destroy).not.toHaveBeenCalled();

    wsServer.close();
  });

  it('responds with 404 and destroys the socket for unknown paths', () => {
    const wsServer = new WebSocketServer({ noServer: true });
    const handleUpgradeSpy = vi
      .spyOn(wsServer, 'handleUpgrade')
      .mockImplementation(() => undefined);

    const handler = createGraphqlUpgradeHandler(wsServer);
    const socket = createMockSocket();
    const request = createMockRequest('/nope');

    handler(request, socket as unknown as Duplex, Buffer.alloc(0));

    expect(handleUpgradeSpy).not.toHaveBeenCalled();
    expect(socket.write).toHaveBeenCalled();
    const written = String(socket.write.mock.calls[0][0]);
    expect(written).toContain('404');
    expect(socket.destroy).toHaveBeenCalled();

    wsServer.close();
  });

  it('rejects upgrades to / and /graphql/ (trailing slash)', () => {
    const wsServer = new WebSocketServer({ noServer: true });
    const handleUpgradeSpy = vi
      .spyOn(wsServer, 'handleUpgrade')
      .mockImplementation(() => undefined);

    const handler = createGraphqlUpgradeHandler(wsServer);

    for (const path of ['/', '/graphql/']) {
      const socket = createMockSocket();
      const request = createMockRequest(path);

      handler(request, socket as unknown as Duplex, Buffer.alloc(0));

      expect(handleUpgradeSpy).not.toHaveBeenCalled();
      expect(socket.destroy).toHaveBeenCalled();
    }

    wsServer.close();
  });

  it('responds with 401 and destroys the socket for unauthorized /graphql upgrades when GRAPHQL_API_KEYS is set', () => {
    process.env.GRAPHQL_API_KEYS = 'secret-key';

    const wsServer = new WebSocketServer({ noServer: true });
    const handleUpgradeSpy = vi
      .spyOn(wsServer, 'handleUpgrade')
      .mockImplementation(() => undefined);

    const handler = createGraphqlUpgradeHandler(wsServer);
    const socket = createMockSocket();
    const request = createMockRequest('/graphql', { 'x-api-key': 'wrong-key' });

    handler(request, socket as unknown as Duplex, Buffer.alloc(0));

    expect(handleUpgradeSpy).not.toHaveBeenCalled();
    expect(socket.write).toHaveBeenCalled();
    const written = String(socket.write.mock.calls[0][0]);
    expect(written).toContain('401');
    expect(socket.destroy).toHaveBeenCalled();

    wsServer.close();
  });

  it('accepts /graphql upgrades with a valid x-api-key when GRAPHQL_API_KEYS is set', () => {
    process.env.GRAPHQL_API_KEYS = 'secret-key';

    const wsServer = new WebSocketServer({ noServer: true });
    const handleUpgradeSpy = vi
      .spyOn(wsServer, 'handleUpgrade')
      .mockImplementation(() => undefined);

    const handler = createGraphqlUpgradeHandler(wsServer);
    const socket = createMockSocket();
    const request = createMockRequest('/graphql', { 'x-api-key': 'secret-key' });

    handler(request, socket as unknown as Duplex, Buffer.alloc(0));

    expect(handleUpgradeSpy).toHaveBeenCalledTimes(1);
    expect(socket.destroy).not.toHaveBeenCalled();

    wsServer.close();
  });
});