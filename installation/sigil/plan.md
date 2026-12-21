# SIGIL implementation plan

**BlackAxiom · Semantic association and discovery · Proposed first release**

Build `blackaxiom-sigil` as an independently distributable Rust library and catalog tool. Give artists and programmers the same four operations over existing things. Attach a symbol, detach it, list the symbols on a reference, and find references carrying a symbol. A project can use all four with NEXUS and SIGIL alone, or implement the same contract in its own tools.

The first useful delivery is a working catalog over a handcrafted scene. The full release adds robust reimport, bounded queries and updates, interchangeable providers, portable authoring, host examples and measured costs. Keep the small catalog usable throughout.

## 1. Prove the idea with one scene

An artist selects an existing workbench in a fishing district, applies `coast:net_repair` and saves. A game tool finds that workbench, a reusable composition and a sound recording through the same name. It filters to placed objects before offering a location. An independently authored warehouse also uses the name. The artist can do this without writing a rule, creating a simulation entity, running a clock or generating a room.

| Reference, displayed here in shorthand | Source | Expected symbols in the fixture |
|---|---|---|
| art / asset / bench7 | Sidecar for an existing model | net_repair, oak |
| art / composition / shed2 | Hand-arranged collection | net_repair |
| audio / clip / loop3 | Independent sound catalog | net_repair |
| port / region / quay | Authored region without a mesh | waterfront |
| port / placement / p1 | Hand-placed bench7 | net_repair, waterfront |
| port / placement / p2 | Tool-placed bench7 | net_repair, waterfront |
| inland / placement / p1 | Different scene with the same local ID | net_repair |

All fixture mark names use the `coast:` namespace. The host records the model bindings and origin of each placement. Attach the listed associations explicitly. No automatic inheritance from model to instance. Give the warehouse its own catalog instance, `inland`. Keep the full fixture outside engine crates.

**End-to-end assertions**

Start each scenario from the original fixture. Run all six as a release demonstration after S09.

1. A trusted editor finds six references for net repair, two for its intersection with waterfront, and three for net repair restricted to placements. The two port placements give identical symbol sets. Inspection distinguishes the model, both placements and the other scene's p1.
2. Move the model file, change its display name, reimport and reopen. Its reference and memberships survive. Duplicate the model and assign a fresh ID. A duplicated embedded ID must be diagnosed before publication.
3. Remove the source-owned net repair association on the model. Five matches remain. Neither placement changes. Give p1 its own edit and regenerate p2. The manual edit survives. Repeat the import and observe zero additional changes.
4. Hide the inland scene from a player. On the original fixture the player sees five matches. Compare with a run in which the inland scene never existed. No hidden ID, total, diagnostic or change may reach the player.
5. Make the host report the quay closed. Discovery over public assets stays unchanged. The world or host refuses actual work there. A sound, a place and an action sharing a name never become interchangeable.
6. Replace SIGIL with a small independent reader over the exported data. The same read-only client produces the same permitted results. Remove the catalog entirely and run an existing project that never requested it.

A second fixture uses a political party, a campaign document, a speech recording and an abstract activity. It must run with no spatial data, art program, game engine or world provider. A third uses a factory, a maintenance manual and a production resource to test associations to **existing typed symbols**. Do not make a second symbol for that resource.

## 2. Fixed boundaries and implementation choices

