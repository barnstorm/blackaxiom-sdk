# Troubleshooting

First: `scribe validate <dir>`. Then `scribe run <dir> <run> --record r.json` and `scribe inspect r.json history`. The
journals say why; do not guess.

## Nothing happens

| What you see | Likely cause | Do |
|---|---|---|
| The actor never acts | it does not believe its goal's condition or the action's `requires`. Not known is not false. | `inspect ... state --belief <actor>=<fact>`; give it `knows` or a perception rule |
| It acts once, then repeats or stops | it never learns that the action worked | a perception rule for `entity.attribute_set`, or for the action's event |
| `validate`: *nothing makes ... and no agent starts out believing it* | the same, found early | the same |
| It is refused again and again | it goes on believing what is not so | let it perceive why, or give the goal an `only_if` |
| Actors bound to a decision profile stand still; `PROVIDER_UNKNOWN` | nobody registered that provider. `scribe run` never does. | [decision providers](decision-providers.md) |
| The development never starts | it has no `activation_triggers` and the run or host did not name it, or no such event was ever emitted | `graphs`; `inspect ... history --type <event>` |
| There is one development for all things, or one too many | a graph is named that should start by a trigger | [narrative](narrative-developments.md), "One development, or one for each thing?" |
| A beat about *this* thing never happens | `scope: role` and the payload field has a name OMEN does not look at | call it `target` |
| A precondition is never true, and `validate` is content | a record field that does not exist reads as unknown | `records` in [world-records.json](../schemas/world-records.json) |
| An actor gave up a goal and never takes it up again | the world ended that goal: completed, expired, or cancelled by a command | set it again with `core:set_goal` |
| An actor goes for a target that is no longer the best | it had already made its plan, and a plan keeps the ranking it was made with | let the goal wait with an `only_if` until the facts are posted ([logistics](../examples/logistics/README.md)) |
| An actor repeats one action every tick | its need is never lowered | `satisfies` on the action ([persistent agency](persistent-agency.md)) |
| Actors do nothing at all in a host, and live their lives in `scribe run` | the project has `perceive_setup` and the host did not call it | [host integration](host-integration.md) |
| `PRECONDITION_FAILED` for work at a place, though the precondition holds | a place offers that action, and the actor has no place there | `core:take_offer` first |
| `still applies after ... rounds` | a `stabilization` condition stays true after its effects | keep the tick it was last done, and test it |
| A run ends too early | `until` counts ticks after tick 1 | one more |
| A story request to an actor has no effect; `NO_DECISION_HANDLER` | nobody answers for the actor | a chooser, or an execution authority ([narrative](narrative-developments.md)) |
| A claimed actor stands still | the host claimed it and does not submit and report its intents | [host integration](host-integration.md) |
| A host command seems ignored | it is `queued`. Nothing is done until the next step. | read `host_receipts` |

## Errors

| Message | Meaning | Do |
|---|---|---|
| `unresolved reference(s) must be declared before export` | a predicate, capability or other name is used and never defined. It is only a warning until you export. | define it once, in `predicates`, `capabilities`, ... |
| `world entity X is actor A's, not B's` | two actors have one `entity`. `validate` does not catch this. | give each its own |
| `UNKNOWN_FIELD` | nothing reads that key. Often a guessed name. | take the name from [schemas/](../schemas/README.md), or start it with `x_` if it is yours |
| `INVALID_IDENTIFIER` | an `id` without a prefix | `setup:market`, not `market` |
| `NO_PRECONDITION` | the world will never refuse this action | add one, or be sure that is right |
| `UNKNOWN_COMMAND` | a scenario step, living run or host command names an action that neither your project nor the world has. The message gives the nearest name. | correct it, or define the action under `world_actions`. An imported action runs only in the package that owns it. |
| `INVALID_PARAMS`, `MISSING_FIELD` at `.../params/<name>` | the action declares that parameter in `inputs` or `parameter_types`, and the request leaves it out or gives another type | correct the request. If a malformed request is what the step tests, see [simulation testing](simulation-testing.md) |
| `NOTHING_DECLARED` | a deadline passes and nothing is said to happen | `deadline_disposition` |
| `POLICY_VIOLATION` | this `kind` of node may not make that request | the table in [narrative](narrative-developments.md) |
| `PRECONDITION_FAILED`, `INSUFFICIENT_RESOURCE` | the world said no. That is a result, not a fault. | let the actor or player find out |
| `INVALID_TRANSITION` | an invariant would be broken; the message names it and for whom | as above |
| `NOT_AUTHORISED`, `STALE_EPOCH` | someone else holds that actor or operation now | use the `executor` and `epoch` from `host_intents` |
| `EXPORT_CHANGED` on load | the save belongs to another version of the content | load it with the export it was made with |
| `REVISION_CONFLICT`, `DUPLICATE_CONFLICT` | the world moved on, or an operation id was used for something else | ask again; never reuse an id |

## Known faults at the commits in the manifest

These are the tools', not yours:

- `scribe new` uses the `stock` template by default, and that one cannot be exported as it stands. Use `--template blank`.
- Content from `scribe generate` warns `NOTHING_DECLARED` for each obligation. This one is worth acting on: the design
  format cannot say what the deadline does, so add it afterwards.
- Two things learned in the same tick about the same fact of the same thing: an actor was seen to keep the first.
- `scribe bundle` starts every graph when the project names none, also those that start by a trigger. Name the others in
  `bundle.graphs`, or use the export folder.
- Godot: the first `--import` of a project crashes *after* it has saved. Run it again.

## Building

- *failed to load source for dependency*: the repositories must be beside each other, `blackaxiom-oracle` included, even
  though nothing here needs it.
- Warnings about unused results in `blackaxiom-animus` are known and harmless.

## Is it a gap in the suite?

Say which of the four it is: not specified, not in the engine, not in SCRIBE, not in a host. Then report it with the
smallest project that shows it. Do not build a replacement in the game.
