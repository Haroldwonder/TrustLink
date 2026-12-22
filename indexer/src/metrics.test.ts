it("registers every metric with a unique name in a fresh registry", async () => {
  jest.resetModules();
  const { register } = require("prom-client");
  register.clear();
  // Duplicate registration throws while the production module is imported.
  expect(() => require("./metrics")).not.toThrow();
  const metrics = await register.getMetricsAsJSON();
  const names = metrics.map((metric: { name: string }) => metric.name);
  expect(names.length).toBeGreaterThan(0);
  expect(new Set(names).size).toBe(names.length);
  register.clear();
});
