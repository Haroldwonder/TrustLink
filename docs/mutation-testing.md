# Mutation testing

Mutation testing changes production expressions and checks that the test suite
rejects those changes. Install the tool with `cargo install --locked cargo-mutants`.
From the repository root, use the pinned Rust toolchain and run:

```sh
cargo mutants --file src/validation.rs --file src/attestation.rs
```

The two `--file` arguments limit mutations to authorization/validation and
attestation lifecycle logic. Ordinary tests still run as needed by the tool.
Read `mutants.out/outcomes.json` and the per-mutant logs in `mutants.out/`:

- **Caught:** a test failed after mutation, providing useful protection.
- **Missed:** tests passed; inspect the diff and add an assertion that distinguishes
  the original behavior. Some mutations are equivalent and need a rationale.
- **Timeout:** investigate a possible loop or slow test before increasing limits.
- **Unviable:** the mutation did not compile; it says nothing about test quality.

`tests/mutation_testing.rs` is an ordinary regression suite designed to catch
removed/inverted authorization checks and altered conditions. It does not generate
mutations itself. `cargo test --test mutation_testing` runs those checks alone;
`cargo mutants` measures how well the selected test suite detects changed code.
Fix baseline compile/test failures before interpreting mutation results. Do not
report a mutation score unless a completed run produced it.
