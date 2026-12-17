# Templates

Copy one; do not edit it here. Each is run by `sdk check`.

| Template | Use it when |
|---|---|
| [decomposition.md](decomposition.md) | always, first: who owns what in the requirement |
| [project-world](project-world/project.json) | only rules and state matter: records, approvals, board games, economies |
| [project-narrative](project-narrative/project.json) | only developments matter, and something else reports the events |
| [project-per-thing](project-per-thing/project.json) | every ticket, invoice, guest or theft has its own development, and things are made in play |
| [project-full](project-full/project.json) | someone in the world should act by themselves, and it should lead somewhere |
| [host-rust](host-rust/src/main.rs) | a headless program, a server, or a Rust engine |
| [host-godot](host-godot/README.md) | a Godot 4.7 game |

To see how others have approached a subject, look at the [domain sketches](../domain-packs/README.md). To add to a project
that exists, write a design and use `scribe generate`.

After copying a project, replace the `my:` prefix, `project.id`, `project.world_id` and the labels. `world_id` becomes the
name of the exported files. After copying a host, correct the paths in its `Cargo.toml`.
