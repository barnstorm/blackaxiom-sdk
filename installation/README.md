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

Start in a fresh directory. Authenticate Git for the private SDK repository. Clone the SDK once, then run the installer for your shell from the same directory. The seven dependencies of the default install are public.

~~~sh
git clone --branch release-authoring https://github.com/barnstorm/blackaxiom-sdk
~~~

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
sh ./blackaxiom-sdk/installation/get-repositories.sh
```

Each installer clones missing repositories at the exact commits in [RELEASE-MANIFEST.json](../RELEASE-MANIFEST.json).
Existing folders are left untouched. The installer stops if a dependency is at another revision, has local changes or is not a Git checkout root. Keep that workspace and start in an empty directory. Add `-Godot` (or `--godot`) for the private Godot binding only if you have access.

Then see [QUICKSTART.md](../QUICKSTART.md), step 2.

For Linux and WSL, work in the Linux home directory. With a Linux Rust toolchain, run this after the shell installer.

~~~sh
cargo run --locked --manifest-path blackaxiom-scribe/Cargo.toml --bin scribe -- run blackaxiom-sdk/templates/project-full
~~~

The Linux agent kit also works without a source build. Extract the complete archive on a Linux filesystem and run `./bin/scribe run blackaxiom-sdk/templates/project-full` inside the extracted directory. The supplied executable targets x86-64 Linux with glibc.

## Giving the skill to an agent

The skill is this folder. Keep all its files together. If you already have a skill installed, inspect its path and any local changes before updating. Do not overwrite another installation.

For agents using the shared user skills directory, run this from the directory containing the SDK in PowerShell.

~~~powershell
New-Item -ItemType Directory -Force "$HOME/.agents/skills" | Out-Null
New-Item -ItemType Junction -Path "$HOME/.agents/skills/blackaxiom" -Target (Resolve-Path blackaxiom-sdk)
~~~

The skill supplies instructions and schemas. Give the agent the path to the matching SCRIBE executable as well.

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
