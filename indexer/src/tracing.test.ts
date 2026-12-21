import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const mockStart = vi.fn();
const mockShutdown = vi.fn();
const mockNodeSDK = vi.fn();

vi.mock('@opentelemetry/sdk-node', () => ({
  NodeSDK: vi.fn().mockImplementation((config: unknown) => {
    mockNodeSDK(config);
    return {
      start: mockStart,
      shutdown: mockShutdown,
    };
  }),
}));

vi.mock('@opentelemetry/exporter-trace-otlp-http', () => ({
  OTLPTraceExporter: vi.fn().mockImplementation((config: unknown) => ({ config })),
}));

vi.mock('@opentelemetry/resources', () => ({
  resourceFromAttributes: vi.fn().mockImplementation((attrs: unknown) => ({ attrs })),
}));

vi.mock('@opentelemetry/semantic-conventions', () => ({
  ATTR_SERVICE_NAME: 'service.name',
}));

describe('tracing', () => {
  const originalEnv = process.env.OTEL_EXPORTER_OTLP_ENDPOINT;

  beforeEach(() => {
    vi.resetModules();
    vi.clearAllMocks();
    delete process.env.OTEL_EXPORTER_OTLP_ENDPOINT;
  });

  afterEach(() => {
    if (originalEnv === undefined) {
      delete process.env.OTEL_EXPORTER_OTLP_ENDPOINT;
    } else {
      process.env.OTEL_EXPORTER_OTLP_ENDPOINT = originalEnv;
    }
    vi.resetModules();
  });

  describe('getTracer', () => {
    it('returns a tracer that can start and end a span', async () => {
      const { getTracer } = await import('./tracing');

      const tracer = getTracer();
      expect(tracer).toBeDefined();

      const span = tracer.startSpan('test-span');
      expect(span).toBeDefined();
      expect(() => span.end()).not.toThrow();
    });

    it('returns a usable tracer on repeated calls', async () => {
      const { getTracer } = await import('./tracing');

      const tracer1 = getTracer();
      const tracer2 = getTracer();

      expect(tracer1).toBeDefined();
      expect(tracer2).toBeDefined();

      const span1 = tracer1.startSpan('first-span');
      expect(() => span1.end()).not.toThrow();

      const span2 = tracer2.startSpan('second-span');
      expect(() => span2.end()).not.toThrow();
    });
  });

  describe('initTracing', () => {
    it('is a no-op when OTEL_EXPORTER_OTLP_ENDPOINT is unset', async () => {
      const { initTracing } = await import('./tracing');

      initTracing();

      expect(mockNodeSDK).not.toHaveBeenCalled();
      expect(mockStart).not.toHaveBeenCalled();
    });

    it('starts the NodeSDK when OTEL_EXPORTER_OTLP_ENDPOINT is set', async () => {
      process.env.OTEL_EXPORTER_OTLP_ENDPOINT = 'http://localhost:4318/v1/traces';

      const { initTracing } = await import('./tracing');

      initTracing();

      expect(mockNodeSDK).toHaveBeenCalledTimes(1);
      expect(mockStart).toHaveBeenCalledTimes(1);
    });
  });

  describe('shutdownTracing', () => {
    it('resolves when tracing was never started', async () => {
      const { shutdownTracing } = await import('./tracing');

      await expect(shutdownTracing()).resolves.toBeUndefined();
      expect(mockShutdown).not.toHaveBeenCalled();
    });
  });
});