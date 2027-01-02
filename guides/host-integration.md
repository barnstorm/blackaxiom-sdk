# Host integration

The host runs the simulation and shows it. It is the only part that may know a game engine. Start from
[host-rust](../templates/host-rust/src/main.rs) or [host-godot](../templates/host-godot/README.md); both are checked against
the warehouse example.

## The session

There is one session library, `blackaxiom-host`, and in Godot `BlackAxiomSession` over it. It opens an export folder, puts
an engine or your code in each slot, and runs each tick in the right order. **Do not call the engines yourself,** and do
not write a loop that steps them one by one: you would lose the ordering, the authority checks and the saves.

| You want to | Rust (`blackaxiom_host::Session`) | Godot (`BlackAxiomSession`) |
|---|---|---|
| open an export | `Session::open`, then `Session::set_action_route` with `"performs"` | `open`, `set_action_route` |
| let actors know how things are at the start | `Session::perceive_setup`, before the first tick | `perceive_setup`, before the first `step` |
| advance one tick | `Session::step_tick` | `step` |
| advance to the game's own tick, however many that is | `Session::advance_to` | `advance_to` |
| have actors or the story take part less often than the world ticks | `Session::set_schedule`, `Session::set_wake_policy`, `Session::wake` | `set_schedule`, `set_wake_policy`, `wake` |
| have something done at a given tick | `Session::submit_at` | `submit_at` |
| hold the actors or the story out of the ticks | `Session::suspend_part`, `Session::resume_part` | `suspend_part`, `resume_part` |
| have something done | `Session::submit` | `submit` |
| ask what is true | `Session::query` | `query` |
| carry out an actor's actions yourself | `Session::claim`, `Session::host_intents`, `Session::report_outcome_as` | `claim`, `host_intents`, `report_outcome` |
| recover a submitted action | `Session::host_intent_receipts` | `host_intent_receipts` |
| answer the story's requests | `Session::host_requests`, `Session::report_outcome` | `host_requests`, `report_outcome` |
| choose for the actors | `Session::set_decision_point` | `set_host_chooser` |
| save, load | `Session::save`, `Session::load` | `save`, `load` |
| find out why | `Session::explain`, `Session::provider_events` | `explain`, `provider_events` |

In Godot a failed call returns a Dictionary with `error`. Check it every time.

**Queries** answer `{frontier, items}`. Any world answers these kinds:

| `kind` | With | Each item |
|---|---|---|
| `entity_attr` | `entity_id`, `key` | `{value}` |
| `entities_of_type` | `entity_type` | `{id, entity_type, available}` |
| `entity_available` | `entity_id` | `{available}` |
| `facts`, `world_fact` | `subject`, `predicate` | a fact; its `value` |
| `relationship` | `from`, `to`, `dimension` | the value |

EDICT also answers `balance` (`account`, `resource`), `entity`, `entities`, `account`, `accounts`, `relationships`,
`records` (`collection`, and `field` with `equals`), `route` and `authorised`. A host that uses those needs EDICT.

**A receipt** has `operation_id`, `status`, and when refused `code` and `message`. **A request from the story**
(`host_requests`) has `request_id`, `action_type` (the host action), `parameters`, `graph_id`, and `binding_references`:
for each role of the beat, who or what it is (`entity_id`).

**With no actors**, `set_action_route`, `claim`, the chooser and everything about `host_intents` fall away. Delete them
from the template, and leave `animus` out of the features.

## Rules for a host

1. **Submit, then read the receipt.** `queued` means taken, not done. The answer is in the next step's `host_receipts`,
   and the change in its `world_events`. Show the event, not the request.
2. **Never keep your own copy of a fact** and change it. A label on screen may cache one; the world is asked again.
3. **The simulation ticks, the screen has frames.** Step once for each simulation tick and animate between ticks. Do not
   step every frame.
4. **Saves are the session's.** Keep your own state (positions, camera) beside its block, never instead of it. Code is
   not saved: set the chooser and providers again after a load.

## Choosing history windows

Use `set_retention_policy` on the session and read the effective overrides with
`retention_policy()`. Pass only the keys to change. Use null to reset a key.
An absent slot cannot honor a limit. A game that owns the world manages its own history.

