# Conditional developments (OMEN)

## Narrative as a development in an entity's life

Start with the history that gives an observation meaning. A parent remembers a promise.
A spouse has an unresolved agreement. An engineer is responsible for a gate until relieved.
Those histories can overlap for the same actor. The same reasoning applies to a firm's
outstanding contract or a council's disputed mandate. A scene, dialogue or mission is optional.

| Question | Where to look |
|---|---|
| What is actually true about a relationship or assignment? | The authoritative provider, often EDICT. |
| What began, is still live, can change direction or would count as resolved? | OMEN graph instances, roles, conditions, outcomes and obligations. A graph can group nodes into arcs. An instance carries the particular history. |
| What did this actor notice, remember or infer? What matters most right now? | ANIMUS observations, beliefs, learning, goals and decision policy. |
| How does one side learn of a change on the other? | Trace the permitted observation, request or committed event through NEXUS. Specify which journal, audience and subject it uses. |
| Does anything need to be shown or performed? | Only the host needs to present the result. A headless run can test consequences independently. |

Try [Rowan's three roles](../examples/roles/README.md). One warning makes three developments
relevant. Change one actor-visible reading, then check which action wins and which concerns
remain open. A role binding identifies a participant. It grants neither knowledge nor control.
For a development that changes a later estimate, see [Quality control](../examples/experience/README.md).

A director may observe a storm without knowing what an actor privately inferred about it.
Conversely, an actor can remember a promise without receiving an omniscient story flag.
Use a private belief directly when that suffices. Give a development a separate instance when
it needs its own history, scope, deadline or closure. Test a withheld signal and an unfinished
concern across a save. Keep the actor free to choose.


To let the story follow the simulation, compare [a failed delivery](../examples/warehouse/README.md)
with [a missed arrest](../examples/market/README.md). First inspect what people tried and what
the world accepted. Then inspect the obligation that remained open. For private interpretations
of a shared event see [Ferry](../examples/ferry/README.md).

OMEN follows what happens, recognises when it means something, and keeps track of what is then owed. A development is a
**graph**: beats that wait for conditions, and obligations that fall due. It is for story, and just as well for a service
agreement or an audit.

Working content: [project-narrative](../templates/project-narrative/project.json) (OMEN alone),
[project-per-thing](../templates/project-per-thing/project.json) (one development for each ticket),
[warehouse](../examples/warehouse/project.json) (with a world and an actor).

## What to use for what

| The requirement says | Use |
|---|---|
| "when X has happened, ..." | a node whose `eligibility` is `{"op": "event_occurred", "event_type": "..."}` |
| "... and it is now that kind of situation" | the node's outcome, or the effect `establish_assertion` |
| "somebody must do Y", "within 5 days" | an obligation: `open_on` a node, `deadline_ticks`, `deadline_disposition` |
| "... or until that stops being true by itself" | the obligation's `resolution_conditions`: it closes without a beat |
| "only after Z" | an edge of kind `requires`; with `binding_correlation` when both can happen more than once |
| "if it cannot go as planned, then..." | `policy: scripted` with an `alternate_disposition` that names another outcome |
| "the same person who..." | a role, bound once and used by several nodes |
| "then the world should..." | the effect `request_world_action`. The world may refuse. |
| "then show, play, ask the player..." | the effect `request_host_task`, with the task in `host_actions` |
| "the player learns that..." | the effect `request_disclosure` |

Every operator and effect with its keys: [schemas/narrative-language.json](../schemas/narrative-language.json). The keys
of nodes, roles, edges and obligations: `graph_parts` in
[schemas/project-sections.json](../schemas/project-sections.json). OMEN refuses a key it does not know.

A node's `kind` says what it may ask for when it starts, and `validate` refuses the rest (`POLICY_VIOLATION`). The outcome
of a node that asked for something may ask for whatever follows from it:

| `kind` | It may request |
|---|---|
| `observe` | nothing: it notices |
| `narrative` | nothing outside OMEN: assertions, obligations, gates |
| `world_action` | `request_world_action` |
| `host_task` | `request_host_task` |
| `disclose` | `request_disclosure` |

A node that asked ends when it is answered: `"when": {"op": "request_result_is", "value": "completed"}` on its outcome.
Give it an outcome, or a `failure_policy`, for `failed` as well.

## An obligation

```json
{"id": "my:owed", "label": "The promise is owed", "open_on": "my:given", "deadline_ticks": 3, "closure_required": true,
 "permitted_dispositions": ["kept", "broken"],
 "deadline_disposition": {"disposition": "broken", "status": "broken"}}
```

A beat ends it with `dispose_obligation`. If none does in time, the deadline does, as `deadline_disposition` says, and
other beats can wait for that: `{"op": "obligation_is", "obligation": "my:owed", "status": "broken"}`. Always say what
the deadline does; `validate` warns `NOTHING_DECLARED` if you do not.

Give the graph a `completion_condition` that covers the bad ending as well as the good one.

## One development, or one for each thing?

A graph that the host or the run names starts **once**, at the beginning. That fits one story. For "every invoice",
"each guest", "any theft", let an event start one each, and do **not** name the graph in `graphs`:

```json
{"activation_triggers": [{"id": "my:on_open", "event_type": "my:open_ticket",
   "context_map": {"ticket": "target", "opened_by": "$actor"}, "dedup_key": ["ticket"], "max_instances": 1}],
 "roles": [{"id": "my:the_ticket", "entity_type": "my:ticket", "mode": "context", "context_key": "ticket",
   "replacement_allowed": false}]}
```

- `context_map` takes the thing from the event: a payload field, or `$subject`, `$actor`, `$event_id`.
- The role is that thing. Name it in the `roles` of each node that is about it.
- In those nodes ask about *this* thing's event, not just any:
  `{"op": "event_matched", "event_type": "my:answer_ticket", "scope": "role", "role": "my:the_ticket"}`. With
  `event_occurred`, answering one ticket would close them all.
- **`scope: role` finds the thing only in a payload field called `target`, `entity`, `subject` or `actor`,** or as the
  event's subject or actor. A field called `ticket` alone cannot match. SCRIBE warns with
  `EVENT_SCOPE_UNMATCHED` when the declared payload lacks all four names. The same applies to instance scope.
- A role can be an entity or a person, not an office or another record. For those leave the role out and ask with
  `"scope": "instance"`, which means whatever the context names (`society:vacancy` in the
  [society sketch](../domain-packs/society/project.json)). An event can match the instance ID or
  **any** string in its context. If several instances share a participant, keep just the unique key
  in context or match a specific role. Test with that participant present in both events.
- A host task says which thing it is about in `binding_references[].entity_id`.
- **A request can be about this thing too.** In the `parameters` of `request_world_action`, `request_host_task` and
  `request_disclosure`, write a reference where the value would go:

  ```json
  {"id": "my:close", "kind": "world_action", "roles": ["my:the_ticket"],
   "start_effects": [{"type": "request_world_action", "action": "my:close_ticket",
     "parameters": {"ticket": {"role": "my:the_ticket"}, "opened_by": {"context": "opened_by"}, "reason": "timed out"}}]}
  ```

  `{"role": "my:the_ticket"}` becomes the ID of the entity that role is bound to in this instance.
  `{"context": "opened_by"}` becomes what this instance's context holds under `opened_by`: what `context_map` took
  from the event that started it. Anything else is the value as written, here `"timed out"`. The world and the host
  receive plain values and cannot tell that they were not written out.
  - The node must list the role in its `roles`, and the role must bind one entity. A context key must be one that a
    trigger's `context_map` fills or a context role reads. `validate` refuses anything else at the effect
    (`UNKNOWN_REFERENCE`, `AMBIGUOUS_REFERENCE`), and names what is known.
  - It is a reference to the whole value of one parameter, and nothing more: no arithmetic, no text built from parts,
    not inside a list or a nested object.
  - If an instance has no value under a context key that a request of a node reads (the event had no such field), that
    node is never selected in that instance, and the reason says `BINDING_UNAVAILABLE: missing context key`. A request
    is never sent with a hole in it. Take from the event only fields its type always carries.
  - Where a world action declares `parameter_types`, a role fits `string` and `value`, not `integer` or `bool`:
    `validate` says `TYPE_MISMATCH`. Fixed values must fit their declared types, and the names must match
    the action's declared `inputs`. Each typed field needs a value or an action default.

  The [market example](../examples/market/README.md) does this: `market:theft_followup` names no stall, and
  `run:two_stalls` shows two thefts each marking its own stall. More: `blackaxiom-omen/README.md`, "A request about
  the instance's own subject".

A role's `mode` is `dynamic` (OMEN finds somebody fitting; the default), `fixed` (`entity`), `context`, `inherited` (from
another node) or `collective`. More: `blackaxiom-omen/README.md`, "A role in data" and "Templates the world starts".

