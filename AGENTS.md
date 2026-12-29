# For any coding agent

**Using BlackAxiom in a project:** read [SKILL.md](SKILL.md) and follow it. It is plain Markdown and holds for every agent;
the block at its top is only for tools that load skills. Decompose the requirement before writing anything.

**Changing this SDK:**

- It is a layer of knowledge over the repositories, not an engine. It holds no runtime code, and no rule that a
  specification does not already hold. Point to a specification instead of restating it.
- The package directories under `specs/`, `schemas/` and `RELEASE-MANIFEST.json` are generated. Never edit them. Hand-written parts of the manifest are in
  `tools/notes.json`.
- Every project, pack and host here must run. When the repositories move, or after any edit:

  ```text
  cargo run --manifest-path tools/Cargo.toml -- generate
  cargo run --manifest-path tools/Cargo.toml -- check
  ```

  Set `GODOT` to the Godot console executable to include the Godot host. `python tools/release_check.py` runs `check`
  and then Godot from its release archive.
- The Release workflow on GitHub names tested commits in the manifest every night (`tools/nightly.py`). It commits only
  generated files. Release notes are still written by hand.
- `check` also refuses a dead link, a JSON block that does not parse, a `core:` name no engine has, and a session method
  the host library does not have. A statement it cannot check, check by running it before you write it.
- Say "actors", and "roster" for the list of them.
