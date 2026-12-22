# Endorsements and confidence scores

Use funded disposable testnet identities and an initialized TrustLink contract.
Copy `.env.example` into your shell environment; never commit populated secrets.
The admin must match the stored contract administrator. Issuer and endorser must
be different accounts. The subject must meet any contract whitelist requirements,
and the claim type must be permitted by that deployment.

With the binding dependencies installed, run from this directory:

```sh
npx tsx --env-file=.env index.ts
```

The example registers both issuers if necessary, creates an attestation, prints
its endorsement count and confidence score, endorses with the second issuer, and
prints both values again. Confidence is contract policy (including issuer tiers
and decay), so no fixed score increase is promised. Read simulations use the
binding's RPC configuration; confirmed transaction return values supply IDs.
