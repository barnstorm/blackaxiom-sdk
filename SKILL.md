---
name: blackaxiom
description: How to build with the BlackAxiom suite (EDICT, ANIMUS, OMEN, ORACLE, NEXUS, SIGIL, SCRIBE and the host session). Use when a project depends on BlackAxiom or has a SCRIBE project.json, and when a task needs a simulated world with rules and refusals, actors that want and believe things, choosing between alternatives, obligations or story developments that depend on what happened, asset and symbol discovery, association catalogs, sensory perception, adaptive play styles, board game CPU players, navigation and materialized actors, or connecting any of these to a game engine or another host. Read it before designing or writing any of those, because the suite probably already supplies them.
---

# BlackAxiom

BlackAxiom is a set of separate engines for simulated worlds, with one authoring tool and one host session over them.
Most of what you write for it is **data** in a SCRIBE project, not code. The usual mistake is to write code for
something an engine already does.

## 1. Decompose the requirement first

Do this before you open an editor. Break the requirement into sentences and give each one an owner:

| The requirement says that something... | It belongs to | You write |
|---|---|---|
| exists, is true, has a limit, or may change | **EDICT**, the world | entity types, resources, facts, world actions, rules |
| wants, believes, notices, remembers or plans | **ANIMUS**, persistent agency | perception, goals, actions, archetypes, actors |
| must be chosen between alternatives | **the actor's own engine, ANIMUS**, unless you replace it. See below. | usually nothing |
| develops over time, depending on what happened | **OMEN**, conditional developments | graphs, obligations, deadlines |
| is named by, or passes between, two parts | **NEXUS**, the shared vocabulary and contract | one symbol, used by every part |
| can be discovered by a shared symbol, across assets, placements or abstract records | **SIGIL**, optional discovery | stable references, typed symbols or marks, scoped associations |
| is authored, checked or tested | **SCRIBE** | `project.json`, living runs |
| runs: ticks, saves, loads, takes commands | **the host session** (`blackaxiom-host`, or `BlackAxiomSession` in Godot) | a small host |
| is shown, heard, animated, moved on screen, or input | **your game engine** or other host | ordinary engine code |

**Choosing.** If two sensible people could not choose differently, it is not a choice but a rule (EDICT), even if the
request calls it a decision. ANIMUS already scores goals and plans actions. Change who chooses only for a reason:
the game has its own idea of the choice → a *chooser* in the host; you need a particular reusable algorithm → **ORACLE**.
Nothing requires ORACLE. See [decision providers](guides/decision-providers.md).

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
- **Changing play style.** Let ANIMUS or the game decider learn from permitted, confirmed outcomes.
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
| a needs, utility or GOAP system; an NPC memory or belief table | ANIMUS goals, actions, perception |
| a quest state machine, story flags, deadline timers | an OMEN graph with obligations |
| an event bus, or direct calls from one engine to another | the session: engines meet only through NEXUS |
| a tick loop that calls each engine in turn | `step_tick` / `step` on the session |
| a save format for simulation state | `save` and `load` on the session |
| a test harness for emergent behaviour | a living run in `project.json` |
| a fact copied into a game variable that then changes by itself | a query; change it only by submitting a command |
| anything that uses `blackaxiom-link` | the session. `link` is retired. |

## 4. Before you say "it can't do that"

Ask in this order, and say which one the gap is in: Is it **specified**? Does the **engine** do it? Can **SCRIBE** author
it? Does a **host** show it? Look in [schemas/](schemas/README.md), then the engine's `SPECIFICATION.md`. Much that looks
missing is there under another name. If it is missing, report it. Do not write a substitute inside the game, and never put
a game's content into an engine.

## 5. Work in this order

1. Decompose (section 1). Name the nouns, facts, actions and events once.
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

## 6. Read what the task needs

| Task | Read |
|---|---|
| Discover related assets, placements, documents or actors | [SIGIL examples and authoring](guides/association-discovery.md) |
| Install, or first run | [QUICKSTART.md](QUICKSTART.md), [installation/](installation/README.md) |
| What exists, limits, actions, refusals, rules | [guides/world-modeling.md](guides/world-modeling.md) |
| Actors, beliefs, goals, plans | [guides/persistent-agency.md](guides/persistent-agency.md) |
| Who chooses, and how to replace it | [guides/decision-providers.md](guides/decision-providers.md) |
| Story, obligations, deadlines, consequences | [guides/narrative-developments.md](guides/narrative-developments.md) |
| Rust or Godot host, own world, saves | [guides/host-integration.md](guides/host-integration.md) |
| Proving behaviour, recording, comparing | [guides/simulation-testing.md](guides/simulation-testing.md) |
| An error, or nothing happens | [guides/troubleshooting.md](guides/troubleshooting.md) |

## 7. What governs

This SDK explains; it decides nothing. Where it disagrees with a repository's `SPECIFICATION.md`, the specification is
right. Report a disagreement; do not pick
a side silently. If you are changing an engine rather than using it, read `blackaxiom-nexus/ARCHITECTURE.md` and that
engine's specification first: this SDK is not enough for that.

[RELEASE-MANIFEST.json](RELEASE-MANIFEST.json) names the commits this text was checked against and what is not approved or
not built. The repositories are expected beside this folder (`../blackaxiom-nexus` and so on). If you reached this file
through a link, resolve the link first.
