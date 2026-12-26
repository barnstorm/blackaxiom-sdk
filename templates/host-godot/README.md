# Godot host

For Godot 4.7. `host.gd` is the host; use it as it is. `chooser.gd` and `world.gd` are optional: use one only if your game
chooses for actors, or is the world itself.

1. Build the library and copy it into `bin/`. Build it with the engines you use. Keep `--release`: a debug build takes four
   times as long for each tick.

   ```powershell
   cargo build --release --manifest-path ../../../blackaxiom-godot/Cargo.toml
   ```

   ```powershell
   Copy-Item ../../../blackaxiom-godot/target/release/blackaxiom_godot.dll bin/
   ```

2. Copy `blackaxiom.gdextension`, `bin/` and `host.gd` into your project, and your export folder too.
3. Use it:

   ```gdscript
   var host := BlackAxiomHost.new()
   add_child(host)
   host.world_event.connect(_show)
   host.action_wanted.connect(_animate)     # later: host.action_shown(intent.id)
   host.task_wanted.connect(_do_task)       # later: host.task_done(request.request_id)
   host.start("res://sim/dist", "warehouse", ["wh:shortage_followup"])
   host.claim("agent:wren")
   # then, on a timer and not every frame:
   host.step()
   ```

`check.gd` proves all of this without a window, on the warehouse example: once with EDICT as the world and once with
`world.gd`. Both give the same result at the same ticks.

```powershell
& $env:GODOT --headless --path . -s res://check.gd -- ../../examples/warehouse/dist
```

`schedule_check.gd` does the same for the session's clock: actors asked every third tick, the story every fourth, an
actor woken by an event, every tick visited up to a target, a command due at a tick, a tick refused from anyone but the
clock owner, the limits, and actors held out of the ticks and let back.

```powershell
& $env:GODOT --headless --path . -s res://schedule_check.gd -- ../../examples/warehouse/dist
```

The first `--import` of a project crashes after it has saved. That is known; run it again.

The export folder is opened by the library, not by Godot: give it a real path on disk
(`ProjectSettings.globalize_path`), and ship the folder beside the game rather than inside the `.pck`.
