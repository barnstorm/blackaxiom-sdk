# Installation

## From a source archive

Extract the entire archive into an empty directory. Check its SHA-256 against the
checksum provided with it and keep the eight folders beside each other. `COMMITS.json`
identifies the source revisions. The private Godot binding is excluded. No Git
checkout is necessary. Cargo still needs the external crates in the lockfiles.

From that directory, build SCRIBE and check its command catalog.

~~~powershell
cargo build --locked --release --manifest-path blackaxiom-scribe/Cargo.toml --bin scribe
./blackaxiom-scribe/target/release/scribe catalog
~~~

For maintainers, after verification, run
`python blackaxiom-sdk/tools/package-release.py candidate.zip` from the directory
containing clean sibling Git checkouts. The packager checks the generated pins,
reads only committed files, refuses an existing output, and prints the archive's
SHA-256. Release checks that compare Git revisions run in the checkouts before packaging.
The archive is for building and using the libraries.

## From Git repositories

The clone scripts require commits available on their remotes. An unpublished
candidate must use the archive or the corresponding local Git checkouts.

Needed: Git, and a current stable Rust toolchain. For Godot: 4.7.

The repositories must lie beside each other and beside this folder. They are not published as crates.

```text
work/
  blackaxiom-sdk/
  blackaxiom-nexus/   blackaxiom-edict/   blackaxiom-animus/   blackaxiom-omen/
  blackaxiom-oracle/  blackaxiom-host/    blackaxiom-scribe/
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