Follow [the architecture](https://github.com/barnstorm/blackaxiom-nexus/blob/7a1c2a7f497503046372438849bea39ec2aa41ac/ARCHITECTURE.md), [NEXUS §§4–10, 15–20](https://github.com/barnstorm/blackaxiom-nexus/blob/7a1c2a7f497503046372438849bea39ec2aa41ac/SPECIFICATION.md) and [SCRIBE AA-020–028](https://github.com/barnstorm/blackaxiom-scribe/blob/a3ac448ddde1f5e9db888800d27881baa3f46b7a/AUTHORING_GUIDANCE.md). This document proposes the details below. Ratify them in the package specifications before relying on them as public behavior.

| Owner | Responsibility | Boundary |
|---|---|---|
| NEXUS | Declared vocabulary, reference identity, association messages, typed provider surface, capability and hook semantics, conformance fixtures | No catalog, posting lists, scanning, file watching or asset resolution |
| SIGIL | Reference implementation, registration, associations, indexes, atomic changes, import, export, diagnostics, command-line tool | Understands identity and membership only |
| Source provider or adapter | Durable object IDs, mapping to local objects, owned annotations, provenance, permitted exposure, lifecycle | Can supply its own storage or publish to SIGIL |
| SCRIBE | Optional vocabulary and association authoring, dependency inspection, validation and export | Reads public schemas. No required runtime dependency |
| Host or game | Asset loading, transforms, selection, reachability, scene edits and any generation | Resolves references by adapter and checks availability when used |
| World authority | Existence in the simulation, entity tags, permissions, relationships and mutable facts | Can expose an authorized projection. Remains sole writer of its truth |
| SDK | Reproducible installation, real examples, pinned versions and usage guidance | Holds examples and documentation only |

**Dependency direction.** SIGIL depends on NEXUS as its sole BlackAxiom dependency. NEXUS builds and tests without SIGIL. External providers implement the NEXUS surface directly. A host chooses which provider, if any, to install. No new mandatory composition slot. No links from EDICT, ANIMUS, OMEN or ORACLE to SIGIL. No changes to their behavior are required. Keep cross-package semantics in NEXUS and host-specific code outside the core libraries. Preserve independent use of SCRIBE and of every existing project.

**Deliberate exclusions.** Leave geometric queries, generation, placement, constraints, ontology inference, automatic tagging, AI decisions, scripting, asset conversion, network service deployment and collaborative editing outside this release. Arbitrary metadata remains with its owner. Support sidecars for immutable assets and direct associations for existing tools. A catalog can describe a nested composition by reference without interpreting its children.

### Current integration points

The inspected workspace baseline was NEXUS `cf7d540`, SCRIBE `f58e222`, SDK `e2eab6d` and host `651880c`. Refresh pins and capture local changes before implementation. These are starting points for inspection, not a compatible SIGIL release.

| Existing surface | Consequence for implementation |
|---|---|
| [id.rs](https://github.com/barnstorm/blackaxiom-nexus/blob/7a1c2a7f497503046372438849bea39ec2aa41ac/src/id.rs) · `RecordRef`, `QualifiedId`, `Revision`, `Frontier` | Reuse the reference triple and opaque revisions. Preserve the local ID even when it contains a colon. |
| [vocabulary.rs](https://github.com/barnstorm/blackaxiom-nexus/blob/7a1c2a7f497503046372438849bea39ec2aa41ac/src/vocabulary.rs) and [its tests](https://github.com/barnstorm/blackaxiom-nexus/blob/7a1c2a7f497503046372438849bea39ec2aa41ac/tests/vocabulary.rs) | Registry keys include kind and ID. Symbol files are version 2. A test fixes the count at 14. The display field `label` is separate from identity. |
| [label.rs](https://github.com/barnstorm/blackaxiom-nexus/blob/7a1c2a7f497503046372438849bea39ec2aa41ac/src/label.rs) and [hook.rs](https://github.com/barnstorm/blackaxiom-nexus/blob/7a1c2a7f497503046372438849bea39ec2aa41ac/src/hook.rs) | Declared IDs depend on sorted names. Existing packed keys have four variants. Preserve their layout. |
| [provider.rs](https://github.com/barnstorm/blackaxiom-nexus/blob/7a1c2a7f497503046372438849bea39ec2aa41ac/src/provider.rs) and [content.rs](https://github.com/barnstorm/blackaxiom-nexus/blob/7a1c2a7f497503046372438849bea39ec2aa41ac/src/content.rs) | Extend existing observer, page, intent, receipt, event and manifest conventions. Avoid requiring a world for catalog access. |
| [SCRIBE imports](https://github.com/barnstorm/blackaxiom-scribe/blob/a3ac448ddde1f5e9db888800d27881baa3f46b7a/src/imports.rs) and [symbols](https://github.com/barnstorm/blackaxiom-scribe/blob/a3ac448ddde1f5e9db888800d27881baa3f46b7a/src/symbols.rs) | The exhaustive `section_of` match must compile with the new kind in the same integration build. Coordinate the SDK pins. |

## 3. Identity and ownership contract

### Symbols

- Add a plain declaration kind, proposed `SymbolKind::Mark` serialized as `mark`, with an empty definition object, owner, version, qualified ID, optional display text and the existing definition hash. Do not require a predicate, capability or fact. A display rename leaves the identity intact.
- Allow association with **any resolved existing symbol**. The endpoint is the pair `(kind, id)`. Preserve source package, version and hash through the pinned vocabulary. Kind belongs in both lookup directions and change keys. Equal text across kinds can share a numerical label while designating different definitions. Reject ambiguous bare names. Never synthesize a mark to mask a missing import.
- Compile from the same NEXUS vocabulary as other participants. Resolve unknown names at the edge. Interning an arbitrary string does not authorize its use as a declaration. Persist qualified names and kinds, never numerical labels, row indices, memory addresses or process-local hook cursors.
- Keep v2 emission byte-compatible for unchanged content. Introduce a v3 symbols file for packs declaring marks, read both, and reject marks in v2. Scope the version choice to each file. Negotiate support before activation and reject unsupported required packs explicitly. Preserve the existing twelve authoring kinds as a documented legacy list until the guidance and its consumers migrate together. Test existing exhaustive downstream matches and version-dependent tooling. Publish the Rust API compatibility change.

### References

Use `RecordRef { instance_id, namespace, local_id }` exactly. A source assigns a stable logical instance ID independent of process restarts. Use the namespace for an adapter's identity domain, for example `asset`, `placement`, `clip` or `region`. No fixed global list of object classes. Store a locator separately at the adapter. A path, scene-tree position or pointer is insufficient as a persistent key.

A registered reference means the source has supplied an identity. It can have zero associations. Registration grants no right to load or mutate the underlying thing. Allow unresolved bindings in drafts with source diagnostics. A published reference must resolve against its declared source inventory at build time. A remote object going offline later yields an unavailable result from its resolver. Never silently bind to a similar object.

### Who can change which association

Partition writes by declared source scope. Exactly one writer owns registration for a reference domain. Each writable annotation scope has one owner. The physical contribution key is `(scope, reference, kind, symbol_id)`. The effective answer is the distinct set of visible pairs after combining the reader's permitted scopes. Two tools may independently mark one object. Removing either contribution preserves the other. Keep source provenance inspectable by permitted editors.

- A model importer replaces its own contributions only. A scene editor can add or remove its own independent contributions. Refuse a request to edit an imported scope without its owner's authority. Do not introduce negative overrides in v1.
- Moving a file updates the adapter mapping. Copying creates a new reference. For deliberate rekeying require an explicit old-to-new mapping, conflict preview and validation by each affected owner. Reject collisions and failed migrations before switching the active bundle.
- On source removal, retire the registration, suppress it in active lookups and preserve unresolved contributions in the draft report. Never silently reuse an ID. Reinstatement of the same object requires owner confirmation and revalidation. Support strict publication only after all required unresolved bindings are repaired or explicitly removed.
- Keep provider-backed world observations outside the static asset catalog. When a game projects world classifications, query their owner at the authorized frontier. Never export a private world projection into a public pack. Consumers must revalidate actionable results with the authority.

## 4. Public operations

Expose a small typed Rust interface in NEXUS and map the same semantics to versioned messages. Keep the four ordinary calls convenient over a bound catalog view. Make authority, observer and revision explicit when opening that view. A local single-user tool can supply a trusted editor context once.

| Operation | Result and contract |
|---|---|
| `register(ref)`, `retire(ref)` | Owner-only lifecycle. Identical active registration is a no-op. Retiring an unknown reference is an error. |
| `attach(ref, symbol)`, `detach(ref, symbol)` | One source contribution. Repeat an already satisfied edit on a live reference without a new membership event. Reject unknown endpoints. |
| `labels(ref)` | Distinct visible kind-qualified symbols in stable order. Registered and unmarked returns an empty page. Hidden and unknown references give the same public response. |
| `find(symbol)` | Distinct visible active references. A known unused symbol returns an empty page. |
| `select(all, any, none, domain, page)` | Conjunction of all required symbols, at least one alternative when specified, exclusion of every forbidden symbol, optional instance and namespace restriction. |
| `apply(batch, expected_revision, operation_id)` | One atomic write to one authority. Return the resulting revision, receipt and permitted diagnostics. |
| `preview(source_snapshot)`, `replace_source(...)` | Report additions, removals, conflicts and unresolved references. Apply exactly the reviewed revision and digest or refuse. |
| `changes(after, through, limit)`, `status(operation_id)` | Bounded observer-scoped changes and safe retry. Read-only snapshots can advertise snapshot polling instead. |

**Set semantics.** Normalize repeated terms. An omitted group has no effect. Empty `all` and `none` have no effect, explicit empty `any` matches nothing. A contradiction yields an empty result. Require a positive term or a bounded explicit domain for exclusion-only queries. Enumerating all visible registrations is a separate paged editor operation. Resolve every supplied symbol first so an unknown exclusion cannot broaden results. No free-form expressions.

**Ordering and paging.** Order references by their three UTF-8 fields, symbols by serialized kind then qualified ID. Use opaque continuation tokens bound to provider, view, observer, authorization epoch, query and frontier. On changed authority recheck authorization before returning data. Reject incompatible or expired tokens with `STALE_CURSOR`. Never splice pages from different revisions. Deduplicate and filter before applying the visible page limit. Support bounded continuation if work runs out before a page fills.

**Provider integration.** Propose capabilities `association.read`, `association.write`, `association.changes` and `association.snapshot`. Supply typed read and write interfaces, with a NEXUS provider adapter for describe, frontier, query, events or snapshot polling, submit and status. Extend existing traits only with compatible defaults where needed. Reject missing required capabilities. An absent optional provider is distinguishable from a successful empty result. A read-only provider never claims writes. Do not give a restricted reader access to the backing file. A distributable player pack must omit inaccessible data entirely. One view covers one provider and its mounted sources. Cross-provider atomic writes and global ordering are out of scope.

**Visibility.** Authorize the reference, symbol and at least one contributing scope before revealing a pair. Partition public and restricted views before indexing or filter through permitted posting lists. Apply the same policy to counts, errors, status, previews, autocomplete, diffs, logs, exports, hooks and cached answers. Bind caches to the observer and policy epoch. Provide view-scoped revisions and opaque progress tokens where raw sequence numbers would disclose hidden activity. A revoked view loses cached answers immediately. Privileged inspection uses a separate capability.

## 5. Reference implementation

### Layout and algorithms

1. Resolve the dependency lock and validate all input before publishing a view. Build dense local reference and symbol rows. A reference row resolves the complete triple. A symbol row resolves kind plus shared Label. Keep a checked identity map and reverse mapping at the edge. Detect row overflow before conversion.
2. Compile both directions into offset arrays with contiguous sorted row IDs. Keep domain ranges for restricted enumeration, source membership for replacement and separate visibility partitions. Store contribution ownership once. Establish canonical sort ranks for the frozen base. Do not allocate a bit per possible reference-symbol combination.
3. Start with a compact frozen base and sorted additions and removals for changed lists. Maintain an independent ordering key for newly inserted rows so allocation order never leaks. Merge overlays while reading. Compact at a configurable measured threshold in bounded work outside the read path. Publish a complete new generation atomically and retain old pages only within the negotiated memory budget.
4. Visit the smallest eligible positive list first for intersection, use ordered merge or indexed membership probes for other terms, merge alternatives without duplicates and subtract exclusions. Restrict to the requested domains early. Benchmark sparse, dense and skewed cases before adopting bitmaps. The ordinary lookup should cost a key lookup plus returned or inspected postings, independent of unrelated catalog size.
5. Accept caller-owned output and scratch buffers for typed hot paths. Avoid per-result allocation, text parsing, global scans and per-frame marshaling. Limit result count, term count, inspected postings, changed edges, source bytes, queued events, retained generations and journal bytes. Report work consumed and high-water marks. Apply backpressure before exhausting a limit.

### Writes, retries and notifications

Use one serialized writer per catalog and immutable read views. Normalize a batch into planned registration and membership changes. Validate every command against staged state, including authorization, current write epoch, expected revision, endpoint liveness and bounds. Reject contradictory operations on the same contribution within a batch. De-duplicate equivalent operations. Recheck revision and authority at commit. Commit all index directions, ownership, receipt and journal as one unit. A failure leaves no visible changes. A no-op may record its receipt without advancing the data revision.

Use the NEXUS operation ID and canonical semantic payload hash. Look up the authorized prior receipt before rejecting a duplicate for its now-stale expected revision. Same ID plus changed payload gives `DUPLICATE_CONFLICT`. New ID at a stale revision gives `REVISION_CONFLICT`. An uncertain commit goes through status and reconciliation. Persist receipt history across recovery for the promised retry window. Reject expired operation epochs instead of reapplying forgotten requests.

Publish effective additions and removals only after commit. A change to provenance alone can appear in the owner's audit without waking membership consumers. For each permitted view compute changes against the visible union, including newly hidden or retired endpoints. Emit registration changes for enumeration even when no symbols are attached. Use typed association keys modeled on NEXUS relation hooks, with reference and symbol lookup directions. Preserve existing packed hook keys and their binary layout. Consumers own their watcher tables.

A complete empty hook result means nothing changed. Missing coverage, a mismatched label space, policy change, overflow or loss of history invalidates affected caches. On `HISTORY_GAP`, stop serving dependent cached results, obtain an authorized snapshot and matching cursor, then resume. Repeated events must be harmless. Never use an in-process hook cursor as the durable stream position.

### Files, publication and recovery

Keep three representations separate.

| Representation | Fields and use |
|---|---|
| Editable source | Stable owner and source scope, source revision, references, symbol references, contributions and adapter-local bindings. Retain unresolved draft diagnostics with source locations. |
| Portable package | NEXUS content manifest, symbol files, lockfile, versioned registration and contribution tables, provenance allowed for this distribution and hashes of definitions. Public builds omit private contributions and internal paths. |
| Runtime state | Reconstructible compiled indexes plus, in writable mode, durable committed deltas, receipts and checkpoints. A compiled cache is disposable and keyed by content, label-space hash, format and build compatibility. |

Use canonical UTF-8 JSON at the boundary with NEXUS ordering, integer, escaping and hash rules. Reject duplicate keys, out-of-bounds counts, malformed IDs, undeclared overrides, conflicting owners, bad dependency pins, path escapes and unsupported required schema versions before activation. Do not execute content or automatically open an asset locator. Load referenced files only beneath the configured import root. Keep semantic state hashes separate from cache bytes, cursor history and receipts.

The following proposed source fragment shows the granularity of an association. Its registration and declaration come from the source inventory and pinned vocabulary.

```json
{
  "scope": "coast:scene_editor",
  "reference": {
    "instance_id": "port",
    "namespace": "placement",
    "local_id": "p1"
  },
  "symbol": {
    "kind": "mark",
    "id": "coast:net_repair"
  }
}
```

Write complete package generations to temporary storage, verify them, then atomically switch the active manifest while keeping the previous complete generation. For durable writes persist the commit and receipt before acknowledging success. Recover the last valid checkpoint plus complete committed records. A partial tail must never create a partial batch. Distinguish interrupted writes from corrupted committed data and refuse silent data loss. Test failures before and after publication and after commit before reply.

Default runtime use mounts immutable content. A session whose decisions depend on it pins the content hash and records the permitted inputs used. A live writable provider participating in a coordinated session must join its checkpoint, unread history, restore and replay protocol before advertising that profile. Keep catalog-only editing independent of the simulation clock. In composed play honor NEXUS barriers and F5. Replay uses recorded inputs with live dispatch disabled. V1 demonstrates an immutable composed consumer and a standalone writable editor. Do not advertise live coordinated writes on the strength of those tests.

## 6. Delivery sequence

Use the following work packages as issue-sized milestones. Each row names the accountable implementation area. A release integrator owns compatible pins across repositories. Split work within a row by the tests in §7. Track actual work with Taskwarrior using project `blackaxiom`, tag `+sigil`, the package ID, assignee and blocking dependencies. Record commits and evidence against stable task UUIDs.

| ID | Needs | Owner and files | Exit evidence |
|---|---|---|---|
| S00 | — | Integration · create separate local `blackaxiom-sigil` repository, `SPECIFICATION.md`, `Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `tests/`, `README.md`, license and CI. Update NEXUS specification, architecture and appropriate workspace package guidance in the implementation change. | Ratified requirements, fixture expectations, authority table, dependency graph, compatibility baseline and budget sheet. No engine in the new dependency tree. |
| S01 | S00 | NEXUS · `src/vocabulary.rs`, `label.rs`, `lib.rs`, `tests/vocabulary.rs`, `tests/shared_layer.rs`. SCRIBE · minimum compatible `imports.rs` match and version handling. | T01–02. Existing v2 fixtures pass, v3 is negotiated, all downstream crates compile together. |
| S02 | S01 | NEXUS · new `src/association.rs`, public exports, existing provider, hook, error, content and conformance modules. Add `tests/association_contract.rs` and portable vectors. | T03. A tiny independent provider and a read-only substitute run with NEXUS alone. No implementation storage in NEXUS. |
| S03 | S02 | SIGIL · `src/identity.rs`, `catalog.rs`, `index.rs`, `query.rs`, `edit.rs`, `format.rs`, `src/bin/sigil.rs`. Implement the four calls, registration, one source file and basic CLI first. | T04. Save, restart and find both placements through the unfiltered single-symbol call. Capture first size and speed baseline before optimizing. |
| S04 | S03 | SIGIL · query and index modules, `view.rs`, `provider.rs`, `limits.rs`. Implement set operations, observer partitions, paged cursors, typed and wire adapters. | T05 and T06 read paths. Compare results to an independent straightforward set model. No private data in any projection. |
| S05 | S04 | SIGIL · `edit.rs`, `journal.rs`, `hooks.rs`, `checkpoint.rs`, `provider.rs`. Implement atomic bulk edits, lifecycle, receipt recovery, resync and compaction. | T07–09 and T06 on receipts and notifications. Fault injection, stale reader and retained history tests pass. Measure write cost and transient memory. |
| S06 | S05 | SIGIL · `format.rs`, `import.rs`, `publish.rs`, `src/bin/sigil.rs`, `schemas/`, `fixtures/`. Implement scoped source replacement, preview, draft reports and atomic package publication. | T10–11 and T06 on preview and export. A plain script consumes the export. Reimport preserves edits and refuses a conflicting replacement. |
| S07 | S06 | Integration · `blackaxiom-sigil/examples/` for external tool adapters and `include/` for the C surface. Keep bindings separate from library modules. | T12–13. A real authored file reaches a real host through a sidecar. An independent native consumer exercises bulk lookup and release. |
| S08 | S06 | SCRIBE · specification and authoring guidance, `src/project.rs`, `schema.rs`, `symbols.rs`, `imports.rs`, `compiler.rs`, `bundle.rs`, `inspect.rs`, `studio.rs`, `studio_ui.html` and authoring tests. | T14 and T06 on Studio surfaces. Editable plain marks and association sources survive validation, export and reopen. Existing projects require no new sections. |
| S09 | S06 | SDK and host integration · `blackaxiom-sdk/examples/sigil/`, an independent example client, external provider, read-only composed consumer and integration guide. | T15–16. All three fixture domains run. Replace or omit SIGIL and prove behavior. No dependency added to the default host. |
| S10 | S07, S08, S09 | SIGIL and integration · `benches/`, corruption and stress fixtures, clean-install jobs, compatibility matrix, release checklist, SDK generator inputs and evidence. | T17–18, the full §1 exercise, all T06 surfaces and §8 budgets. Reproduce from pinned clean checkouts. Document limitations, rollback and actual supported platforms. |

### How to execute the stages

**S00–S02 · Freeze the contract.** Read the architecture and each affected specification and addendum in full before changing its package. Inspect nested instructions and preserve work in progress. Record branches, revisions, toolchains, supported targets, existing test failures and before-change v2 exports. Start isolated integration branches in sibling checkouts. Write the independent tests and bad fixtures alongside the schemas. Ensure the NEXUS-only test provider can answer from its own rows. Keep compatibility fixes with their breaking changes. Review the first public surface here, while changing it is inexpensive.

**S03 · Deliver the small tool.** Support an ordinary single-user file without any daemon, project scaffolding or simulation state. The following is the proposed command sequence from the fixture directory. The fixture supplies the vocabulary and registered endpoints. The first attach adds a new mark to an existing placement.

```text
sigil validate coast.json
sigil labels coast.json port placement p1
sigil find coast.json mark coast:net_repair
sigil attach coast.json port placement p1 mark coast:oak
sigil labels coast.json port placement p1
sigil detach coast.json port placement p1 mark coast:oak
sigil find coast.json mark coast:oak
```

Observe two labels, then three, then only the bench model in the last query. Reopen the file between commands. Add structured output and stable nonzero errors. Fail closed on concurrent file edits. Keep this interface working after bulk import arrives. At this point review whether a designer can use it on an existing project without learning about any engine.

**S04–S06 · Finish the library.** Add `select`, `preview`, `import`, `export`, `inspect` and a migration dry run. Give each command machine-readable output, affected identity, source location and bounded diagnostics when permitted. Require a complete-source indicator before interpreting missing entries as removals. A partial import is an explicit delta. Preserve the last good export on failure and report that it is stale. Provide a library-level conformance runner shared with the independent provider.

**S07 · Exercise real tools.** Use a small original Blender scene, a stable custom ID per relevant object and a sidecar export. Supply an editable sample, export script and Godot sample project with an inspector or tool action for applying a local annotation. Bind imported nodes by explicit stable ID, with a checked mapping file if metadata is stripped. Load one model twice, register the two placements separately and compare their queries. Move the source, reimport, remove a source annotation, reopen the project and capture the selected references. Verify source bytes remain unchanged when using a read-only third-party asset pack. Record tool versions and inspect actual editor output. A mocked adapter is useful for CI but cannot pass the real-tool check.

Expose a narrow versioned C ABI with opaque catalog and view handles, fixed-width statuses, pointer-length buffers, explicit release, initialized failure outputs and panic containment. Document thread rules and ownership. Use batch calls. Run a C smoke client against packaged binaries with invalid inputs and repeated close/open cycles. Keep the JSON-only path usable without any native bindings. Additional engine plugins remain independent releases.

**S08 · Make authoring practical.** A user can declare a mark, browse imported symbols, select several existing references, apply or remove a local contribution, inspect both directions, navigate to the owner, preview a reimport and repair a missing target. Show local and inherited-from-source contributions separately. Preserve imported ownership. Respect undo and redo. Make partial drafts editable. Strict export refuses unresolved required endpoints and points to the failing field. Test a catalog-only authoring route without inventing dummy world, actor or narrative modules. Compile through NEXUS schemas. Delegate to a configured provider for live inspection. No SIGIL-specific runtime is required to read exported content.

**S09–S10 · Integrate and ship.** Put game-specific fixtures in example projects. In an optional composed example let the host query the catalog, ask its world for current eligibility and pass only permitted observations to a consumer. Test changed eligibility with identical associations. Pin the immutable catalog in the session's content set. Restore with a different pin must fail before dispatch. Verify no-SIGIL projects and all supported current package combinations. Generate SDK schemas and manifest from their sources following [SDK instructions](../../AGENTS.md). Never edit generated outputs by hand.

The dependency chain is S00 through S06, followed by independent S07, S08 and S09, then S10. Begin measurements in S03 and repeat after each storage change. The external adapter and authoring work can proceed independently once the format is stable. Keep a single owner for the shared vocabulary change and release pins.

### Release decisions and dependencies

| Decision point | Default for this plan | What changes the decision |
|---|---|---|
| Before S01 | A new plain kind in versioned NEXUS vocabulary files | If compatibility review rules out extending the public Rust enum, introduce a versioned extensible kind representation in NEXUS and prove T01–02. Never create a SIGIL-only vocabulary. |
| At S03 | The four calls and one editor-owned catalog form a usable preview | If an existing asset cannot be labeled without conversion or a simulation project, fix the adapter boundary before expanding the query language. |
| At S06 | Freeze the portable v1 catalog schema and compatibility vectors | If independent readers need private Rust state, revise the format and rerun T10–11 before starting downstream work. |
| At S10 | Release immutable runtime packs and standalone writable authoring | Add coordinated mutable runtime support only through a separate change with checkpoint, failure recovery, branch isolation and replay proofs. |

### Failure reporting

Reuse NEXUS errors such as `UNKNOWN_REFERENCE`, `MISSING_CAPABILITY`, `REVISION_CONFLICT`, `DUPLICATE_CONFLICT`, `STALE_CURSOR`, `HISTORY_GAP`, `PROVIDER_UNAVAILABLE` and `WORK_LIMIT_REACHED`. Define any new diagnostic codes once in the public contract. For each one specify retryability, whether a write committed, which view remains valid and the next safe operation. Distinguish a correct empty result from refusal, exhaustion and an unavailable provider. For an ambiguous transport failure, return the operation ID for authorized status recovery. Test each mapping through the typed client and command-line interface.

## 7. Acceptance matrix

Give every row a named automated test or a reproducible tool demonstration. Store a small exact expected result alongside each fixture. Record the command, pins, result, relevant counts and first failure. Treat a skipped binding or an unexecuted assertion as missing evidence.

| Test | Prove | Failure that must be detected |
|---|---|---|
| T01 | NEXUS loads an old v2 file and a mark-bearing v3 file. An unchanged legacy project exports the baseline bytes. | Unsupported required version, unknown kind, mark with behavior, changed owner or mismatched definition hash. |
| T02 | Round-trip a typed resource, plain mark and two permitted kinds with identical ID text. Insert an earlier sorting name and rebuild all numerical IDs. | Wrong kind returned, display rename breaks binding, or persisted raw row silently retargets. |
| T03 | Independent provider passes the same read contract. A required provider missing at activation fails, an optional one can be omitted. | A read-only provider accepts a write or a missing service yields a successful empty answer. |
| T04 | Run the S03 commands over the seven original §1 registrations in one trusted file. Check six net repair matches and the labels on p1 and p2. Compare each live forward edge with the corresponding reverse edge. | One-sided update, asset-to-instance leakage, local ID collision or duplicate result. |
| T05 | Compare ordered, paginated answers against a separate simple set model across generated edits, empty groups, skew, duplicates, contradictions, exclusions and domain restrictions. | Lost or repeated result at a page boundary, stale token accepted, unbounded scan on exhaustion. |
| T06 | Run paired hidden-present and hidden-absent scenarios on every public surface, with a privileged positive control. Revoke access between pages and hook calls. | Hidden identity, change, existence, count or sensitive path exposed. Old token or cache still works. |
| T07 | Mix valid and invalid operations in one batch. Race two writes at one revision. Retry after commit with a lost reply. | Partial index, two winners, duplicate event, wrong receipt, same operation ID accepted for a different payload. |
| T08 | Two owners attach one pair. Detach one, then the other. Retire the last reference in a domain. Compare incremental answers with a fresh view after each step. | Premature removal, missing final removal or invalidating unrelated keys under complete coverage. |
| T09 | Truncate retained history, interrupt compaction, restart after a torn tail, expire a receipt epoch and switch the label space. | Silent missed updates, mixed generations, double apply or treating unknown coverage as an empty change set. |
| T10 | Preview complete and partial reimports, then change the revision before apply. Verify explicit remap, draft retention and restoration from the previous good generation. | Lost local work, implicit delete from partial source, duplicate embedded ID or stale preview committed. |
| T11 | Compare canonical hashes and exact memberships through an independent plain-data reader. Corrupt a dependency, pack, ID and relative path separately. | Load of a conflicting or unsafe package, private data in a public export, or a corrupt cache changing authoritative answers. |
| T12 | Run the Blender-to-Godot exercise in S07. Inspect both placements, a path move and a real source edit. | Wrong node after reimport, erased local edit, changed third-party asset bytes or one-off lookup by filename. |
| T13 | Run C and Rust clients on the same pack, compare bulk results and exercise error buffers, version negotiation and release. | ABI mismatch, leaked buffers, crash at invalid length or a differing result. |
| T14 | Use SCRIBE CLI and Studio to author, inspect, undo, save, reload, validate and export. Reopen export independently. | Dropped symbol kind, imported data mutated, invalid publication or regression in a project with no catalog. |
| T15 | Run physical, political and factory examples, then repeat with an independent reader. Test a NEXUS-only build and SIGIL with NEXUS alone. | An engine, host binding, GUI or simulation clock becomes mandatory. |
| T16 | Mount an immutable catalog, change world permission only, replay without live lookups, then restore with a mismatched pin. | A mark authorizes action, hidden material reaches a decision, or incompatible restore proceeds. |
| T17 | Run the workloads in §8 and check outputs against the reference model before timing. | Wrong answer measured as fast, unrelated scans, runaway memory, lost writes or exceeded budgets. |
| T18 | Install pinned artifacts into empty directories on supported targets. Run the documented quickstart, compatibility suite and rollback drill. | Hidden sibling dependency, stale generated SDK, incompatible binary, missing fixture or unrepeatable recovery. |

For each new test harness deliberately change one expected answer in a disposable copy and demonstrate the named assertion fails. For example, make T04 expect seven net repair matches instead of six. Restore and rerun. Never count zero matched tests or a blanket warning allowance as coverage.

## 8. Size and speed

The following figures are **proposed engineering budgets** for S00, with no measurements claimed. Record a named reference machine, CPU, RAM, OS, compiler, target, build flags, storage and concurrency before accepting budgets. Use release builds, a fixed generator seed and fixed distributions. Keep the initial baseline, the agreed thresholds and later results side by side. Review a budget change explicitly with the workload and reason.

| Profile | Registered references | Distinct symbols | Visible associations | Purpose |
|---|---:|---:|---:|---|
| Small | 1,000 | 100 | 8,000 | Editor startup and interactive edits |
| Production | 100,000 | 10,000 | 800,000 | Normal game and tool operations |
| Large | 1,000,000 | 50,000 | 8,000,000 | Memory, load, skew and compaction |

Run uniform and skewed fixtures. In the skewed case give one symbol to half the catalog, include singletons and unmarked references, duplicate a subset of contributions across scopes and restrict a second observer. Include two equal-sized domains. Report stored contributions as well as effective pairs. Vary unrelated catalog size while holding the queried list and output fixed.

| Initial target | Measurement boundary |
|---|---|
| Production p95 ≤ 10 µs | Warm typed `labels` for eight answers and `find` for the first 32 visible entries, separately, with caller buffers |
| Production p95 ≤ 100 µs | Three-way intersection, smallest posting list ≤ 256, one exclusion, first 32 entries or exhaustion |
| Production p95 ≤ 1 ms | Commit 100 changed contributions in memory with both indexes and hook publication. Report durable flush separately. |
| Production p95 ≤ 16 ms | Single edit to inspector result on a warm local catalog excluding drawing. Measure real import and redraw separately. |
| Production ≤ 2 s | Parse and validate the canonical local package, compile indexes and produce the first query. Record bytes and cold versus warm file cache. |
| Large ≤ 256 MiB | Resident frozen association indexes, including both directions, offsets, visibility and contribution indexes. Also report total resident process size including strings, mappings and allocators. |
| Large ≤ 2× steady catalog memory | Peak live catalog memory during compaction with one pinned old view. Measure scratch space, retained pages and ongoing changes. |
| Zero hot-path allocations after warmup | Within configured scratch and page sizes for ordinary typed single-key reads. No per-frame catalog scan or full rebuild on one edit. |

Run at least five independent samples and 10,000 warm operations per timed query mix. Report p50, p95, p99, worst case, throughput, allocations, postings visited, bytes per contribution and peak memory. Separately report cold loads, save and recovery time, full enumeration, sustained bulk import, repeated single edits, one writer with concurrent readers and time to regain a current view after a gap. Compare against simple scan and set baselines on the same input. Expose queue saturation and bound work even when almost every candidate is filtered. Do not mask stalls behind averages. Gate subsequent releases against measured regressions as well as agreed targets.

## 9. Verification, release and rollback

These are **implementation-time** commands from the workspace root. New targets are deliverables of the indicated stages. Resolve the current sibling paths and lockfiles first. For a standalone package test use a separate directory with only the release dependencies.

```powershell
cargo test --locked --manifest-path blackaxiom-nexus/Cargo.toml --test vocabulary
cargo test --locked --manifest-path blackaxiom-nexus/Cargo.toml --test association_contract
cargo test --locked --manifest-path blackaxiom-nexus/Cargo.toml
cargo tree --locked --manifest-path blackaxiom-sigil/Cargo.toml --edges normal
cargo test --locked --manifest-path blackaxiom-sigil/Cargo.toml --all-targets
cargo test --locked --manifest-path blackaxiom-sigil/Cargo.toml --doc
cargo bench --locked --manifest-path blackaxiom-sigil/Cargo.toml --bench catalog
cargo test --locked --manifest-path blackaxiom-scribe/Cargo.toml
cargo test --locked --manifest-path blackaxiom-host/Cargo.toml
cargo run --locked --manifest-path blackaxiom-sdk/examples/sigil/Cargo.toml
Push-Location blackaxiom-sdk
try {
    cargo run --locked --manifest-path tools/Cargo.toml -- generate
    if ($LASTEXITCODE) { throw "SDK generation failed" }
    cargo run --locked --manifest-path tools/Cargo.toml -- check
    if ($LASTEXITCODE) { throw "SDK verification failed" }
} finally { Pop-Location }
```

Run each check separately and stop the release on any failure. Configure `GODOT` for the SDK check. Add explicit jobs for the external editor demonstration, native smoke client, standalone installation and legacy consumers. Run existing EDICT, ANIMUS, OMEN and ORACLE checks against the new NEXUS pin. Record which targets actually ran. Keep dependency matrix jobs separate from default installation. A fresh standalone build must not fetch unused BlackAxiom packages.

**Release evidence.** Store the specification-to-test map, pins, lockfiles, toolchain versions, schema vectors, fixture commands, benchmark results, editor captures, errors and recovery transcript under the new repository's `verify/release/` with one directory per candidate. Ship the library, CLI, portable schemas, sample pack, independent reader, header and platform builds with checksums, license, quickstart, migration guide and compatibility table. Label experimental adapters explicitly. Verify the documented install from the packaged artifacts. Distribution and publication are separate operations.

**Compatibility and rollback.** Stage NEXUS with matching SCRIBE compatibility changes first. Pin those revisions in SIGIL, then integrate optional tooling and SDK examples. Leave legacy pack generation available. Keep the previous compatible toolchain, catalog generation and dependency lock together. On a failed upgrade pause writes, preserve the failed generation and receipts, restore the last compatible set in isolation, reconcile later acknowledged operations and verify T04, T07 and T10 before reopening. Never strip marks to force a downgrade or silently discard acknowledged edits. Projects without association capabilities continue on their current pins.

**Definition of done.** Every milestone has its exit evidence. T01–T18 pass on the declared matrix. The four ordinary operations work from a clean install on a handcrafted scene. Independent tools recover the same associations from portable data. Reimport preserves ownership, restricted reads remain private, replacement and omission both work, and the agreed costs are measured. A new user can start with a single mark and an existing asset.
