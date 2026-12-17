# Domain sketches

Worked sketches of common subjects, to take apart. **None of them is how it should be done.** Each shows one way that
works, made of choices somebody had to make. Yours will differ, and BlackAxiom has no opinion: the engines know nothing of
wages, famine or chapters.

Nothing here is a library. No project depends on a sketch, there is nothing to keep up to date, and two sketches do not fit
together by design. Copy what helps into your own project, under your own names. Then it is yours.

## There is never only one way

[one-idea-four-ways](one-idea-four-ways) builds one sentence four times: *a household that has gone hungry for three days
gets help.*

| Sketch | Who makes it happen | Choose it when |
|---|---|---|
| [a-rule-of-the-world](one-idea-four-ways/a-rule-of-the-world/project.json) | EDICT: help always comes | it is like weather: nobody decides, it cannot fail to happen |
| [somebody-decides](one-idea-four-ways/somebody-decides/project.json) | ANIMUS: a neighbour who sees it | it matters who helped, who knew, and that they might not |
| [a-story-that-falls-due](one-idea-four-ways/a-story-that-falls-due/project.json) | OMEN: an obligation; the host shows the help | it is a beat to be told, and nobody will ever count the food |
| [the-game-decides](one-idea-four-ways/the-game-decides/project.json) | your own code; the world only holds the food and refuses what cannot be | your game already has this logic, or wants it in script |

They give different games from the same sentence. Ask the person you work for which one they mean. Do not pick one because
it is here.

## Sketches by subject

Run one (`scribe run blackaxiom-sdk/domain-packs/economy`), open it (`scribe studio ...`), and read its living runs first:
they say in plain words what happens and what is refused.

| Sketch | What you can see in it | What it decided, and could have been otherwise |
|---|---|---|
| [economy](economy/project.json) | production, hiring, wages, buying, a price that follows stock, contracts kept and broken | One good. Work belongs to *households*, not people. The price moves by one a day; it could be bargained by actors, or set by the game. A late contract is simply broken; it could be a story with a way back. |
| [society](society/project.json) | households and who speaks for them, trust, falling out, institutions, an office given up and filled | Trust is one number from -100 to 100. It could be several, or only facts ("owes me a favour"). Anybody may take charge of a household; there could be heirs, or a vote. |
| [civilization](civilization/project.json) | people who grow or starve, technologies that need each other, war, pacts, truces, territory | People are a *number*, not persons. Each polity learns for itself. War is a stance between two polities, with no battles: those are the game's. |
| [survival](survival/project.json) | eating, cold, weather, places that run out and grow back, help asked for in time | Hunger is counted in days for a household. It could be felt by a person, or be a bar in the game. Weather is a daily draw; it could come from the game's sky. |
| [narrative](narrative/project.json) | a campaign in three acts with two roads and two ends; adventures on offer; promises kept and broken | Acts are beats in *one* graph that waits for events. They could be a graph each. Only time can lose the campaign. No text: what is said belongs to the game. |
| [artificial-life](artificial-life/project.json) | places that offer something, people who know of them and go, a day with parts, more detail for whoever is watched | Nobody has a timetable: each has a goal for rest, for work and for company, and the part of the day decides which one counts. One goal with several actions, needs that grow, or a timetable in script would do as well. |

Three smaller ones are *designs* that SCRIBE adds to a project you already have, after you review each change:
[logistics](logistics/design.json), [incident-response](incident-response/design.json) (not a game) and
[patrol](patrol/design.json).

```powershell
scribe generate my-project blackaxiom-sdk/domain-packs/logistics/design.json --out proposal.json
```

```powershell
scribe generate my-project --accept proposal.json
```

Read what it proposes, above all the `assumption` lines. Take it all, or name the changes you want with `--only`. Then copy
the sketch's `run.json` into your `living_runs`, and say what each obligation's deadline does (`deadline_disposition`), which
the design format cannot.

## Taking something from a sketch

1. **Decompose your own requirement first** ([template](../templates/decomposition.md)). Open a sketch only then. If you start
   from the sketch, you will build the sketch.
2. Take the few entries you need, not the file. A requirement for wages does not need contracts.
3. **Give everything your own names**, once, before you build on it. If you take from two sketches, `economy:household` and
   `survival:household` must become one thing of yours: one thing has one name.
4. Change the numbers. They were picked to make the runs short.
5. Keep the living runs that still say something true of your game, and write the ones that are missing.
6. Tell the person which choices came from a sketch, so that they can make them.

Switching a part off is a choice too. Every sketch leaves out something its subject could have had, and what it does in one
engine can often be done in another or in the game.

## Adding a sketch

A folder with a `project.json` that runs and exports without a warning, or a `design.json` with a `run.json`. `sdk check`
finds it. Say in the table what it decided. Keep it general: the people and places of one particular game belong to that
game.
