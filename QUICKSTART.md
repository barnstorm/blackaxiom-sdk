# Quickstart

You need a current stable Rust toolchain. For a source archive, extract the whole archive,
open the directory containing `COMMITS.json`, and start at step 2. Cargo may need to fetch
third-party crates. The archive contains the BlackAxiom dependencies beside each other.

This candidate uses local ANIMUS, OMEN, host and SCRIBE commits. A Git installation needs
those exact [pins](RELEASE-MANIFEST.json). Until published, use the source archive for
this candidate. For the public release use the matching `v0.1.0` SDK and repositories.

**1. Get the repositories, side by side.** Cargo finds each by its path beside the others.

```powershell
git clone https://github.com/barnstorm/blackaxiom-nexus
```

Do the same for `blackaxiom-edict`, `-animus`, `-omen`, `-oracle`, `-host` and `-scribe`, or run
[installation/get-repositories.ps1](installation/README.md), which also checks out the commits this SDK was checked against.

**2. Build SCRIBE.**

```powershell
cargo build --locked --manifest-path blackaxiom-scribe/Cargo.toml --bin scribe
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
