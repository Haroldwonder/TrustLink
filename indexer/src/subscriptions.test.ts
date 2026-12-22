jest.mock("ioredis", () => jest.fn().mockImplementation(() => ({})));
jest.mock("graphql-redis-subscriptions", () => ({ RedisPubSub: require("graphql-subscriptions").PubSub }));
import { buildResolvers, pubsub, ATTESTATION_CREATED, ATTESTATION_REVOKED, ISSUER_REGISTERED } from "./graphql";
const subscriptions = buildResolvers({} as any).Subscription;

it.each([
  ["onAttestationCreated", ATTESTATION_CREATED],
  ["onAttestationRevoked", ATTESTATION_REVOKED],
  ["onIssuerRegistered", ISSUER_REGISTERED],
])("delivers %s and stops after unsubscribe", async (field, topic) => {
  const resolver = subscriptions[field as keyof typeof subscriptions];
  const iterator = resolver.subscribe(null, {}) as AsyncIterableIterator<any>;
  const next = iterator.next();
  const data = { id: "a", issuer: "issuer", subject: "subject", claimType: "KYC" };
  await pubsub.publish(topic, { [field]: data });
  expect((await next).value).toEqual({ [field]: data });
  await iterator.return?.();
  await pubsub.publish(topic, { [field]: data });
  expect((await iterator.next()).done).toBe(true);
});

it.each([{ subject: "subject" }, { issuer: "issuer" }, { claimType: "KYC" }, { subject: "subject", issuer: "issuer", claimType: "KYC" }])("filters creation with %j", async (filters) => {
  const iterator = subscriptions.onAttestationCreated.subscribe(null, filters) as AsyncIterableIterator<any>;
  const next = iterator.next();
  await pubsub.publish(ATTESTATION_CREATED, { onAttestationCreated: { subject: "wrong", issuer: "wrong", claimType: "wrong" } });
  const expected = { subject: "subject", issuer: "issuer", claimType: "KYC" };
  await pubsub.publish(ATTESTATION_CREATED, { onAttestationCreated: expected });
  expect((await next).value).toEqual({ onAttestationCreated: expected });
  await iterator.return?.();
});
