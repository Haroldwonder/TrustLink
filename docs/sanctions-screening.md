# Integrating sanctions and PEP screening

TrustLink records an issuer's claim about a subject. It does not search sanctions
lists, identify people, or decide whether a potential match is a confirmed hit.
Keep those decisions in the issuer's off-chain screening service. A PEP match and
a sanctions hit are different outcomes; the issuer's review policy must decide
which attestations, if any, each outcome supports.

## Define narrow claims

Use claim types agreed with consuming applications. Existing examples use
`KYC_PASSED`; that claim does not automatically mean sanctions screening passed.
The [compliance guide](compliance.md) also lists `SANCTIONS_CHECKED` and
`AML_CLEARED`. Treat these as integration vocabulary, not proof that a deployment
has registered them. In particular, "checked" does not by itself mean "cleared".
For a separate sanctions or PEP claim, choose and register a claim type through
the deployment's existing claim-type administration flow, and document its
meaning, provider/list coverage, screening time, and expiry policy off-chain.
Do not assume a string mentioned in this guide is a built-in claim type.

The issuer must be registered and authorized for the invocation. Consumers should
check the expected issuer with `has_valid_claim_from_issuer` when trust in a
specific screening provider matters. An unrestricted claim query can accept a
claim from another issuer.

## Keep screening evidence off-chain

Store identity documents, names, dates of birth, addresses, provider responses,
match candidates, list entries, case notes, and review evidence in the issuer's
access-controlled system. None belongs in an attestation's metadata, tags,
reason, claim type, transaction arguments, or events. Public addresses and
timestamps can themselves be linkable; publish only what the integration needs.

Use minimal outcome attestations. If an opaque case reference is essential,
assess its linkability and access model first. Hashing a name, document number,
or other guessable identifier does not make it private. Do not place a public
URL to a screening report on-chain. See [compliance.md](compliance.md).

## Initial screening and re-screening

1. Screen the subject off-chain using the issuer's current provider and lists.
   Resolve ambiguous matches through the issuer's review process.
2. When the defined claim is supported, call `create_attestation` with the
   registered claim type, subject address, a finite `expiration` in Unix seconds,
   and no sensitive metadata. Record the returned attestation ID off-chain.
3. Schedule re-screening **before** expiry, allowing time for provider outages and
   review. Also react to list updates and relevant subject changes. The contract
   enforces no universal daily/monthly screening cadence; the issuer must choose
   one that fits its claim and obligations.
4. After a fresh qualifying result, use `renew_attestation(issuer,
   attestation_id, new_expiration)` to update validity. Renewal requires the
   registered issuing address's authorization. The new expiration must be a
   future ledger timestamp. Do not use `None` for a claim intended to expire.
5. If a new result is unavailable, let the claim expire rather than extending it
   solely to preserve availability. Consumers must reject expired claims and
   handle an unavailable screening service explicitly.

Renewal changes the on-chain validity window; it does not run screening. In
[`src/attestation.rs`](../src/attestation.rs), revoked or deleted attestations
cannot be renewed. A new attestation after revocation requires a new qualifying
decision and the normal issuance checks.

## Respond to a confirmed disqualifying outcome

Call `revoke_attestation(issuer, attestation_id, reason)` as the original issuer.
Use a short, agreed non-sensitive reason code such as `SCREENING_POLICY_FAILED`
(an integration convention, not a contract enum). Keep the specific match and
case evidence off-chain. The reason is public and is validated by the contract.

Wait for successful transaction confirmation and monitor failure/retry handling.
The current revocation path authenticates the original issuer and permits it
even if that issuer was removed from the registry, but still requires the
contract to be unpaused. If revocation cannot be confirmed, consuming services
need an off-chain deny/hold path while the issuer resolves the failure. A later
expiry is not a substitute for promptly handling a confirmed disqualifying hit.

```mermaid
sequenceDiagram
    participant Issuer as Issuer screening service
    participant Provider as Screening provider / reviewer
    participant TL as TrustLink contract
    participant App as Consuming application
    Issuer->>Provider: Screen identity (private off-chain data)
    Provider-->>Issuer: Reviewed outcome and evidence
    Issuer->>TL: create_attestation(claim_type, subject, expiration)
    TL-->>Issuer: Confirmed attestation ID
    App->>TL: has_valid_claim_from_issuer(subject, claim_type, issuer)
    TL-->>App: Current claim validity
    Issuer->>Provider: Re-screen before expiry or on list update
    alt Claim remains supported
        Issuer->>TL: renew_attestation(id, new_expiration)
    else Confirmed disqualifying outcome
        Issuer->>TL: revoke_attestation(id, non-sensitive reason code)
        Issuer-->>App: Hold access pending confirmed revocation
    else Unavailable or unresolved
        Note over Issuer,App: Do not renew without a qualifying result
    end
```

The diagram omits transaction preparation and signing; every contract mutation
needs its normal authorization and successful confirmation. Indexer events can
notify applications, but may lag. Before granting access, evaluate the required
issuer, claim, expiry, and revocation state. See the
[integration guide](integration-guide.md) and [monitoring guide](monitoring.md).
