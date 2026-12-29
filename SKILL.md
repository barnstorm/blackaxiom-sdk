---
name: blackaxiom
description: Use when assessing BlackAxiom capabilities, gaps or headless behavior, building living simulations or integrating SCRIBE, EDICT, ANIMUS, OMEN, NEXUS, SIGIL, ORACLE or a host. Applies to persistent actors and factions, concurrent personal or institutional narratives, offscreen worlds, A-Life, smart terrains, jobs, variable fidelity, GOAP planning, travel, rumours, witness knowledge, adaptive opponents and emergent political or economic systems, even when no engine is named.
---

# BlackAxiom

For scene dressing, spatial checks or controlled regeneration in a game engine or modeling tool, start with the
[placement skill](skills/blackaxiom-placement/SKILL.md). A host can use it without a simulation session.
For Python authoring, run the [interior and exterior examples](examples/placement/README.md).

## 1. Find the machinery for the consequence

**For a capability assessment, test the strongest existing way to produce the requested behavior.**
Start from a consequence in the user's domain. Work backwards to the evidence or decision that
could change it. Then run forwards through the owners below. Check the actual message or record
at each handoff, who may read it and what changes next. Break one link and predict what survives.

### When a route fails, investigate the composition

1. **Keep the requirement fixed.** Write down the first wrong observation and the last correct
   one. Which constraint must survive a different implementation (privacy, choice, authority,
   persistence, timing)? Separate that constraint from assumptions inherited from a sample.
