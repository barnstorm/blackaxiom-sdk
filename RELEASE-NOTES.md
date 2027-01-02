# BlackAxiom release notes

## 2027-01-01 · Reserved settlement and action recovery

EDICT now settles an accepted commitment from its own matching reservation and charges only
any shortfall to free stock. Other commitments keep their holds. Rebuild the world provider
or its binding. Existing accepted commitments can settle without an extra deposit.

Rust, Godot and Python 0.8.0 expose `host_intent_receipts()`. After loading, reconcile
submitted work before dispatch as shown in the [host guide](guides/host-integration.md).
For Godot, update the extension and `host.gd` together and use `host.restore` for saved sessions.
The game still restores physical progress and registers any required providers.

Existing saves load without migration. The session now keeps a submitted action's answer until
executor confirmation. For earlier saves it uses the saved queue and the restored world's receipt
lookup. If a custom world discarded a delivered receipt before an old save, the session cannot
distinguish that action from unsubmitted physical work. Reconcile that case with the executor
before resuming. The EDICT checkpoint and C ABI versions are unchanged.

## Unreleased · Scene placement

The [placement skill](skills/blackaxiom-placement/SKILL.md) includes a host algorithm design for indoor and
outdoor scene authoring in game engines and modeling tools. The [Python examples](examples/placement/README.md)
extend a workshop and a quay using the BlackAxiom wheel and SCRIBE. Blender and Godot are optional preview hosts.
Games need no changes or new runtime dependencies. Existing saves still load.

## 2026-12-29 · ORACLE search memory estimates and belief digests

The Rust calls `search_table` and `search_belief` now count inline work counters once.
They no longer reserve space for separate counter maps. Some searches fit smaller
memory limits as a result. These figures remain estimates, with no hard memory guarantee.

Rebuild consumers of these calls against ORACLE `06b1a1e`, pinned in the release manifest.
If you cache belief input digests, invalidate or recompute them. Both `search_belief`
and `search_belief_in` now hash inputs under `oracle.search.belief/1`.
Ordinary table digests and offline sampling job digests are unchanged.

No save migration is required. The saved-job format is unchanged, and completed
jobs keep their recorded digest. This update adds no new live provider or binding.

## 2026-12-29 · ORACLE typed decision utilities

ORACLE now ships standalone typed operations for assignment, scheduling, search and dense planning.
A game can use these without the full provider runtime. The Godot binding exposes them as
`BlackAxiomUtilities`. Existing saves still load; no engine formats changed.

This release used ORACLE `81e7415` and the Godot binding `3b6f0b6`. Use the
release manifest for current commits.

- **Assignment** (bounded, interruptible, cancellable): augmenting-path, greedy and Hungarian
  solvers behind a typed registry. A pending job keeps its recorded solver across table changes (U12).
- **Scheduling** uses a flow solver with no live memory or latency guarantee.
- **Offline search:** belief-stack with hidden-information model. Live search through a real
  provider is unproven; the release notes the offline case only.
- **Dense planning** is experimental behind the `typed-planning` feature.
- **Provider adapter framework:** typed adapter trait with `begin_restart` for save/restore.
  Selection tables, solver registration and cooperative cancellation between units of work.
- **Bindings:** C (`oracle_utilities.h`) and Python (`oracle` package) cover assignment, scheduling,
  search, planning and validation. Conformance fixtures in `tests/fixtures/conformance/`.

In this release the bounded placement and optimization solvers, `planning::plan`
and the general model-based `search` entry point refuse requests. Owned-table
search and the explicitly offline search interface are available separately.

## 2026-12-29 · Python 0.7.0

The Python binding now covers 40 more session methods. The engines, the host library and the Godot binding
behave as before, so a game that does not use Python has nothing to do. Existing saves still load.

- **Replay:** `Session.replay_recording` checks that a recorded run repeats, and `Session.compare_recordings`
  finds where two runs part. Read `identical` in the answer, because a call that finds a difference still succeeds.
- **Running a world:** name a clock owner, hold a failed part and resume it, set queue limits and open a session
  under a deployment profile.