## It asks. It does not command.

OMEN never changes the world and never makes an actor do something.

Trace the [intervention and decision handler](decision-providers.md#which-route-did-the-request-take)
when comparing the declaration with the contract.

- `request_world_action` without an actor goes to the world, which applies its own rules.
- With an actor (`actor` names a role binding one entity on this node, or `actor_id` in the parameters names an actor), it goes to **that actor's decision**, which may decline. If no
  chooser is set it is refused, `NO_DECISION_HANDLER`, and `validate` warns `NO_EXECUTION_AUTHORITY` in advance.
- If it must happen whatever the actor decides, give the progression the execution authority, for those operations only:

  ```json
  {"authority_scopes": [{"id": "my:gallows", "label": "The court carries out its sentence", "authority": "execution",
    "holder": "my:trial", "operations": ["my:hang"], "actors": ["agent:prisoner"]}]}
  ```

  Use it rarely. Each one takes a choice away from an actor.
- **A request's parameters are fixed values, or references to what this instance is about:** `{"role": "my:the_stall"}`
  for the thing a role of the node is bound to, `{"context": "key"}` for a value its trigger took from the event. So
  one graph that changes the world serves every stall: see "One development, or one for each thing?" above. A
  reference is not a calculation. What the world must work out, it works out in the action's own `parameters` and
  `effects`.
- A request made at tick T takes effect at T+1 at the earliest. Test for "by tick", not "at once".

## Good habits

- **Wait for facts and events, not for other people's decisions.** "When the gate is open", however it came to be open.
  That is what lets the same development follow from play nobody planned.
- **A beat is a condition, not a place in a list.** If your graph is one long chain of `requires`, ask whether it is a
  script. If it is, the game engine is the place for it.
- Nothing that OMEN asserts is a world fact. If the world must know, request a world action.

## Not OMEN's work

Dialogue trees, cutscenes, camera, line-by-line scripting, and quest-log screens. OMEN says *that* the betrayal is now
known to the player; the host shows it.
