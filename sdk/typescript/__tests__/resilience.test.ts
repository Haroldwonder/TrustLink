import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { CircuitBreaker, withRetry } from "../src/resilience";

describe("resilience", () => {
  beforeEach(() => { vi.useFakeTimers(); });
  afterEach(() => { vi.useRealTimers(); });
  it("opens, half-opens, and resets on recovery", () => {
    const breaker = new CircuitBreaker({ failureThreshold: 2, resetTimeoutMs: 100 });
    expect(breaker.getState()).toBe("closed");
    breaker.recordFailure();
    expect(breaker.isOpen()).toBe(false);
    breaker.recordFailure();
    expect(breaker.isOpen()).toBe(true);
    vi.advanceTimersByTime(100);
    expect(breaker.isOpen()).toBe(false);
    expect(breaker.getState()).toBe("half-open");
    breaker.recordSuccess();
    expect(breaker.getState()).toBe("closed");
    breaker.recordFailure();
    expect(breaker.isOpen()).toBe(false);
  });
  it("returns on first success", async () => {
    const fn = vi.fn().mockResolvedValue(7);
    await expect(withRetry(fn)).resolves.toBe(7);
    expect(fn).toHaveBeenCalledTimes(1);
  });
  it("retries then records recovery", async () => {
    const breaker = new CircuitBreaker();
    const success = vi.spyOn(breaker, "recordSuccess");
    const fn = vi.fn().mockRejectedValueOnce(new Error("offline")).mockResolvedValue(7);
    const pending = withRetry(fn, { initialDelayMs: 10, jitter: 0 }, breaker);
    const assertion = expect(pending).resolves.toBe(7);
    await vi.runAllTimersAsync();
    await assertion;
    expect(fn).toHaveBeenCalledTimes(2);
    expect(success).toHaveBeenCalledTimes(1);
  });
  it("throws the final error after all attempts", async () => {
    const error = new Error("last");
    const fn = vi.fn().mockRejectedValue(error);
    const assertion = expect(withRetry(fn, { maxAttempts: 3, initialDelayMs: 10, jitter: 0 })).rejects.toBe(error);
    await vi.runAllTimersAsync();
    await assertion;
    expect(fn).toHaveBeenCalledTimes(3);
  });
  it("rejects immediately while the breaker is open", async () => {
    const breaker = new CircuitBreaker({ failureThreshold: 1 });
    breaker.recordFailure();
    const fn = vi.fn();
    await expect(withRetry(fn, {}, breaker)).rejects.toThrow("Circuit breaker is open");
    expect(fn).not.toHaveBeenCalled();
  });
});
