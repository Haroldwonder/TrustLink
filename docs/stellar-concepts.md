# Stellar and Soroban concepts used by TrustLink

TrustLink is a Rust smart contract compiled to WebAssembly and deployed on
Stellar's Soroban platform. The contract is the authority for attestations; the
indexer and SDKs provide convenient ways to read and invoke it.

## Accounts and addresses

An account address starts with `G` and identifies a Stellar account controlled by
its configured signers. A contract address starts with `C` and identifies a
deployed contract, not an account keypair. Both are represented by the SDK's
`Address` type. A contract address has no corresponding secret key: its contract
logic controls authorization. Secret signing keys must stay outside source code,
logs, browser bundles, and on-chain metadata.

TrustLink uses addresses for subjects, issuers, administrators, and bridge
contracts. A valid address alone grants no TrustLink role. For example, an issuer
must also be registered before creating attestations. Configure the intended
network and contract ID together; the same-looking address is not proof that you
are connected to the right deployment.

## Authorization: `require_auth`

Passing an issuer address as an argument does not prove that the caller controls
it. Calls such as `issuer.require_auth()` require authorization for that address
and invocation. Account authorization is checked against signatures; contract
authorization follows the authorizing contract's rules. Signing the transaction
as its fee payer is not a substitute for every authorization required by its
invocations.

In [`src/attestation.rs`](../src/attestation.rs), `revoke_attestation` first
requires issuer authorization and then checks that the stored attestation belongs
to that issuer. Authentication and the ownership/role checks are separate. Never
remove either check merely because an SDK supplied the address.

## Ledger timestamps and sequence numbers

`env.ledger().timestamp()` is the ledger close time in Unix seconds.
`env.ledger().sequence()` is the ledger number. They are different units:

- Attestation `timestamp`, `expiration`, and `valid_from` values use seconds.
- RPC event ranges, indexer checkpoints, and storage TTL use ledger numbers or
  counts of ledgers.

TrustLink validates a new expiration against ledger time, not a client computer's
clock. Do not add a number of seconds to a ledger sequence. Ledger close intervals
are not a guarantee of wall-clock duration; storage lifetime and attestation
validity must be managed separately.

## Storage and time to live

Soroban storage is scoped to a contract. Its three durability types are:

| Type | Lifetime | Typical use |
| --- | --- | --- |
| Persistent | Individual keys have TTL; expired entries can be archived and restored | Attestations and indexes |
| Instance | Stored with the contract instance and shares its TTL | Small shared configuration |
| Temporary | Permanently deleted after TTL expiry | Short-lived state that may safely disappear |

TrustLink's [`src/storage.rs`](../src/storage.rs) uses persistent storage for
issuer and attestation records and instance storage for configuration. Read the
actual helper before adding a key; do not move growing per-user collections into
instance storage. [`docs/storage-layout.md`](storage-layout.md) describes the
project's layout.

`extend_ttl` refreshes storage lifetime in ledgers within network limits. Creating
or renewing an attestation also calls TrustLink's expiry-aware TTL helper, but
that does not make entries immortal. Operators must maintain relevant entries
and handle restoration when needed. A live storage entry can contain an expired
attestation; a validity timestamp does not itself extend the storage entry.

## Events and the indexer

The contract emits topics and data for successful operations. See
[`src/events.rs`](../src/events.rs) and the
[monitoring guide](monitoring.md). Consumers decode Soroban XDR values; a topic
symbol and a string are distinct types even if their displayed text matches.

Events are notifications, not a replacement for contract state. The indexer can
lag, retry, or replay a range. Verify important authorization or validity decisions
against contract queries rather than treating an indexer response as a signature
or assuming delivery happens exactly once.

## Simulation, submission, and confirmation

Simulation executes an invocation against a view of ledger state without
committing it. It estimates resources and reports results and authorization
requirements. Read queries can obtain their result this way. A successful
simulation of a write does **not** mean the write happened.

For a mutation, the client builds the invocation, simulates and prepares the
transaction, gathers the required authorizations/signatures, submits it, and
checks its final result. Submission acceptance is not execution success. State,
fees, or account sequence numbers can change between simulation and execution;
surface the final error and re-prepare a failed transaction when appropriate.

## Fees

Stellar transactions pay network fees in XLM. Smart contract execution also has
resource costs, including computation, ledger access, and storage rent. Larger
batches or longer TTL extensions can cost more. Use simulation to estimate the
current transaction's requirements instead of hard-coding a universal fee or
assuming a read simulation pays for a later write. Any TrustLink-configured
application fee is separate from network fees.

Continue with the [quickstart](quickstart.md), [integration guide](integration-guide.md),
and [contribution guide](../CONTRIBUTING.md). For platform storage semantics, see
the [Soroban SDK storage reference](https://docs.rs/soroban-sdk/latest/soroban_sdk/storage/index.html).
