# Persistent agency (ANIMUS)

## Agency and conditional developments

ANIMUS can keep a routine or an activity in progress across changes of plan.
Use confirmed progress, interruption and resumption for work already underway.
When a design accumulates exceptions, identify what the exceptions change.

| A change to the design | First place to investigate |
|---|---|
| The actor learns to distrust an unreliable report. | ANIMUS evidence, learning and goal weights. |
| The actor tries another means when the first becomes unavailable. | ANIMUS action preconditions, alternatives and replanning. |
| A prior agreement is superseded only after a particular promise and a later exception. | OMEN instance bindings, conditions, outcomes and closure. |
| Only an authorized person may release the obligation in the world. | World authority, regardless of the plan or development. |

Test the boundary in [one actor with overlapping concerns](../examples/roles/README.md).
Follow one reminder into the decision basis, then follow an actual outcome back to the
instance that can use it. Check that ignoring one concern leaves its history intact.
The actor can also respond to a private observation that no development is entitled to see.


**When should experience change the next decision?** In [the tile table](../examples/draft/README.md),
a committed result teaches the loser about the winner. Open `learning:lost` in
[the project](../examples/draft/project.json). The estimate concerns this recipient,
the subject identifies the opponent and the rate determines how much one outcome matters.
A goal reads the estimate when deciding whether to deny that opponent a tile.
Compare `run:learns` with `run:stranger` before adjusting the rate.
Then run `run:recovery` to see the effect of contrary evidence.

For a living population, compare [a place offering work and a captain issuing orders](../examples/alife/README.md)
with [a guard changing simulation detail](../examples/market/README.md). Follow one identity
across a save. Track its evidence, plan, executor and committed result separately.

ANIMUS holds what each actor believes, wants and intends, and keeps it over time. It decides what an actor *tries*. The
world decides what *happens*.

Working content: [project-full](../templates/project-full/project.json) (one actor, one goal),
[patrol sketch](../domain-packs/README.md) (two actors who believe different things), and
[market](../examples/market/README.md) (witnesses, telling, choosing among several, going somewhere), and
`blackaxiom-scribe/examples/alife` (offers of work, orders, forgetting, promotion).

For an actor moving between distant simulation and local navigation, see [Shelter](../examples/decisions/README.md#shelter).

## The chain

```text
world event -> perception rule -> belief -> goal becomes worth pursuing -> plan -> action -> intent -> the world answers
     ^                                                                                                      |
     +------------------------------------------------------------------------------------------------------+
```

Break any link and the actor stands still. Check them in this order.

**1. Perception** turns an event into a belief. This one lets actors learn every attribute change they may see:

```json
{"id": "perception:attribute", "label": "Seeing a change", "event_type": "entity.attribute_set",
 "subject": {"payload": "entity"}, "predicate": {"payload": "key"}, "value": {"payload": "value"}}
```

Without a perception rule an actor never learns that its own action worked, and repeats it or gives up.

**2. Beliefs** are written `subject.predicate`: `bay:shelf.short`. Give starting ones in the actor's `knows`. *Not known*
is not *false*: a condition on a fact the actor knows nothing about does not hold.

**3. Goals** name the belief the actor wants to hold:

```json
{"id": "goal:keep_stocked", "label": "Keep the shelf stocked",
 "wants": {"bay:shelf.short": false}, "only_if": {"bay:shelf.short": true}, "priority_class": 10, "urgency": 100}
```

A higher `priority_class` always comes first, even when what it wants is already so: give a goal an `only_if` if it should
make room for others. Within a class the more useful goal wins. A goal may also grow with a need (`need`, `need_min`; see
`needs`).

An actor goes back and forth between goals as their `only_if` comes and goes: rest at night, work by day, company in the
evening, and rest again ([artificial-life](../domain-packs/artificial-life/project.json)). A goal the *world* ended
(completed, expired, or cancelled by a command that is not the actor's own) is different: the actor does not take it up
again until the world sets it.

**`satisfies`** on an action lowers a need when the action has succeeded, once, whoever carried it out: the world, or a
host that reported it done. Without it nothing lowers the need, and the actor repeats the action every tick.

A **standing duty** ("deal with every one") is a goal for a belief nothing ever makes true, such as `agent.order_kept`,
which the action is expected to produce. The actor takes it up again as long as there is a target. When there is none,
its journal says `plan.rejected`; that is harmless.

**4. Actions** say what must be believed, what the actor *expects*, and which world action carries it out:

```json
{"id": "action:carry", "label": "Carry a crate to the short bay",
 "requires": {"{target}.short": true}, "produces": {"{target}.short": false},
 "targets": [{"name": "target", "believed": "short", "equals": true}],
 "performs": {"command": "wh:carry", "params": {"target": "{target}"}}}
```

- `targets` finds each `{target}` among what the actor believes: everything with a belief about the predicate
  `believed`, if it `equals` the value (leave `equals` out for any value), and if `also` holds:
  `"also": {"arrested": false}`. In `also`, `"$location"` is where the actor is.
- **A target need not be declared.** An actor can believe a fact about any name an event carries (`vault:17`), and
  that name can then be a target. Declare the kind of fact and the perception rule; the game that makes the things
  keeps their list. An entity is for what the world keeps state about: attributes, accounts, preconditions.
- **The best of several:** `"rank_by": "stole"` takes the one with the highest believed number first. It only decides
  between plans of equal `cost`: give travelling `"cost": 0` if distance must not outweigh it.
- `produces` is an expectation, for planning only. It never changes the world.
- `performs` maps the actor's action to the world's. They are two symbols with two names (`action:carry`, `wh:carry`).
  In its parameters, `$actor` is the acting individual and `$account` its account.

**5. The answer.** The world commits or refuses. After a refusal the actor leaves that action out for a while and plans
again. Do not check the world's rules in advance on the actor's behalf: being wrong and finding out is the point.

## What actors know at the start

Either `knows`, for each actor, or `"perceive_setup": true` in the project: then each perceives the world's setup through
the same perception rules, as far as it may see it. The host must then call `perceive_setup` after opening and before the
first tick: the Godot template does when the export says so, a Rust host calls `Session::perceive_setup` itself. Forget it
and the actors know of nothing that was there before them, and nothing says why.

## Telling

What is told is a **fact record**, not a belief: something must `core:assert_fact` it, and the record's id must reach the
teller, for example in the payload of the event it witnessed. Telling is an action that performs
`core:transmit_information` with `channel`, `sender`, `recipient`, `fact` and `confidence`. The hearer then believes the
fact; no perception rule is needed for that. The teller needs one to know that it has told: the event is
`information.transmitted`, with `"recipients": {"payload": "agents.sender"}`. All of it is in the market example.

## Actors and archetypes

An **archetype** lists goals and actions. An **actor** has an archetype, its own `knows`, and an `entity`: the thing in the
world that it is. **No two actors may share an entity.** The whole list of actors is the **roster**.

## More that already exists

Do not build these: needs that grow, routines and activities, beliefs that fade (`belief_decay`), conclusions from other
beliefs (`inference_rules`), groups that give orders (`collectives`), bystanders who become actors when something happens
to them (`promotions`), cheaper simulation for actors nobody watches (`fidelity`), and places that offer work (`offers`).
Once any place offers an action, the world lets only those do it who have taken a place there (`core:take_offer`).
Each has a section in [schemas/project-sections.json](../schemas/project-sections.json) and an example in `alife`.

## Not ANIMUS's work

Walking, aiming, dodging, barks, behaviour trees. ANIMUS says "carry a crate to the shelf"; how that looks is the game
engine's. See [host integration](host-integration.md).
