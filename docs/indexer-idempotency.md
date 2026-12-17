# Indexer replay, checkpoints, and idempotency

The RPC/indexer boundary can deliver an event more than once after retries,
restarts, or a backfill. The current implementation has idempotent **parts**; it
does not provide exactly-once processing or a universal event-ID deduplication
gate. This guide describes [`indexer/src/indexer.ts`](../indexer/src/indexer.ts),
[`ms-sign.ts`](../indexer/src/ms-sign.ts), and the
[Prisma schema](../indexer/prisma/schema.prisma) as they exist today.

## Keys: event identity versus entity identity

RPC events carry an `id` (and paging information). The fallback processing
partition uses `misc:${ledger}:${event.id}`, falling back to a random component
when no ID is present. That key groups work **in memory**; it is not a stored
deduplication record. There is no unique processed-event-ID table in the current
schema.

Most handlers instead derive database keys from event **payloads**:

| Event/entity | Database key and write behavior |
| --- | --- |
| `created`, `imported`, `bridged` | `data[0]` is the contract's deterministic attestation ID; `attestation.upsert({where: {id}})` creates one entity row and updates selected fields on replay |
| Issuer lifecycle | Issuer address, usually from `topic[1]`; issuer records are upserted by `address` |
| `ms_prop` | Proposal ID from `data[0]`; upsert preserves an existing proposal with `update: {}` |
| `ms_sign` | Proposal ID selects the existing row; the handler sets the event's signature count and appends a signer only if not already present |
| Attestation requests | Request ID selects the row; request creation uses an upsert and terminal transitions use `updateMany` with a `PENDING` condition |
| Whitelist entries | Compound `issuer_subject` key; repeated additions target the same pair |
| `revoked` | Attestation ID selects the row; `isRevoked` is set to `true`, rather than toggled |

An upsert prevents duplicate **entity rows**, not duplicate side effects. Creation
and revocation handlers can append additional `AuditEntry` rows, increment
Prometheus counters again, and send webhook/subscription notifications again.
`RawEvent` and dead-letter IDs are generated IDs, not unique RPC event IDs. There
is also no transaction combining all handler side effects with the checkpoint.

Do not use replayed metrics as a count of unique events. Webhook consumers should
make their own business operations idempotent, and distinguish a state update
from a newly observed notification.

## Ordering and checkpoints

`processRange` requests events with `PAGE_LIMIT = 200` and follows paging cursors.
It groups dependent attestation events by attestation ID, multisig events by
proposal ID, and issuer events by issuer address. Each partition is processed
sequentially while different partitions may run concurrently (configured with
`EVENT_CONCURRENCY`, default 8).

The persistent checkpoint is a singleton row, `Checkpoint(id = 1, ledger)`,
containing the last consumed **ledger number**. It does not persist a paging
token, despite a cursor-related comment in the processing loop. On startup,
`START_LEDGER` overrides this checkpoint; otherwise processing resumes from
`checkpoint.ledger + 1`, with the genesis fallback used when no row exists.

The checkpoint is written after partition tasks finish. A crash after a handler
write but before the checkpoint can replay that work. A handler error is routed
to the dead-letter path and processing continues, so checkpoint advancement alone
does not prove every event succeeded.

There are important replay limits: the paging loop currently stops when the last
page reaches the target ledger even if the page is full. Do not assume it drains
all events from a heavily populated final ledger. Older creation/renewal events
can also overwrite some newer entity fields when replayed into a live database.
For example, replaying `ms_sign` is signer-deduplicated but can set an older
signature count. Entity-key upserts are not an ordering or freshness check.

## Dead-letter handling

`routeToDeadLetter` attempts to create an `EventDeadLetter` row in
`event_dead_letters` with the ledger, contract, topics, decoded data, error/stack,
attempt count, and `PENDING` status. The schema also defines `RETRYING` and
`RESOLVED` for a retry lifecycle. A second failure can create another row for the
same RPC event; the schema does not enforce event-ID uniqueness.

Inspect and fix the underlying handler/data failure before retrying. The writer
can itself fail (for example, while serializing a value containing `bigint`);
that failure is logged and swallowed. Monitor both processing and dead-letter
write errors, rather than assuming the table captures every failed event.

The schema comments describe a reprocessing endpoint, but the current REST
implementation does not expose a general event-dead-letter retry route. Changing
a status in the database alone does not execute a retry. Preserve the original
event identity and ordering when implementing or operating a replay tool.

## Backfilling an already indexed range safely

1. Identify the deployment, contract ID, start/end ledgers, and RPC history
   availability. Take a database backup and record the checkpoint and unresolved
   dead letters before changing anything.
2. Prefer a separate database/indexer instance for historical reconstruction.
   Do not run a second writer against the production database with an older
   `START_LEDGER` and assume the upserts preserve current state.
3. Configure the isolated instance's `START_LEDGER` for the desired start.
   Startup backfill runs to the observed tip, then live polling starts; there is
   no built-in finite end-ledger/backfill-only switch. An operationally bounded
   replay therefore needs supervision or a dedicated range tool.
4. Isolate external effects too: prevent replay from sending production webhooks
   or subscription notifications. There is no general `DRY_RUN` environment
   switch in this path. Use isolated webhook configuration and infrastructure,
   rather than inventing an unsupported flag.
5. Inspect coverage at page/ledger boundaries, dead letters, entity counts, and
   sampled state against the contract. The scheduled
   [reconciliation implementation](../indexer/src/reconciliation.ts) detects
   drift; it does not automatically repair rows or prove full event coverage.
6. Plan and review any data replacement/merge before touching production. Keep
   the original backup and checkpoint for rollback. If an in-place replay is
   unavoidable, stop the existing writer first and account for duplicate audits,
   metrics, and notifications explicitly.

See [monitoring.md](monitoring.md) for observing the running indexer. Stronger
exactly-once guarantees would require persistent event IDs, atomic state/event
writes, and coordinated external delivery; the current code must not be
documented as already providing them.
