# NEXUS-only build

`cargo test --locked --manifest-path blackaxiom-sdk/examples/sigil/nexus-only/Cargo.toml` compiles the parent
example's `src/clients.rs` and `src/independent.rs` by path, runs the client assertions over a hand-written
`Discovery`, and parses a fixture with the independent reader. SIGIL is not in this dependency tree:

```text
cargo tree --locked --manifest-path blackaxiom-sdk/examples/sigil/nexus-only/Cargo.toml --edges normal
```

That is T15's "NEXUS-only build" half. The other half is `cargo tree` on the parent manifest: SIGIL with NEXUS
alone, and no engine under either.

`activation_and_unknown_endpoints` also fixes the optional-slot rule: `nexus::association::activate(None, false)` is
`None` and `activate(None, true)` is `Unsupported`, so a missing optional provider is never mistaken for a correct
empty answer.

## Run the contrasts

From this directory, use `cargo run --locked` for the watch, tile draft, archive, party and factory. See the [fixtures and expected answers](../../../guides/association-discovery.md).
