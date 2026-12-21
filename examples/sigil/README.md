# SIGIL examples (S09)

## Which of these candidates could an actor actually use?

Start with the coastal workshop. Close the quay while keeping the catalogue fixed.
The sites remain discoverable. A host must still resolve them and check access.
Compare the political example where an association with reform supplies no vote.

For the next step, [A-Life](../alife/README.md) shows how a place offers a job and
[Shelter](../shelter/README.md) shows two actors competing for one bay.
These projects run independently. To join them, resolve the placement, expose only
permitted observations, then check the actor's attempt against current availability.
A search must never reveal a secret entrance to an actor who has not learned about it.

Choose from [six runnable situations and authoring commands](../../guides/association-discovery.md). Two interchangeable readers supply the same candidates. The host determines what can be seen or used.

| Part | What it shows |
|---|---|
| [watch](fixtures/watch.json) | Two plausible sounds and a lamp hidden by a shutter. |
| [draft](fixtures/draft.json) | Two marks must coincide on a tile that is still on the board. |
| [archive](fixtures/archive.json) | Hide an association on a letter without hiding the letter itself. |
| [contrasts](src/contrasts.rs) | Run the watch, draft and archive, then change a political pledge and the availability of a service crane. |
| `fixtures/coast.json` | The §1 scene: a model, a composition, a sound clip, a region and three placements, two in `port` and one in `inland`. |
| `fixtures/politics.json` | A party, a campaign document, a speech recording and an abstract activity. No space, art, engine or world. |
| `fixtures/factory.json` | A factory, a maintenance manual and a production resource associated to an **existing typed symbol** (`resource` `factory:steel`) imported from a pinned v2 symbols file. No second symbol is made for it. |
| `src/independent.rs` | A reader that implements `nexus::association::Discovery` from the exported JSON alone. It links NEXUS for the trait, the types and the canonical parser, and never `sigil`. |
| `src/clients.rs` | The read-only client, written once over `&dyn Discovery`. It names no catalog. |
| `src/host.rs` | A composed host: mounts the catalog by pin, answers eligibility from its own world, replays recorded answers with no live lookup, reconciles against the live world, and refuses a restore under a different pin. |
| `nexus-only/` | The same client code and the same independent reader, compiled in a crate whose dependency tree holds NEXUS and nothing else from BlackAxiom. |
| `tests/` | T15 and T16 over both readers. |

Run it:

```text
cargo run  --locked --manifest-path blackaxiom-sdk/examples/sigil/Cargo.toml
cargo test --locked --manifest-path blackaxiom-sdk/examples/sigil/Cargo.toml
cargo test --locked --manifest-path blackaxiom-sdk/examples/sigil/nexus-only/Cargo.toml
```

Each command exits nonzero on any failed assertion, so a release run is the three of them in order.

## What the host proves

1. **Replacement.** Every client in `src/clients.rs` is generic over `Discovery`. The same assertions pass over
   `sigil::Catalog` and over the independent reader, and `t15_readers_agree_answer_for_answer` compares the two
   answer for answer over every declared symbol and every registered reference of the original three fixtures, including
   the refusals.
2. **Omission.** `src/clients.rs` and `src/independent.rs` have no catalog in them. `nexus-only/` compiles both by
   path and runs them over a hand-written `Discovery`, with SIGIL absent from the dependency tree. A project that
   never requested associations compiles and runs without SIGIL; `cargo tree` on that manifest shows it.
3. **An absent optional provider is not an empty page.** `nexus::association::activate(None, false)` is `None`;
   `activate(None, true)` is `Unsupported`. A client resolves the slot once, before it asks anything.
4. **Eligibility is the world's.** The catalog says which placements carry `coast:net_repair`. Whether the quay is
   open is the host's own fact. With the associations byte-identical, the host flips one permission and the
   permitted observation set changes; the catalog's answers, and its hash, do not.
5. **A mark authorizes nothing.** A sound, a place and an action that share a name never become interchangeable:
   the host asks by `(kind, id)`, and a reference is only ever offered when the world says its region is open. A
   clip, a composition and a model are candidates and are refused: they are in no region.
6. **Replay, with no live lookup.** A record holds the question, the catalog's candidates, the world's permissions
   and the permitted result. `restore` re-filters the recorded candidates through the recorded permissions and
   never calls the provider: `replay_with_disconnected_provider` mounts a provider whose methods panic and replays
   to the same hash. A damaged record diverges at the first differing observation, and the world is not replaced.
7. **Reconciliation.** `verify_against_live` asks the catalog again against the world as it stands and reports the
   first observation that differs from the record. It changes nothing: a divergent world is reported, not accepted.
8. **Pinning.** The session records the catalog hash. Mounting under a different pin is refused, and restoring a
   record made under a different pin is refused before any observation is dispatched.
9. **Privacy.** A hidden scope is indistinguishable from one that never existed, for both readers: the same five
   answers, and the hidden reference refused with the same code and the same text as a reference that never
   existed. The trusted editor sees six: the positive control.

## Bad packs are refused, not answered

Both readers refuse, with the same code, an association to an undeclared symbol, an association to an unregistered
reference, a duplicate reference, a duplicate same-scope edge and an unknown top-level field. No reader turns a
malformed pack into an empty answer.

## Limits

- The independent reader shares the NEXUS parser and vocabulary loader. The tests compare the cases above. Use SIGIL validation for the full publication checks.
- `Browse::select`, `Writer`, `Changes` and the CLI are S04–S06 surfaces. This example uses the read-only
  `Discovery` contract and `activate`, which is what a host and a replacement reader must agree on.
- The host here is a few rows in `src/world.rs`. A game fills the world slot with its own code; the catalog
  cannot tell the difference, and nothing in this example should be read as a world model.
