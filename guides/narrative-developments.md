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
   "context_map": {"ticket": "target"}, "dedup_key": ["ticket"], "max_instances": 1}],
 "roles": [{"id": "my:the_ticket", "entity_type": "my:ticket", "mode": "context", "context_key": "ticket",
   "replacement_allowed": false}]}
```

- `context_map` takes the thing from the event: a payload field, or `$subject`, `$actor`, `$event_id`.
- The role is that thing. Name it in the `roles` of each node that is about it.
- In those nodes ask about *this* thing's event, not just any:
  `{"op": "event_matched", "event_type": "my:answer_ticket", "scope": "role", "role": "my:the_ticket"}`. With
  `event_occurred`, answering one ticket would close them all.
- **`scope: role` finds the thing only in a payload field called `target`, `entity`, `subject` or `actor`,** or as the
  event's subject or actor. With a field called `ticket` it never matches, and nothing warns you. Call it `target`.
- A role can be an entity or a person, not an office or another record. For those leave the role out and ask with
  `"scope": "instance"`, which means whatever the context names (`society:vacancy` in the
  [society sketch](../domain-packs/society/project.json)). An event can match the instance ID or
  **any** string in its context. If several instances share a participant, keep just the unique key
  in context or match a specific role. Test with that participant present in both events.
- A host task says which thing it is about in `binding_references[].entity_id`.

A role's `mode` is `dynamic` (OMEN finds somebody fitting; the default), `fixed` (`entity`), `context`, `inherited` (from
another node) or `collective`. More: `blackaxiom-omen/README.md`, "A role in data" and "Templates the world starts".

## It asks. It does not command.

OMEN never changes the world and never makes an actor do something.

Trace the [intervention and decision handler](decision-providers.md#which-route-did-the-request-take)
when comparing the declaration with the contract.

- `request_world_action` without an actor goes to the world, which applies its own rules.
- With an actor (`actor` names a *role* of the graph; `actor_id` in the parameters names an actor), it goes to **that actor's decision**, which may decline. If no
  chooser is set it is refused, `NO_DECISION_HANDLER`, and `validate` warns `NO_EXECUTION_AUTHORITY` in advance.
- If it must happen whatever the actor decides, give the progression the execution authority, for those operations only:

  ```json
  {"authority_scopes": [{"id": "my:gallows", "label": "The court carries out its sentence", "authority": "execution",
    "holder": "my:trial", "operations": ["my:hang"], "actors": ["agent:prisoner"]}]}
  ```

  Use it rarely. Each one takes a choice away from an actor.
- **The parameters of a request are fixed values.** They cannot take the thing a role is bound to, or a value from the
  event. A host task still says which thing it is about (`binding_references`), but a *world* action for "this stall"
  needs the stall written out, so a graph that changes the world is written for each one. This is a limit of OMEN today.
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