| Window | What to account for |
|---|---|
| `world_ticks` | Saved EDICT events. A paused reader can require an older suffix. Live history remains available until reload. |
| `agency_ticks` | ANIMUS closed intents and outcomes. Allow at least the longest retry interval of any executor, including disconnected clients. Older retries can appear new or name a forgotten intent. |
| `agency_receipts` | Number of final EDICT answers to retain after delivery to ANIMUS. Zero releases them immediately. Leave unset to keep the full retry history. |
| `agency_events`, `coordinator_events` | Counts of decision and coordination events. Allow room for bursts between a reader's polls. |
| `max_selection_traces`, `max_activation_trace`, `max_journal_events` | OMEN diagnostic and narrative history. Keep at least two journal entries to accommodate a compaction summary. |

If a reader gets `HISTORY_GAP`, refresh the permitted state at a current frontier and resume from
its cursor. The world's error includes `details.retained_from` and `details.head`. Reading just the
remaining suffix cannot reconstruct missing effects. `STALE_CURSOR` reports a cursor beyond the head.

### Choosing a receipt window

For games that run ANIMUS with EDICT, call `session.set_retention_policy({"agency_receipts": 128})`
to keep the latest 128 delivered actor answers across the roster. The count is independent of ticks.
Enable it before running the simulation. Existing saves retain earlier receipts whose delivery the
session cannot prove. Leave the window unset if you need arbitrary historical queries by operation ID.

The session acknowledges numbered actor actions, goal changes and belief updates after delivery.
These streams use ascending sequence numbers or ticks. Keep full history if your producer
can send previously unseen, older observations for the same actor and fact out of order.
Use your own prefix for game commands. The agency owns `intent.` and the goal and belief streams
under its instance ID. Game submissions, held commands and pending answers retain their retry keys.
For a retained key, the original payload returns its original receipt and a changed payload gives
`DUPLICATE_CONFLICT`. An expired key returns `STALE_CURSOR` even after restore. Never resubmit
that action under a fresh ID. Increasing the count or resetting it to null cannot recover expired results.

Rebuild the library before enabling the window. EDICT writes checkpoint version 6 once the first
acknowledgement is recorded. It saves recent answers, the highest closed number per stream and
outstanding exceptions. With no acknowledgements, trimmed histories use version 5 and full histories
use version 4. All three load in the updated reader. Game commands, new streams, live world state,
pending work and recordings can still grow. Measure the entire save at the intended campaign length.

### Checking the actor backlog

For actor scheduling, `actor_backlog()` reports work still due at the boundary. A completed action
may wake an actor again in the same tick. Track the oldest due tick across updates to distinguish a
fresh wake from a stalled decision. Deferred event and observation counts describe delivery separately.

## Loading a save from an earlier export

**Keep the original export with every shipped release.** Keep the save block and an untouched backup too.
`Session::load` and Godot `load` check the export and the individual packages. A matching version string
alone is insufficient. If the game has no approved transition for this save, open its original export.

For a compatible transition, the game selects the archive by the save's `export_hash`. Use trusted release
files for that archive. Finish any recording against its original export first. Pass the target export folder,
the saved block and a migration object to `Session::load_migrated` or Godot `load_migrated`. Supply the
**parsed original JSON objects** for changed files. Omitted files must still match the old export.

| Migration key | Original file | Changes the host accepts |
|---|---|---|
| `previous_world` | `.edictpack.json` | Report titles and bodies, same-type scalar values for existing initial entity attributes, package version |
| `previous_agency` | `.animuspack.json` | Initial values for existing actor needs and preferences, perception confidence, belief decay rates and thresholds, package version |
| `previous_symbols` | `.symbols.json` | Version and corresponding file hash with the same vocabulary and bindings |
| `previous_pack` | `.cngpack.json` | OMEN's archive and replacement rules under sections 27.3 and 27.4 of its specification |

For example, an update to report text and perception confidence can use the following Rust call.
Here `old_world` and `old_actors` are the two archived package objects.

```rust
let migration = nexus::Value::map([
    ("previous_world", old_world),
    ("previous_agency", old_actors),
]);
let (session, report) = Session::load_migrated(dir, world_id, &save, None, false, &migration)?;
```

