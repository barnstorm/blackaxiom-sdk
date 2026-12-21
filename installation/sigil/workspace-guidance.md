# Working in the BlackAxiom workspace

Each `blackaxiom-*` folder is its own git repository. This folder is not one.

## What the suite is for

Libraries a game links to get simulation, game AI and conditional narrative, all speaking one set of symbols. A game
builder declares the content, and the libraries make it large, dynamic and fast. Speed and size are part of the
product, not a later concern.

## What the suite is

- **Three engines:** EDICT (authoritative state and its permitted changes: the world, its facts and structures),
  ANIMUS (persistent agency), OMEN (conditional developments: narrative scaffolding).
- **NEXUS is the glue**, and only the glue: the shared label space, the message API, the hook and handle contract, who
  owns which state, coordination.
- **SCRIBE is the authoring tool.** It follows the engines. Do not shape engine work around it.
- **ORACLE is optional:** decision algorithms and a contract for decision code. A game engine can decide instead.
- **SIGIL is optional.** It indexes declared associations between references and symbols. Hosts resolve objects and ask the authority for permission.
- **Not the architecture:** `blackaxiom-link`, `blackaxiom-godot`, `blackaxiom-game` and `blackaxiom-settlement`. Do
  not copy their shape, and do not put cross-engine design in them.

## How it is built

- **Shared between engines:** a label space (a number for every declared name, the same in every engine), a
  message-passing API, and common hooks and handles. Nothing else.
- **Local to each engine:** everything else, laid out and optimised for that engine's job, compiled from the declared
  content at load. Data lives in tables, references are row numbers, conditions are compiled, reacting to a change is a
  key lookup, and behaviour is state machines driven by watched keys and due work. Planning is per actor and bounded by
  its archetype.
- **The engines are not one data structure.** A generic container is never an engine's storage. Text and JSON exist
  only at the edges: loading, saving, the state hash, and messages a game's script reads.

## Three rules

1. **Every part is optional and replaceable.** Any slot (world, agency, choosing, narrative, clock, carrying out
   actions) can be filled by a BlackAxiom part or by the game's own code. Nothing may hard-require another part.
   Exported content must be data a game's own code could read in an engine's place.
2. **One shared vocabulary.** The game and every part use the same names for the same nouns, facts, actions and
   events. A second name or a second copy is a defect. Facts and structures belong to whoever fills the world slot.
3. **No competing machinery, and content is not code.** Do not rebuild what a game engine already does: scripting,
   behaviour trees, pathfinding, animation, moment-to-moment behaviour. Content declares what exists, what is true and
   what may change, in the typed forms the specifications define. What a specification asks for is to be built, and
   built fast.

## Before you build

1. Read `blackaxiom-nexus/ARCHITECTURE.md`.
2. Read, start to finish, the specification and addendum of every package you will change:

   | Package | Files |
   |---|---|
   | NEXUS | `blackaxiom-nexus/SPECIFICATION.md` |
   | EDICT | `blackaxiom-edict/SPECIFICATION.md`, `blackaxiom-edict/edict_addendum_01.md` |
   | ANIMUS | `blackaxiom-animus/SPECIFICATION.md`, `blackaxiom-animus/animus_addendum_01.md` |
   | OMEN | `blackaxiom-omen/SPECIFICATION.md` |
   | ORACLE | `blackaxiom-oracle/SPECIFICATION.md` |
   | SIGIL | `blackaxiom-sigil/SPECIFICATION.md` |
   | SCRIBE | `blackaxiom-scribe/SPECIFICATION.md` |

   The specifications call EDICT "PWSE", ANIMUS "A-Life" and OMEN "CNG".
3. Do not take what a package is for from a README, an example or the existing code. The code is behind the
   specifications and departs from them.

## Specifications and the code

A specification governs over `ARCHITECTURE.md`, a README and the code. The owner's decisions in `ARCHITECTURE.md`
govern where they speak, the latest first. A constant in the code is not a ruling. Where a clause seems to cost speed
or size, read it for the goal it protects and use the narrowest reading that keeps that goal.

## Boundaries

- No engine reads another engine's state, calls its API or links its crate. No engine links to a host.
- Nothing requires ORACLE.
- Cross-engine work belongs to NEXUS, not to `blackaxiom-link` or a host binding.
- A game's content never goes into an engine.
