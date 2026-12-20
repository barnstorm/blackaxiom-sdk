# World modelling (EDICT)

EDICT holds what exists, what is true, and how it may change. It is the only place a fact is true. Everything else holds
beliefs about it, asks it to change, or shows it.

Working content: [project-world](../templates/project-world/project.json) (the smallest),
[warehouse](../examples/warehouse/project.json) (resources, limits, rules).
Every command, event and expression: [schemas/](../schemas/README.md).

## What to use for what

| The requirement has | Use | Section of `project.json` |
|---|---|---|
| a kind of thing, a particular thing | entity type, entity | `entity_types`, `entities` |
| something true of it: open, broken, rank 3 | attribute. Declare its name once as a predicate too. | `entity_types[].attributes`, `predicates` |
| an amount that moves and must not be lost: money, ammunition, crates | resource, held in an account | `resources`, `entities[].balances` |
| people, places, institutions, offices, commitments, channels | the society commands | `society` |
| a link between two things | relationship | `relationship_kinds`, `relationships` |
| something somebody may do, and when it is refused | world action | `world_actions` |
| a consequence that always follows | rule | `rules` |
| "it must never be that..." | invariant (a change that breaks it is refused) or check (only reported, in a scenario) | `invariants`, `checks` |
| decks, hands, turns, stacks of effects | collections, procedures, stabilization (EDICT Addendum 01) | `collections`, `procedures`, `stabilization` |

An entity of a type with `holds_resources: true` gets the account `account:<entity id>`.

## A world action

```json
{
  "id": "my:approve",
  "label": "Approve a request",
  "command": "core:emit",
  "inputs": ["target"],
  "precondition": {"op": "eq", "args": [{"attr": {"entity": {"event_field": "target"}, "key": "submitted"}}, true]},
  "effects": [{"type": "core:set_attr", "args": {"entity": {"event_field": "target"}, "key": "approved", "value": true}}]
}
```

- `inputs` are read as `{"event_field": "<input>"}` in the precondition, parameters and effects.
- `command: core:emit` commits an event named after the action, with the inputs and `actor_id` as its payload. To add to
  it, or leave something out, write the payload yourself:
  `"parameters": {"payload": {"map": {"target": {"event_field": "target"}, "place": "place:market"}}}`.
  Declare that name in `event_types`, so that actors and
  developments can follow it.
- The effects and the event are one transaction. If one effect is refused, nothing happens.
- All of an action's effects are worked out from the world **as it was before the action**. One effect does not see what
  another has just set. If the second depends on the first, use a rule on the action's event.
- An action can make a new thing: `core:create_entity`, with its id from an input. See `my:open_ticket` in
  [project-per-thing](../templates/project-per-thing/project.json).
- Call the thing the action is done to `target`. Developments find it by that name.
- A precondition failure does not identify the failed clause. Explain only what the caller may read.
- **Put domain limits in the precondition.** An actor can act on a stale belief. The world rechecks
  eligibility even for a direct command. Other checks such as types, balances and execution authority
  can also prevent a change. Use `parameter_types` for required typed inputs to authored actions.
  EDICT accepts `string`, `integer`, `bool` and `value` there. An entity ID travels as a string.

### One timestamp, two operations

When the first operation commits, give its `core:set_attr` effect an integer attribute
and use `{"event_field":"$tick"}` as its value. Then in the second operation's
precondition compare the current tick with the stored tick plus the permitted wait.
For a target with an `issued_tick` attribute and a three-tick window, this fragment
allows action strictly after the window.

```json
{"op":"gt","args":[
  {"event_field":"$tick"},
  {"op":"add","args":[{"attr":{"entity":{"event_field":"target"},"key":"issued_tick"}},3]}
]}
```

Also require that issuance happened and the target is still eligible. Check the same
deadline through the direct command and the narrative request. When the interval
also appears in graph content, test both boundaries together after any change.

## A rule

A rule is a consequence nobody decides: *when this event, if this holds, then also this*. Its `trigger` is an event type,
its `condition` an expression, its `effects` the same commands. In the warehouse a pick that leaves fewer than two crates
marks the bay short and emits `wh:shortage`.

Use an action when somebody chooses, a rule when nobody does, and an OMEN graph when it waits for something or falls due
later.

## For every thing of a kind

A rule answers an event. To do something to *every* household each day, without naming one, use `stabilization`: at the end of
a tick, for each entity of `entity_type` (`{"event_field": "entity"}`) its `condition` holds for, the `effects` apply. They
must make the condition false, or the tick is refused: keep the tick it was last done in an attribute. The
[survival sketch](../domain-packs/survival/project.json) shows it. Two things to know:

- All entities in a `group` see the same world. Ten households that each see 5 coins in one till will together take 50, and
  **the whole tick fails**. Let the till decide first, in a lower group, whether it can pay them all
  (`economy:payroll`).
- An attribute nobody has set is unknown, and arithmetic on it is an error. Give it a value with `coalesce`.

## An invariant

Checked for every entity of the type, which is `{"event_field": "entity"}`. A change that breaks it is refused whole, with
`INVALID_TRANSITION`. Use it for what must hold whoever changes the world, and a precondition for what one action needs.

```json
{"id": "my:weight_is_positive", "label": "A ticket always weighs something", "entity_type": "my:ticket",
 "condition": {"op": "gt", "args": [{"attr": {"entity": {"event_field": "entity"}, "key": "weight"}}, 0]}}
```

## Good habits

- **Emit an event for what matters.** Actors perceive events and developments wait for them. A change with no event that
  anyone can read is invisible to both.
- **Keep derived facts derived in one place.** If `short` follows from a balance, one rule sets it. Nobody else does.
- **Who can see it?** Events are public unless the type has `"witnessed": true`; then only
  individuals at the event's place see it. The place is the payload's `place`; failing that, where the acting or named
  individual is. The engine's own events can be made so too: list them in `witnessed_events`
  (`["individual.arrived", "individual.departed"]`). Ordinary attribute changes are public. If an actor must *not* learn something by magic, use a witnessed
  event, or have it told (see [persistent agency](persistent-agency.md), "Telling").
- **Names.** Things the world shares are `namespace:name` (`wh:carry`). Instances are `kind:name` (`bay:shelf`).
  `core:` belongs to the suite. The names of facts are bare words (`short`). Every other `id` has a prefix,
  also those of society entries (`setup:market`).
- **A fact about a person** is an attribute of `individual`: declare it in `attributes` with `"of": "individual"`. A
  dimension such as `trust` is declared in `relationship_kinds`, and given its bounds by `core:define_dimension` in
  `society`.

## Not EDICT's work

Positions frame by frame, collisions, animation, navigation, dialogue text, and anything where nothing would be refused
and nobody needs to know. If no rule, actor or development ever reads a value, it is the game engine's.