2. **Search from both ends.** What else can the producer publish? What else can the consumer
   accept? Read both owners' guides, [troubleshooting](guides/troubleshooting.md) and the
   [contract and addenda](specs/README.md). Search by the operation each performs. From the SDK
   root, `python tools/lookup.py --together learning request_world_action` finds projects using both.
   Substitute your own terms. Also look them up separately and follow the `guides` locations.
   Two separate examples can supply the two halves of a new composition.
   **Trace names across layers.** A contract operation may be selected by the arguments,
   authority or provider behind a more general declaration. Follow the actual request class,
   handler and receipt. A refusal can prove routing even when the requested effect never occurs.
   See [one declaration with three routes](guides/decision-providers.md#which-route-did-the-request-take).
3. **Try to disprove the gap.** If a plausible alternative exists, run it against the same
   failing input and control before reporting a limitation. Try changing the declaration,
   connecting through a committed result, or using an existing session hook where appropriate.
   Verify the next consumer's behavior. Injecting its expected input tests only the downstream
   half. If the host supplies the missing decision, say exactly what it implemented.
4. **Report the narrowest result.** For each suspected gap give the failed route, strongest
   alternative tried, evidence and remaining boundary in the [worksheet](templates/decomposition.md).
   If the alternative works, explain how. If blocked, name the untested route and blocker.
   A missing field, an empty search or one failing example leaves the wider question open.
   A claim of missing implementation needs the applicable clause, its status and evidence at
   the responsible provider. Separate SCRIBE exposure, runtime behavior and host work.

For example, can a review change a later decision without controlling the actor? In
[Quality control](examples/experience/README.md), OMEN requests a notice, EDICT can refuse it,
and ANIMUS learns from delivery. Compare `scribe run examples/experience run:two` with
`run:refused`. Both have two returns. One fewer notice changes the estimate from 750 to 500
and the action from test to release. Supplying notices directly would miss the office's veto.

Choose comparisons that test the user's claim. A simple action may need only one provider.

| If the result depends on… | A useful experiment |
|---|---|
| Experience | Keep the later opportunity identical. Compare playing out a development, supplying its verified outcome, and delivering only the resulting evidence. Withhold confirmation. Which choices survive and which records disappear? |
| Interpretation | Deliver the **same event** to two equally situated actors. Swap only their earlier histories. Separately, vary a hidden cause while holding their evidence fixed. |
| Concurrent concerns | Let one entity have several conditional histories. Resolve one, interrupt or refuse another, then see which still matter on the next opportunity. Distinguish a pending development from work in progress. |
| Identity | Compare two occurrences involving one participant with an occurrence involving two participants. Distinguish a retry under the same ID from fresh evidence with equal data. |

### Who owns each step?

Follow the rows the consequence needs. Any slot may already be supplied by the game.

| What must the system do? | Machinery to inspect first | Where to look |
|---|---|---|
| Establish facts, relationships, authority or valid transitions | **EDICT** or the game's world provider. Check preconditions, rules, effects, commitments and the committed event journal. | [World](guides/world-modeling.md) |
| Notice, infer, learn, choose, plan or continue work | **ANIMUS**. Check beliefs, motivation, goals and actions, plus persistent activities, routines, assignments, interruption and resumption. | [Agency](guides/persistent-agency.md) |
| Determine which developments are eligible, what they depend on and how they resolve | **OMEN**. Check graph instances, role bindings, occurrences, conditions, typed edges, obligations, outcomes, requests and disclosures. | [Developments](guides/narrative-developments.md) |
| Coordinate independent providers | **NEXUS**. Check the shared symbols, messages, hooks, handles, registered authority, observer, journal and tick boundary. | [Integration](guides/host-integration.md) |
| Find associated assets, places or records | Optional **SIGIL**. Check forward and reverse associations. The host resolves references and asks the authority for permission. | [Discovery](guides/association-discovery.md) |
| Supply a decision algorithm | Check the existing ANIMUS decision stages first. A game chooser or optional **ORACLE** can supply a decision. | [Decision providers](guides/decision-providers.md) |
| Provide inputs or execute and confirm actions | **Host** or abstract provider. The author chooses signal detail. Test the same permitted evidence headlessly. Physical simulation and presentation can stay with the game. | [Host](guides/host-integration.md) |
| Author, validate and prove content | **SCRIBE**. Check the schema, contrasting living runs, export and a host consuming the result. | [Testing](guides/simulation-testing.md) |

**Distinguish records that sound alike.** An enforceable resource commitment, an actor's
activity with confirmed progress, and an unresolved narrative obligation have different
lifecycles. All three can persist. Use the record that answers the question. Reference the
owner's result wherever else it matters. In the integrated profile the world owns persistent
beliefs and goals and ANIMUS proposes updates. Standalone ANIMUS can own them itself.

**Narrative includes developments in an entity's life.** A personal, institutional or world
history can have conditional branches without a scene or quest. If actor rules recount prior
occurrences and their exceptions to decide which development is eligible, look at OMEN.
If the alternatives are ways to achieve a goal, look at ANIMUS. If the question is whether a
change is allowed, check the world. A role, a timer or an if-statement alone decides none of this.

**Check both directions.** [Market](examples/market/README.md) follows action into a
development. [Quality control](examples/experience/README.md) follows a development into a
later decision. [Three roles](examples/roles/README.md) shows concurrent concerns competing
for one actor. These are examples. Pick the closest mechanism, change one cause and check
the evidence, decision, execution and lasting result that apply. Sharing a symbol alone
does not deliver an observation.

Use [boundary checks](guides/system-boundaries.md) for more experiments when delivery,
authority, persistence or the choice of provider affects the result.

**One sentence often has several owners.** "A worker notices the shelf is low and restocks it before the manager
complains" is: the shelf, its stock and what *low* means (EDICT); noticing, wanting and deciding to carry (ANIMUS);
walking there with the crate (game engine); moving the stock (EDICT again); the complaint that falls due (OMEN).
It is built in [examples/warehouse](examples/warehouse/README.md). A larger one, where the request itself asks for "a quest
system and NPC AI", is in [examples/market](examples/market/README.md).

Write the result down with [templates/decomposition.md](templates/decomposition.md) and show it to the person you work
for when the requirement is more than one sentence. Practice cases, with the tempting wrong answers, are in
[examples/decompositions.md](examples/decompositions.md).

### What can the actor do here?

Start with one decision. Which things offer an action? What can this actor learn about them?
Which facts make the action legal, which make it attractive, and who can refuse it at execution?
Try changing one fact with the actor held fixed, then change the actor with the facts held fixed.

- **A-Life and materialized actors.** A place can offer shelter. A nearby navigation sample can say which
  approach is reachable and protected. The game owns those samples and movement. Give the actor the relevant
  observations and let its own priorities decide. Follow [the porter and courier](examples/decisions/README.md#shelter).
- **Board games.** A seat can be the actor. A tile offers points and can deny an opponent a win.
  Wake the CPU on its turn. The board enforces the same rules for every player. Follow
  [two CPUs drafting tiles](examples/decisions/README.md#draft). The board needs no story or continuous clock.
- **Senses.** Start with the signal, the observer and what can block it. A sound can justify inspection
  while its source remains hidden. Test two worlds with the same sound and different hidden causes.
  See [hearing and sight](examples/decisions/README.md#senses).
- **Changing play style.** Use [authored learning rules](examples/draft/README.md) for private estimates
  from permitted, confirmed outcomes. Compare a familiar opponent with a stranger after a reload.
  Check the spectator learns nothing. Keep official results with the world.
  Replay an identical position with a fresh and an experienced actor. OMEN can recognize a rivalry
  or offer a rematch if the game calls for one. See [adaptive play](examples/decisions/README.md#adaptation).

### Find candidates with SIGIL

Use the optional SIGIL catalog when a tool or host needs to find existing things by meaning across inventories. Give each thing a stable instance, namespace and local ID. Reuse typed NEXUS symbols first. Declare a mark for a new association that carries no behavior.

Start with [one example that changes a single input](guides/association-discovery.md). A ring can leave two possible sources. A board can remove a claimed tile from play. A visitor can see a letter while its connection to an appeal stays private. A party can decline to pledge and a mill can wait for a crane. Keep those observations, rules and decisions with their owners. Run the example with the independent NEXUS reader when SIGIL is absent.

Use SCRIBE's Catalog panel or `scribe sigil` for authoring. Export a public view and check the reverse lookup as well as the forward lookup. Before connecting a host, prove one allowed result, one refusal and what changes when the provider is omitted.

## 2. Three rules that decide arguments

1. **Every part is optional and replaceable.** The game's own code may fill any slot. Nothing you make may need another
   part to be present, and what SCRIBE exports must make sense to a plain script reading it as data.
2. **One name for one thing.** The same noun, fact, action or event has the same name in every part. Facts belong to the
   world. A second name, or a second copy of a fact, is a defect.
3. **No competing machinery, and content is not code.** Content says what exists, what is true and what may change, in the typed
   forms the specifications define. It is never code. What your game engine does (pathfinding, animation, input,
   moment-to-moment movement) stays in your game. What the engines do (state, rules, wanting, choosing among declared
   alternatives, conditions) you declare, and you may replace any of it with your own code (rule 1).

## 3. Stop if you are about to write one of these

| You are about to write | Use instead |
|---|---|
| a state store, inventory, ledger or rules checker | EDICT entities, resources, world actions |
| a needs, utility or GOAP system; an independent NPC memory or belief table | ANIMUS goals, actions, perception |
| an estimate of a particular opponent that changes with experience | ANIMUS learning rules in `learning` |
| nested story exceptions in actor goals, unresolved role histories, quest flags or deadline timers | check OMEN graph instances, conditions and obligations |
| an event bus, or direct calls from one engine to another | the session: engines meet only through NEXUS |
| a tick loop that calls each engine in turn | `step_tick` / `step` on the session |
| a loop over `host_intents` with a branch for each action | the SDK's host, unchanged, and one handler: [host loop](skills/blackaxiom-host-loop/SKILL.md) |
| a table or file that maps actions or game events to the game's own words | one name for one thing, changed in the game: [host loop](skills/blackaxiom-host-loop/SKILL.md) |
| an entity declared for every thing the game makes at run time | the kind and the fact; the name comes in the event: [persistent agency](guides/persistent-agency.md) |
| a save format for simulation state | `save` and `load` on the session |
| a test harness for emergent behaviour | a living run in `project.json` |
| a fact copied into a game variable that then changes by itself | a query; change it only by submitting a command |
| anything that uses `blackaxiom-link` | the session. `link` is retired. |

## 4. Find a comparable case

### Recognise a living world in the request

When someone says “the town carries on without me”, “somebody else should take the job”,
“a faction might hear about it” or “let the story depend on who survives”, start with
one consequence they could notice on returning. Ask what would happen if the player
never arrived. Follow one actor or institution from an opportunity to a lasting result.
Use only the parts needed for that result.

| Listen for | Investigate first | Prove it by changing one cause |
|---|---|---|
| Offscreen life, crowds, streaming or a persistent rival | [A-Life](examples/alife/README.md) and [Market](examples/market/README.md). Separate identity, simulation frequency, observation demand and who executes an action. | Change demand across a checkpoint. Check the same actor, one receipt per action and the same outstanding duty. |
| Smart terrains, shifts or places that attract people | [Work offers](examples/alife/README.md), [shelter](examples/shelter/README.md) and optional [SIGIL](examples/sigil/README.md). Separate possible targets, perceived opportunities and legal execution. | Fill the last slot after planning. Observe refusal and the next choice. The game supplies paths and movement. |
| Agents working towards a goal | [Guard travel and arrest](examples/market/README.md). Look for multiple means, missing prerequisites and evidence that invalidates a plan. | Remove a means mid-plan. Show what the actor learned and whether it replans, waits or abandons the goal. |
| Factions, councils, companies or factories | [Watch assignments](examples/alife/README.md) and [freight](examples/logistics/README.md). Distinguish the organisation's decision, a member's order and actual execution. | Change a leader's information or one allocation priority. Trace who bears the cost. |
| Rumours, secrets or disputed blame | [Witnesses](examples/alife/README.md), [occlusion](examples/senses/README.md) and [Ferry](examples/ferry/README.md). Separate event, account, private belief, interpretation and disclosure. | Hold the signal fixed and change the hidden cause. Then change who can observe it. Check both knowledge and action. |
| Emergent quests or consequences | [Shortage](examples/warehouse/README.md) and [theft](examples/market/README.md). Let OMEN follow committed outcomes, including failure. | Leave the player out. Compare success, refusal and expiry. Keep the actor's decision open. |

Before promising scale, measure active population, decision intervals, backlog and frame cost
on the target host. Show which results came from a living run, a simulated host response or
the game itself. The witness example transmits a recorded fact. Check unsupported claims,
contradictory testimony and unresolved history separately before promising them.

BlackAxiom is a set of separate engines for simulated worlds, with one authoring tool and one host session over them.
Most of what you write for it is **data** in a SCRIBE project, not code. The usual mistake is to write code for
something an engine already does.

Start with the [worksheet](templates/decomposition.md). Pick a [contrasting pair](examples/README.md)
and predict both outcomes before implementing. Check beliefs, intent, receipt and lasting
effect wherever relevant. Make one expectation wrong in a disposable copy and verify
the named failure. Keep the SDK as reference material and author game content separately.

## 5. Work in this order

1. Trace the consequence and assign ownership (section 1). Name the nouns, facts, actions and events once.
2. For a game-owned world using ANIMUS directly, follow the [Rust examples](examples/decisions/README.md).
   For a SCRIBE project, start from a [template](templates/README.md). For ideas, look at the [domain sketches](domain-packs/README.md): economy,
   society, civilization, survival, narrative, artificial life. **They are examples, not the way to do it.** Most
   requirements can be built in several ways, with different parts or with none. Where the choice changes the result, put it
   to the person you work for, and do not give a sketch's choice as BlackAxiom's.
3. For the SCRIBE path, continue through step 6. Write `project.json`. Take every key and `core:` name from [schemas/](schemas/README.md). Never guess one.
4. Write a **living run** that states what should happen *and what should be refused*.
5. `scribe validate` until it has no errors and you can explain each warning. `scribe run`. `scribe export`.
6. Connect a [host](guides/host-integration.md) to `dist/`.

```text
scribe new <dir> --template blank     scribe run <dir> [run id]
scribe validate <dir>                 scribe export <dir>            (writes <dir>/dist)
scribe generate <dir> <design.json>   scribe studio <dir>            (http://127.0.0.1:7879)
```

From the SDK directory, use the [lookup tool](tools/README.md) to find declarations and examples
with `python tools/lookup.py world_actions perception living_runs`. It needs only Python 3.

Use the kit's `../bin/scribe` (`scribe.exe` on Windows), a matching sibling build in
`../blackaxiom-scribe/target/release/`, or the matching SCRIBE on PATH. Check `scribe --help`.
For a fresh install follow the [quick start](QUICKSTART.md). Record anything you could not run.

Request one named run per JSON document, for example
`scribe run templates/project-full run:relit --json`. Several runs produce consecutive documents.
For restore tests compare each affected component immediately before and after the change.

## 6. Read what the task needs

For exact fields use [schemas](schemas/README.md). Check what the installed version supports. Keep game content outside the engines.

| Task | Read |
|---|---|
| Discover related assets, placements, documents or actors | [SIGIL examples and authoring](guides/association-discovery.md) |
| Fit a prop, composition or outdoor structure into a scene | [Placement algorithm and worked examples](skills/blackaxiom-placement/references/placement-design.md) |
| Install, or first run | [QUICKSTART.md](QUICKSTART.md), [installation/](installation/README.md) |
| What exists, limits, actions, refusals, rules | [guides/world-modeling.md](guides/world-modeling.md) |
| Actors, beliefs, goals, plans and their boundary with conditional developments | [guides/persistent-agency.md](guides/persistent-agency.md) |
| Who chooses, and how to replace it | [guides/decision-providers.md](guides/decision-providers.md) |
| Entity histories, concurrent roles, commitments, deadlines, story | [guides/narrative-developments.md](guides/narrative-developments.md) |
| Rust or Godot host, own world, saves | [guides/host-integration.md](guides/host-integration.md) |
| Game code that carries out actors' decisions or tells the session what happened | [skills/blackaxiom-host-loop](skills/blackaxiom-host-loop/SKILL.md), and its check |
| Proving behaviour, recording, comparing | [guides/simulation-testing.md](guides/simulation-testing.md) |
| An error, or nothing happens | [guides/troubleshooting.md](guides/troubleshooting.md) |

## 7. What governs

The [offline contract index](specs/README.md) links the specifications, addenda, architecture
and supporting evidence. The [manifest](RELEASE-MANIFEST.json) identifies the revisions.
Check the base text and any addendum together. Distinguish mandatory behavior, proposed
extensions, implementation notes and owner deferrals. Cite the clause and show a control.
A specification states what should work. A successful run establishes only the path tested.
For an engine change, read its governing documents in full and verify the checkout matches.
