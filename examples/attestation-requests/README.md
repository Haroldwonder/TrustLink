# Pull-based attestation requests

Use an initialized testnet deployment, a registered issuer, and funded disposable
subject/issuer accounts. Copy `.env.example` into a local `.env` and fill it in.
`EVIDENCE_HASH` is the 64-character hex SHA-256 digest of off-chain evidence; do
not submit the evidence itself. Configure three distinct claim types permitted
by the deployment. The subject must satisfy its whitelist policy.

```sh
npx tsx --env-file=.env index.ts
```

After binding dependencies are installed, this creates three requests, demonstrates
the duplicate-request error on the first, lists pending requests, fulfils the
first as issuer, rejects the second with a reason, and cancels the third as subject.
The current binding exposes `invoke` for these entrypoints; reads use RPC
simulation. `invoke` returns a transaction hash, so confirmed return values are
decoded separately to obtain request IDs. RPC errors may display
`Error::DuplicateRequest` as a numeric contract error. These are real testnet
transactions; use fresh claim/account combinations when repeating the example.
