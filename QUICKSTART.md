# Quickstart

Run the commands from the directory containing `blackaxiom-sdk`. Pick your installation.

- **Windows agent kit** — extract it, run `$env:Path = (Resolve-Path ./bin).Path + ";" + $env:Path` in PowerShell and go to step 3. The CLI works without Rust. Building a host requires the matching sources and Rust.
- **Linux agent kit** — extract it on a Linux filesystem, run `export PATH="$PWD/bin:$PATH"` from the extracted directory and go to step 3. For WSL use the Linux shell.
- **Source archive** — extract it, open the directory containing `COMMITS.json` and start at step 2.
- **Git** — start at step 1 in a new directory. These instructions use the `release-authoring` branch. For the tagged version use `v0.1.0` throughout.

Source builds need stable Rust and a linker. Cargo may need to fetch third-party crates.

**1. Get the repositories, side by side.** Cargo finds each by its path beside the others.

```powershell
git clone --branch release-authoring https://github.com/barnstorm/blackaxiom-sdk
./blackaxiom-sdk/installation/get-repositories.ps1
```

Skip the clone if this SDK is already present. The [installer](installation/README.md) checks out the exact [pins](RELEASE-MANIFEST.json). In a POSIX shell use `sh ./blackaxiom-sdk/installation/get-repositories.sh` in place of the PowerShell script.

**2. Build SCRIBE.**

```powershell
cargo build --locked --manifest-path blackaxiom-scribe/Cargo.toml --bin scribe
$env:Path = (Resolve-Path ./blackaxiom-scribe/target/debug).Path + ";" + $env:Path
```

The second line puts SCRIBE on the current PowerShell session's path. In a POSIX shell use `export PATH="$PWD/blackaxiom-scribe/target/debug:$PATH"` for that line.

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

**4. Make it yours.** Copy the source into a fresh folder. Rename `my:` consistently to your own namespace and change one thing at a time.

```powershell
New-Item -ItemType Directory my-project -ErrorAction Stop
Copy-Item blackaxiom-sdk/templates/project-full/project.json my-project/
scribe validate my-project
scribe run my-project
scribe export my-project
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
