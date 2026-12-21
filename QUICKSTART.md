# Quickstart

**Want to see a living simulation first?** Once SCRIBE runs, try the
[missing witness comparison](examples/alife/README.md). One move prevents a report
without preventing the fight. The [example index](examples/README.md) pairs inputs
with observable consequences for games, institutions and supply networks.

From nothing to a running host. You need Git and a current stable Rust toolchain.

**1. Get the repositories, side by side.** Cargo finds each by its path beside the others.

```powershell
git clone https://github.com/barnstorm/blackaxiom-nexus
```

Do the same for `blackaxiom-edict`, `-animus`, `-omen`, `-oracle`, `-host` and `-scribe`, or run
[installation/get-repositories.ps1](installation/README.md), which also checks out the commits this SDK was checked against.

For discovery over existing content, follow the [six SIGIL cases](guides/association-discovery.md). Use the installer to obtain matching commits. The comparison with SIGIL requires the optional private checkout.

**2. Build SCRIBE.**

```powershell
cargo build --manifest-path blackaxiom-scribe/Cargo.toml --bin scribe
```

The program is `blackaxiom-scribe/target/debug/scribe`. The rest of this page calls it `scribe`.

**3. Run the smallest whole project.** A lamp goes out, its keeper notices and lights it, and the development that was
waiting for light closes.

```powershell
scribe run blackaxiom-sdk/templates/project-full
```

```text
PASS run:relit (The lamp goes out and its keeper lights it)
  ok   from_belief The keeper acted on what it believed: observed {"citing":1,"intents":1}
  ok   once It was lit once: observed 1
  ok   lit The world says it is lit: observed true
  ok   closed The development closed: observed 1
```

Nobody scripted the keeper. Read [its project.json](templates/project-full/project.json): it is short, and has one of each
thing. The word `lit` is the same word in the world, in the keeper's belief and in the test.

**4. Make it yours.** Copy the folder, rename `my:` to your own namespace, and change one thing at a time:

```powershell
scribe validate my-project
```

**5. Look at it.** The studio has a view for each engine over the same file.

```powershell
scribe studio my-project
```

**6. Export it and put a host on it.**

```powershell
scribe export blackaxiom-sdk/examples/warehouse
```

```powershell
cargo run --manifest-path blackaxiom-sdk/templates/host-rust/Cargo.toml -- blackaxiom-sdk/examples/warehouse/dist
```

Next: [SKILL.md](SKILL.md) for how to divide a requirement, and [guides/host-integration.md](guides/host-integration.md)
for Godot.
