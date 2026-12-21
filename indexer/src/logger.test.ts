import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const ENV_KEY = "LOG_SAMPLE_RATE";

type LoggerModule = typeof import("./logger");

async function loadLogger(): Promise<LoggerModule> {
  vi.resetModules();
  return import("./logger");
}

function captureConsole() {
  const info = vi.spyOn(console, "info").mockImplementation(() => {});
  const warn = vi.spyOn(console, "warn").mockImplementation(() => {});
  const error = vi.spyOn(console, "error").mockImplementation(() => {});
  const log = vi.spyOn(console, "log").mockImplementation(() => {});
  const debug = vi.spyOn(console, "debug").mockImplementation(() => {});
  return { info, warn, error, log, debug };
}

describe("logger LOG_SAMPLE_RATE", () => {
  let originalEnv: string | undefined;

  beforeEach(() => {
    originalEnv = process.env[ENV_KEY];
    delete process.env[ENV_KEY];
  });

  afterEach(() => {
    if (originalEnv === undefined) {
      delete process.env[ENV_KEY];
    } else {
      process.env[ENV_KEY] = originalEnv;
    }
    vi.restoreAllMocks();
    vi.resetModules();
  });

  it("defaults to 100% sampling and emits all info logs when LOG_SAMPLE_RATE is unset", async () => {
    const spies = captureConsole();
    const logger = await loadLogger();

    const total = 200;
    for (let i = 0; i < total; i++) {
      logger.info(`default-info-${i}`);
    }

    expect(spies.info).toHaveBeenCalledTimes(total);
  });

  it("samples out info logs when LOG_SAMPLE_RATE is below 100%", async () => {
    process.env[ENV_KEY] = "10";
    const spies = captureConsole();
    const logger = await loadLogger();

    const total = 500;
    for (let i = 0; i < total; i++) {
      logger.info(`sampled-info-${i}`);
    }

    const emitted = spies.info.mock.calls.length;
    expect(emitted).toBeGreaterThan(0);
    expect(emitted).toBeLessThan(total);
  });

  it("never samples out warn and error logs regardless of the rate", async () => {
    process.env[ENV_KEY] = "0";
    const spies = captureConsole();
    const logger = await loadLogger();

    const total = 100;
    for (let i = 0; i < total; i++) {
      logger.warn(`warn-${i}`);
      logger.error(`error-${i}`);
    }

    expect(spies.warn).toHaveBeenCalledTimes(total);
    expect(spies.error).toHaveBeenCalledTimes(total);
  });

  it("drops emitted info lines roughly in proportion to the configured rate under high throughput", async () => {
    const ratePercent = 25;
    process.env[ENV_KEY] = String(ratePercent);
    const spies = captureConsole();
    const logger = await loadLogger();

    const total = 4000;
    for (let i = 0; i < total; i++) {
      logger.info(`throughput-info-${i}`);
    }

    const emitted = spies.info.mock.calls.length;
    const expected = (total * ratePercent) / 100;
    // Generous statistical bounds to avoid flakiness while still verifying
    // the emitted count scales with the configured rate.
    const lower = expected * 0.5;
    const upper = expected * 1.5;

    expect(emitted).toBeGreaterThanOrEqual(lower);
    expect(emitted).toBeLessThanOrEqual(upper);
  });
});