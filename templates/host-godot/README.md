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

Use `host.step(1)` to limit the tick's work and `host.step()` for the default budget. Before treating an actor's
silence as a decision, read `host.actor_backlog()`. A positive `missed_decision_windows` counts actors still due,
sets `decision_starvation_risk` and gives the earliest due tick in `oldest_due_decision_tick`. Delivery has
separate counts in `deferred_events` and `deferred_observations`. Their `oldest_age_ticks` is null when both
queues are empty. These figures cover the whole agency. A session without an agency reports `MISSING_CAPABILITY`.

`check.gd` runs the warehouse example with EDICT and with `world.gd`. It then runs `backlog_check.gd` against the
alife export, exhausts a decision budget, fills a bounded perception queue, and checks recovery after each.
Export both examples first. The second path defaults to the alife example beside the warehouse example.

```powershell
& $env:GODOT --headless --path . -s res://check.gd -- ../../examples/warehouse/dist ../../examples/alife/dist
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
