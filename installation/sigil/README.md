# SIGIL integration

[Initial design plan](plan.md) · [Workspace guidance](workspace-guidance.md) · [Current pins](../../RELEASE-MANIFEST.json) · [Example guide](../../guides/association-discovery.md)

The design plan records the original proposal. For shipped behavior use the pinned [catalog specification](https://github.com/barnstorm/blackaxiom-sigil/blob/3568477668e4a9dff47eda01e033f3c8add65d30/SPECIFICATION.md). The single-writer editor updates sorted lists in place and merges dense changes. Runtime views are immutable. A full checkpoint includes recovery receipts. Hosts enforce access, eligibility and retention. Only public projections belong in a player build. Vocabulary names remain public.

## Windows x64 verification

The [qualification results and reproduction commands](https://github.com/barnstorm/blackaxiom-sigil/tree/3568477668e4a9dff47eda01e033f3c8add65d30/verify/release/qualification) require SIGIL repository access. Tests covered standalone installation, the native reader, Blender and Godot reimport, SCRIBE Studio authoring, two interchangeable providers and rollback from a damaged checkpoint with two acknowledged operations.

| Sample | Measurement |
|---|---|
| 100k references and 800k contributions, Windows file cache bypassed | 0.935–1.542 s through first lookup |
| 50,040 changed rows, complete preview | 0.516 s median across ten previews |
| One million references with one prior snapshot retained | 1.51 times steady live allocations |
| Small Studio project, undo and redo | 113.4 ms and 116.7 ms p95 through two animation frames |

The CLI and native interface cap input at 256 MiB. The largest test used Rust. Device caches, physical power failures and large Studio redraws were outside the measured scope. Distribution signing and platform certification are separate from this branch.