- **Actors:** set promotion rules, hand over execution, reserve resources and change how cohorts are represented.
- **Generated classes** now type and check `fixed`, `symbol`, `list` and `map` fields.

**Before upgrading Python code from 0.6.0:** a value of the wrong type in one of those four kinds of field used
to pass and now raises an error. Fix the value, then generate your modules again to get the new types.

**Before you rely on a replay:** direct calls to `hand_off`, `start_activity`, `submit_agency`,
`acquire_reservation` and `release_reservation` are not recorded, so a replay can part from a run that made them
midway. Make those calls before you start recording. Saves are not affected.

Python still cannot supply a decision or promotion callback, or set a timeout for one. The Python repository's
`SESSION.md` groups every method by task.

The manifest is now updated by a nightly run that tests the engines, Python and Godot first. The Godot binding
has an MIT licence, and it and SIGIL are public.

## 2026-12-28 · Python joins the release

The [release manifest](RELEASE-MANIFEST.json) now names the Python binding, version 0.6.0. Its wheel is
built and tested at the manifest's engine pins. The engines have not changed, so a game that does not use
Python has nothing to do. Existing saves still load.

- `Session.load_migrated` opens a save in a changed export, given the archived packages that changed.
  See [loading a save from an earlier export](guides/host-integration.md#loading-a-save-from-an-earlier-export).
- `Session.narrative_requests` lists every open request of a story, with those the host library sends to the
  world. `host_requests` still lists only the ones the game must answer.
- `Session.narrative_input` sends a command straight to a story, such as `core:instantiate_graph`.
- The build now fails when the host library or SCRIBE offers something that Python neither covers nor lists.
  `capabilities.json` in the Python repository lists what is not bound yet, including clock ownership,
  promotions, recording replay and callbacks into Python.

The wheel is tested on Windows x64 with CPython 3.11 and targets its stable ABI. Rebuild from source for 0.6.0. Code written for
0.5.0 needs no change.

## 2026-12-26 · Actor receipt retention

Rebuild with EDICT `a43a3c08` and Host `e165e986` together. In a session that uses both
EDICT and ANIMUS, `set_retention_policy({"agency_receipts": 128})` keeps the last 128
delivered actor results in memory and in saves. Zero retires each answer on delivery.
The default keeps full retry history. See [choosing a receipt window](guides/host-integration.md#choosing-a-receipt-window).

- An identical retry of a retained command returns its original answer. A different payload under
  that ID still fails. The session protects pending work, delayed executors and game-issued commands.
- Retired numbers cannot run again. They return `STALE_CURSOR` even after reload. Keep the
  default for producers that can supply older, previously unseen observations out of order.
- EDICT writes checkpoint format 6 once it records acknowledgements. Upgrade every reader first.
  Existing saves still load. Receipts from before the change stay available because they lack
  proof of delivery. Resetting the window leaves the closed numbers in force.

The ten-actor village kept 158 receipts on days 7, 60 and 365, including 30 setup receipts.
With the same 24-tick journals, the day-365 save fell from 16,649,069 to 1,745,034 bytes.
Receipts used 23,408 bytes and the delivery order and closed numbers used another 8,481 bytes.
Each sample retained the expected 28 daily actions and matched the next tick after restore.
These figures measure the village save. They exclude live replay logs and historical snapshots.

## 2026-12-26 · Main branch update

One story can now act on a different subject each time it starts. Actors remember
which goals they cannot currently reach. Hosts can limit journal history, migrate
compatible saves and see when an actor is still waiting for time to decide.

This source update starts at SDK commit `60fbc2d`. The [release manifest](RELEASE-MANIFEST.json)
tracks the latest revisions. The original update used these sibling checkouts.

| Component | Commit |
|---|---|
| EDICT | `52931a68` |
| ANIMUS | `26b68fb7` |
| OMEN | `07281d29` |
| Host | `4f8d9675` |
| SCRIBE | `e058288a` |
| Godot binding | `fe6a861c` |
| NEXUS | `7a1c2a7f` |
| ORACLE | `b08b2f54` |

### Upgrading a game

1. **Keep the old export, save and working library together.** A changed export
   still fails ordinary `load`. For a supported change, supply the original
   packages to [`load_migrated`](guides/host-integration.md#loading-a-save-from-an-earlier-export).
   Inspect `mismatched`, save to a new slot and reopen it before retiring the old one.
   Removed or incompatible definitions can still prevent migration.
2. **Check the game clock.** `step_tick` and `step_tick_as` reject jumps over logical
   ticks. Use `advance_to(target, budget)` and process every report in order, including
   each tick's events and receipts. This preserves scheduled work and deadlines.
3. **Rebuild against the matching pins.** Host now defaults to `main`. For Godot
   4.7, rebuild the [GDExtension](templates/host-godot/README.md) in release mode
   with the game's usual features. Add the optional `oracle` feature for
   `BlackAxiomOracle`. Check the loaded library, run a representative action and
   test save and restore before replacing the deployed DLL.
4. **Validate content again.** SCRIBE checks fixed inputs and types, including
   required and optional host arguments. `sdk check` runs the SCRIBE executable
   identified by the successful Cargo build, including with a custom target directory.

### Story requests and event matching

- A request parameter can read a single role or an instance context key.
  In the [market example](examples/market/README.md), two instances of the
  same story can each close their own stall. Review any existing literal objects
  shaped like `{"role":"…"}` or `{"context":"…"}`, which now denote references.
- The actor role must belong to the requesting node. Substituting another role
  preserves the actor. Late compensation resolves the original bindings and
  context. Analysis without a response invalidates a blocked selection and
  releases its reservations.
- SCRIBE warns with `EVENT_SCOPE_UNMATCHED` when a scoped event declares none
  of `subject`, `actor`, `target` or `entity`. An arbitrary field such as
  `ticket` still cannot identify the participant by itself. See
  [scoped events and request parameters](guides/narrative-developments.md).
- The host uses the tick budget in place of the previous 64-occurrence limit.
  EDICT keeps the world frontier needed to resume a limited epoch. Large bursts
  may now finish earlier, so recheck timing-sensitive story assertions.

### Actors and host execution

- ANIMUS tracks each unreachable goal separately. A relevant change, such as a
  new observation or the end of a cooldown, can reopen it. Finding no plan
  consumes zero retry attempts. An actor restricted to addressed observations
  can receive a public event naming it as a recipient. Private visibility still applies.
- The host checks execution authority once per distinct command for each claimed
  actor. Godot exposes `actor_backlog()` for late decisions, missed windows,
  starvation risk and deferred delivery. See the [budget example](templates/host-godot/backlog_check.gd).
- Use `report_progress_as` and `report_outcome_as` with the executor and epoch
  from the handoff. `report_outcome_measured` records measurements under the
  original lease. For actions that change the world, submit the held intent
  and wait for its completed receipt before reporting success.
- The optional Godot ORACLE class exposes planning, search and assignment.
  Games can continue to supply their own decision code.

### Save size and compatibility

[History windows](guides/host-integration.md#choosing-history-windows) are opt-in.
Set them with `set_retention_policy` or use `set_history_retention` for world and
actor tick windows. A trimmed EDICT checkpoint requires a version 5 reader.
Full history without a window continues to use version 4. Readers that fall behind
the retained journal must refresh state after `HISTORY_GAP`.

In the ten-actor village test with 24-tick windows, retained journal data grew
from 236,270 bytes on day 7 to 239,211 bytes on day 365. The full day-365 save
was 16,649,069 bytes, including 13,883,981 bytes of world receipts kept for
safe retries. **Journal limits do not cap total save size.** Measure a campaign
with the game's own action rate and retry requirements.

### Verification

The SDK check validated the pinned specifications, schemas, templates and
examples. The Godot 4.7.2 checks ran the warehouse with both EDICT and a
GDScript world, exercised scheduling and recovered from exhausted actor
budgets. The warehouse test now frees the adapters it creates before exit.
The all-features smoke test also exercised ORACLE and execution leases.
These checks cover the SDK fixtures. Each game still needs to test its own
DLL, content and saves.