The saved world and actors keep their progress. New starting values apply to new sessions. Future
observations and reports use the updated rules. The host refuses removed, reordered or incompatible
world and actor definitions, naming the record when possible, for example
`agency.agents[agent:ada].archetype`. The actor bindings file must stay identical.

For an OMEN rename, include `graph_replacements` keyed by the old graph ID. Key `node_replacements`,
`role_replacements` and `obligation_replacements` by the destination graph ID, then by the old record ID.
Each value is the new ID. OMEN validates the resulting records before play resumes.

Check `mismatched` in the report. An actor or narrative content identity change can change that slot's hash.
Write a new save and confirm that ordinary load opens it against the target export before replacing a slot.
A refusal leaves the original block available to the previous release.

## Carrying out an actor's action

By default the world carries out what actors decide, unseen. Claim an actor when its actions must happen on screen:

```text
claim(actor, "host:view")
step                     -> host_intents has {id, actor, action, performs, params, executor, epoch, ...}
play it
 |- it happened          -> submit {intent, executor, epoch}. The world commits or refuses.
 |                          Next step: host_receipts has the answer -> report it.
 '- it could not (blocked) -> report ok = false with your own code. Submit nothing. The actor thinks again.
release(actor)           when nobody is watching any more
```

Submit the held intent by its id, as above. Do not build the same command again under the host's name: the world would not
know whose act it was. `epoch` stops an old owner from finishing an action that has been handed to someone else.

After loading, restore the physical executor and re-register providers before dispatch. Match each receipt in
`host_intent_receipts()` by `operation_id` to the held intent's `id` in `host_intents()`. This works in
Rust, Godot and Python. The [Godot helper](../templates/host-godot/README.md) does this on its first step.

| What survived the checkpoint | What to do |
|---|---|
| Held intent without a submission | Reconcile physical progress and resume or refuse under the current lease. |
| Pending or reconciling receipt | Wait for the same operation in a subsequent tick's `host_receipts`. Never replay the physical action or submit another operation. |
| Final receipt | Report the outcome once using the held executor and epoch. Only `completed` means success. |

Receipt lookup leaves the world untouched. The receipt remains available until executor confirmation.
An old save may require looking up the original operation at the restored world provider. A custom world
must preserve its operation IDs and answers across checkpoints.

The same actor can be claimed and released in play. Nothing else in the project changes, and that is the test that your
content is right: it must come out the same with nobody watching.

## Before you write the loop

Use the template's host as it is and connect one handler to it. In trials with coding agents the loop itself came
out right every time. What went wrong was the names:

- **The game has its own names** for its things and its orders. Change the game's side to the content's names. A
  table or file that joins the two is a second vocabulary, and every new action then needs a new line in it.
- **An action is done when the game says it ended,** not when the game took the order.
- **One place steps each session.**
- **What happens in the game reaches the session as a declared command,** made in the content's terms where the game
  makes the event, and every answer is read.

The [host loop skill](../skills/blackaxiom-host-loop/SKILL.md) has the handler, the cases and a check to run on
the game's code:

```text
python -I skills/blackaxiom-host-loop/scripts/check_host_loop.py <game folder> --export <export dist folder>
```

## How fast it is

Measured on one machine (Ryzen 9 5900HX, Windows, release build) with actors who sleep, work and talk, and who see
everyone in the place they are in. A tick runs on the thread that calls it.

| Actors | Usual tick | Busiest ticks (95 in 100 are shorter) |
|---|---|---|
| 10 | 0.7 ms | 2.5 ms |
| 100, in places of ten | 12 ms | 30 ms |
| 400, in places of ten | 56 ms | 130 ms |
| 1,000, in places of ten | 125 ms | 275 ms |
| 100, all in one place | 12 ms | 90 ms |
| 400, all in one place | 60 ms | 1.4 s |

- **Godot adds about a third.** Each step's report becomes Godot values: the 100 actors in places of ten take 16 ms there,
  and 40 ms in the busiest ticks.
- **Build with `--release` to play or to measure.** A debug build takes four times as long.
- **A crowd costs its square.** Everyone in a place perceives what everyone there does. Use more and smaller places
  before you cut the number of actors.
- **A tick is not a frame.** Nothing needs the next tick until it is due: step on a timer, animate in between. If a busy
  tick is longer than a frame you can spare, tick less often or, in Rust, open and step the session on a thread of its own
  (it cannot move to another thread afterwards).
