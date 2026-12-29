# Installation

## The repositories

Needed: Git, and a current stable Rust toolchain. For Godot: 4.7.

The repositories must lie beside each other and beside this folder. They are not published as crates.

```text
work/
  blackaxiom-sdk/
  blackaxiom-nexus/   blackaxiom-edict/   blackaxiom-animus/   blackaxiom-omen/
  blackaxiom-oracle/  blackaxiom-host/    blackaxiom-scribe/
  blackaxiom-sigil/                                            optional private catalog provider
  blackaxiom-godot/                                            only for Godot; private, ask for access
```

```powershell
./blackaxiom-sdk/installation/get-repositories.ps1
```

```bash
./blackaxiom-sdk/installation/get-repositories.sh
```

Each clones what is missing at the commit in [RELEASE-MANIFEST.json](../RELEASE-MANIFEST.json), and **leaves a folder that
is already there as it is**, saying so if it is at another commit. Add `-Godot` (or `--godot`) for the Godot binding.

SIGIL is optional and private. Use `-Sigil` in PowerShell or `--sigil` in the shell installer for access to the full catalog. The [independent reader and examples](../guides/association-discovery.md) work with NEXUS alone. Both optional flags may be combined.

Then see [QUICKSTART.md](../QUICKSTART.md), step 2.

## Giving the skill to an agent

The skill is this folder. Link it rather than copy it, so that it stays with the repositories it describes.

Claude Code, for you in every project:

```powershell
New-Item -ItemType Junction -Path "$HOME/.claude/skills/blackaxiom" -Target (Resolve-Path blackaxiom-sdk)
```

```bash
ln -s "$(pwd)/blackaxiom-sdk" ~/.claude/skills/blackaxiom
```

For one project only, put the link in that project's `.claude/skills/` instead.

For a separate `$blackaxiom-placement` entry, link [the placement folder](../skills/blackaxiom-placement/SKILL.md)
using `blackaxiom-sdk/skills/blackaxiom-placement` as the source and `blackaxiom-placement` as the link name.
Keep its `references/` and `agents/` directories together with `SKILL.md`. The main SDK skill also links to it directly.

Codex and other agents that read `AGENTS.md`: add this line to the project's own `AGENTS.md`, with the right path.

```text
Before designing or writing anything that uses BlackAxiom, read ../blackaxiom-sdk/SKILL.md and follow it.
```

## Checking it

```powershell
cargo run --manifest-path blackaxiom-sdk/tools/Cargo.toml -- check
```

It builds SCRIBE, runs every project, pack and host in the SDK, and says if the repositories have moved on from the
manifest. The first build takes a few minutes.
