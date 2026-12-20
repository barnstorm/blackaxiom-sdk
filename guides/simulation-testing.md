# Testing a simulation

Test what emerges, not what you wrote. The test is data in `project.json`, run by the same session a game uses.

| Test | Proves | Section |
|---|---|---|
| **living run** | world, actors and developments together. **Use this one by default.** | `living_runs` |
| scenario | the world alone: commands accepted and refused, checks | `scenarios` |
| trial | a development alone, from a list of events | `trials` |
| calibration | unseen outcomes against outcomes recorded in play | `calibrations` |

## A living run

```json
{"id": "run:restock", "label": "The shelf runs short and the hand restocks it", "until": 6,
 "graphs": ["wh:shortage_followup"], "host": {"requests": "complete"},
 "steps": [{"tick": 2, "command": "wh:pick", "params": {"target": "bay:shelf", "quantity": 3}}],
 "expect": [
   {"id": "from_belief", "kind": "basis_cites", "action": "action:carry", "predicate": "short"},
   {"id": "once", "kind": "intent_count", "action": "action:carry", "status": "committed", "min": 1, "max": 1},
   {"id": "shelf", "kind": "balance", "entity": "bay:shelf", "resource": "wh:crate", "equals": 2},
   {"id": "kept", "kind": "obligation_count", "obligation": "wh:restock_due", "status": "fulfilled", "min": 1, "max": 1}]}
```

The world's setup runs at tick 1, so the first tick you can use is 2. `until` is **how many ticks to run after that**, not
the last tick: `until: 6` ends at tick 7. A command given at tick T is answered at T, and what follows from it comes at
T+1 or later, so leave room.

`steps` is what the outside does: commands, and `claim`, `release` and `demand` for a host. `host` is how a stand-in host
behaves. `save_load_at` saves and reloads in the middle. `graphs` names the developments to start
once at the beginning. One that has `activation_triggers` starts by itself: leave it out.

| To expect something about | Kinds |
|---|---|
| what the world holds | `attribute`, `fact`, `balance`, `record_count`, `check` |
| what happened | `event_count`, `each_tick`, `condition_met`, `report_count` |
| what an actor believes, wants, plans, tried | `belief`, `goal`, `plan`, `intent_count`, `basis_cites`, `decision_count` |
| how it ended, and who carried it out | `outcome_count`, `assignment_count`, `fidelity`, `actor_count` |
| what is under way or owed | `development`, `occurrence_count`, `obligation_count`, `disclosure_count` |

A scenario's steps each have an `id`, `tick`, `command`, `params`, and `expect` (`completed` or `failed`, with an optional
`expect_code`). For a refusal in a living run, expect that nothing changed: the `event_count` of the action, or the
attribute or balance.

**A refusal is a result. A malformed request is a mistake.** A berth already taken, or a shelf already full, is for the world
to say when the step runs: `validate` is silent, and the step passes with `"expect": "failed", "expect_code":
"PRECONDITION_FAILED"`. A misspelt action, or a parameter of the wrong type, is an error at that field, because the step
would be refused without ever testing what it is about. Always give the `expect_code`: a step that accepts any refusal is
warned when its request is malformed. To test a malformed request on purpose, say `"expect_code": "INVALID_SCHEMA"`.

The fields of each are described at the top of `blackaxiom-scribe/src/living.rs`.

## What a good set of runs has

1. **The way it should go**, with `min` and `max`, so that twice is also a failure.
2. **A refusal.** Take away what the action needs. Expect `failed`, and expect that nothing moved.
3. **The bad ending.** Let the deadline pass.
4. **Who does *not* know.** An actor that was not told must not act. This catches actors reading the world by magic.
5. **The same content carried out by a host**, with `claim` and `host.actions`.

The warehouse has 1, 2, 3 and 5; the [patrol sketch](../domain-packs/README.md) has 4. **Then break it on purpose once**, for
example by changing a deadline, and see the run fail. A run that cannot fail proves nothing.

## When a run fails

A failed expectation says which component it read, what it found, and the events that led there. To look further, record
the run and ask:

```text
scribe run <dir> run:restock --record r.json
scribe inspect r.json history --component agency,world --from 3 --to 5
scribe inspect r.json state --tick 4 --belief agent:wren=bay:shelf.short --balance bay:shelf=wh:crate
scribe inspect r.json lineage --event <id>
scribe inspect r.json compare other.json
scribe inspect r.json branch --tick 3 --steps what-if.json --out b.json
```

A command the world refused shows in the history only as submitted. The reason is in the run's report: `steps` of each tick
in `scribe run <dir> <run> --json`.

`state` also names the events that set each value. `compare` gives the first difference between two runs. `branch` asks
"what if" from a checkpoint without touching the original.

Runs are repeatable: the same project and seed give the same result. If yours does not, look for a clock or an unseeded
random number in host code.