- **A save grows with the history.** With those 100 actors it is 18 MB and 0.3 s after 3 days of 24 ticks, and 116 MB and
  2.2 s after 30: the world keeps every event. A tick does not slow down with age.

These are examples, not promises: measure your own project, with its busiest place full.

## Whose turn, and how often

One place in the game steps a session, and nothing else does. Inside the session the parts need not all take part in
every tick:

- **The world takes part in every tick.** It has no interval. Tick it as often as game time moves.
- **Actors and the story can have an interval:** `set_schedule("agency", 15, 0)` asks the actors every fifteenth tick,
  `set_schedule("narrative", 30, 7)` the story every thirtieth, seven ticks off. A part that is not due is asked
  nothing, and what happened meanwhile is handed to it at its next tick, each event once.
- **A wake brings a part in early.** `set_wake_policy("agency", ["wh:shortage"])`: when the world commits one of those
  events, the actors take part in the next tick, and that tick's report names the event under `ran.agency.woken_by`.
  A woken actor perceives, decides and acts in that tick. `wake(part, reason)` is the game's own.
- **`advance_to(tick)` visits every tick** up to the one given and returns one report for each, so a frame that
  covers five ticks gets the same result as five frames that cover one. Give it the game's tick and the session's
  time is the game's time: content can then say "within 90 ticks" and mean it.
- **`submit_at(tick, command)`** has a command take effect in a tick the game names. Its receipt is in that tick's
  report, under `host_receipts`.

- **Hold a part out altogether** with `suspend_part("agency")`, in a menu or a cutscene: the world goes on, the
  actors are asked nothing, and `resume_part` shows them everything they missed, in order and once.
- **One caller owns the clock.** `set_clock_owner("game:clock")` names it. `step`, `step_tick` and `advance_to` tick in
  its name, so they do not catch a second stepper; a game that wants one to fail has every caller name itself with
  `step_tick_as(caller, tick, budget)`, which refuses anyone but the owner.
- **The budget is how much one tick may do,** not how long it may take: how many events a part is shown, how much
  the world and the actors work. What is over waits for a later tick. `step()` uses 1000, and in Godot a budget
  below 1 means that default. A budget of 1 shows the actors one event a tick: they fall further behind every tick,
  react late, and nobody is promoted until they reach the event that promotes them. No report says they are behind.
- **Under load, delay and do not drop.** `set_agency_queue_depth(n)` bounds what the actors perceive in one tick and
  carries the rest to the next. `set_limits` bounds what may wait; a command over a limit is refused, not lost.
  `set_observation_demand(actor, 0..1000)` tells an actor's fidelity policy how closely it is being watched.

A new session stands at tick 1, so the first `step` is tick 2. [schedule_check.gd](../templates/host-godot/schedule_check.gd)
runs all of this on the warehouse.

## Your own world

A game that already has a world keeps it. Implement the world slot and leave EDICT out:

- Godot: a node like [world.gd](../templates/host-godot/world.gd), passed to `open`.
- Rust: a type that implements `nexus::Provider`, `Advance` and `Checkpoint`, given to `Session::open` as a `HostWorld`.
  `blackaxiom-host/tests/support/mod.rs` has a small complete one.

It reads the same export: `<world>.edictpack.json` has what exists under `initial_records`, as plain data. It must

- take each operation id once, and answer a repeat from its receipt;
- change nothing until it is advanced, so that no event can be seen before its tick;
- emit an event for every change (and `entity.attribute_set` for attributes), or actors and developments are blind.

The authored `world_actions` and `rules` are EDICT's to run. Your world does in its own code what they say.

## Leaving parts out

Each engine is a Cargo feature of `blackaxiom-host` and `blackaxiom-godot`: `edict`, `animus`, `omen` (on by default) and
`oracle` (off; in `blackaxiom-host`). Turn off what you do not use. A project turns parts off in `modules`.

## Other hosts

C: each engine has a header in its `include/` folder, but the composed session has no C interface. Unity, Unreal, C# and
network transports: not built (see `open` in [RELEASE-MANIFEST.json](../RELEASE-MANIFEST.json)). Say so; do not improvise
one inside a game.
