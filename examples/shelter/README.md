# Shelter in the storm

## From a long journey to the last free bay

Use `run:unsurveyed` for distant travel costs and `run:surveyed` for the local approach.
Then try `run:last_bay`. Two actors can make reasonable plans for the same space.
Watch the refused porter choose the pier. This is the point to connect real navigation
and reservations. The examples supply approach measurements.

[Discovery](../sigil/README.md) can find possible sites. [A-Life](../alife/README.md)
shows limited work at a place. [Market](../market/README.md) changes detail while
a guard pursues a goal.

> A storm is coming. A porter carrying dry goods and a courier carrying a message stand on the same road. The
> pier is near and gives little cover; the depot is far and gives good cover. Why do the two choose differently,
> and what does the game's navigation have to do with it?

The content names no choice. [project.json](project.json) declares one carrier archetype with two reasons to
shelter — stay dry, be quick — one action per reason, and two preferences, `care` and `haste`. The porter and
the courier are the same archetype with the same actions; they differ only in how much each preference is
worth to them, and that is what decides. Which place a reason serves comes out of what each carrier believes
of the places: `rank_by cover` and `rank_by nearness`.

The game supplies exactly one thing: the survey. `shelter:survey` reports, for one place, how well covered its
best reachable approach is, or that none is reachable. That is the answer to a game navigation query — a
route search over its own mesh. **No navigation mesh runs here**: in every living run a step stands in for the
survey the game would send.

| Run | What it shows |
|---|---|
| `run:unsurveyed` | The depot's approach is not yet surveyed: both carriers head for the near pier. |
| `run:surveyed` | Both surveyed: the porter takes the depot's good cover, the courier takes the near pier. |
| `run:blocked` | The depot's approach is blocked before the porter decides: it chooses the pier, and is never refused. |
| `run:last_bay` | One bay, two porters: the world refuses the second, which learns the depot is full and takes the pier by its own choice. |

Run it, from the folder that holds the repositories:

~~~sh
scribe validate blackaxiom-sdk/examples/shelter
scribe run blackaxiom-sdk/examples/shelter
~~~

## Connecting movement in a game

The runs simulate a survey. For example, the game reports `{"place": "shelter:depot", "reachable": true, "cover": 800}`
as the parameters of `shelter:survey`. Check the exact field names in the run before wiring a host.

For distant travel use a route cost and an arrival tick. Near the player, ask the game's navigation system
for reachable entrances and cover. Share the mesh and send only the relevant samples. This example uses
one public result per place. If clearance differs by actor, scope the result to that actor.

**Illustrative handoff.** Freeze coarse progress at a committed tick. Give the local mover the same actor,
trip, cargo account and reservation IDs, plus the remaining distance. Keep cargo and capacity with the
world. Confirm arrival once against the same trip before settling, or release the reservation on cancellation.
On dematerialization resume coarse progress from the last confirmed position. The runs enforce bay capacity.
They do not implement cargo, reservations or a physical mover.

## Why the decision waits for the survey

Both goals wait until the survey board is posted (`only_if` on `shelter:board.surveyed`, as the logistics
example waits for its window). A carrier that decided before the survey would rank places by what it knew
then, and a plan already formed keeps the ranking it was formed with. The run pins this: in `run:blocked` the
block is posted at tick 2, before the decision, so the porter *chooses* the pier and `never_refused` holds.
Post the same block one tick later and the porter is refused instead — the plan was already made, and the
world had to say no. Change one fact early and the choice changes; change it late and the world refuses.

The second porter is off duty (`agent.on_duty` false) until the game's step calls it out. The goals' `only_if`
keeps it out of the first three runs; only `run:last_bay` calls it.

## Who owns what

- **The world, EDICT** [authored]: the places, the links between them, each place's travel cost (held as
  `nearness`, higher is nearer, because the ranking takes the highest), whether it is taking people in
  (`receiving`), its bays (the place's `capacity`), and who has arrived. `shelter:enter` refuses a place that is
  not taking people in or whose approach was never surveyed as reachable, and the move itself is refused when
  the place is at capacity. `shelter:survey` is a world action the game submits: it sets the place's `cover`
(worth nothing when no approach is reachable) and `reachable`, and posts the board. A world rule publishes
  `full` when the last bay goes, so everyone learns it from the public board.
- **The actors, ANIMUS** [authored]: the choice. One goal per reason — `goal:stay_dry` (its action's target
  ranked by believed cover) and `goal:be_quick` (ranked by believed nearness), the same priority class, so the
  goal whose preference weighs more wins the carrier. Each goal wants a fact only its own plan sees
  (`agent.dry`, `agent.quick`), and `only_if` on the believed `agent.sheltered` ends both once a bay is taken.
- **The game** [supplied by the game]: the survey — the one navigation result, per place, per approach; and the
  clock (the tick order of the runs' steps). Everything else the engines hold.
- **The numbers** [only illustrative]: cover 50 against 800, nearness 900 against 100, `care` 800 against 100.
Any values serve; the runs assert where each carrier ends, not the arithmetic.

The world holds the place facts on one entity per place (`shelter:pier`, `shelter:depot`), each naming its
place record (`place:pier`, `place:depot`) so `shelter:enter` can move the carrier there. The facts belong to
the world; the place records carry the capacity the engine enforces.

## Try one change

Each row is one edit in a copy of the project. Predict the result before you run it.

| Change | Result |
|---|---|
| Give the porter the courier's preferences (`care` 100, `haste` 800) and run `run:surveyed` | The porter takes the pier: same facts, different actor, different choice. `porter_at_depot` fails. |
| Survey the depot at cover 40 (below the pier's 50) and run `run:surveyed` | The porter takes the pier: the ranking, not the name, picks the depot. `porter_at_depot` fails. |
| Move `run:blocked`'s blocking survey from tick 2 to tick 3, after the decision | The porter still ends at the pier — but refused, not choosing: `never_refused` fails with one refusal. |
| Shut the depot (`receiving` false) and run `run:surveyed` | The world refuses the porter's entry; it re-plans and takes the pier. `porter_at_depot` fails. |
| Give the depot two bays and run `run:last_bay` | Both porters fit: `one_bay` is observed false and `one_refused` 0. |
| Delete the `shelter:last_bay` rule and run `run:last_bay` | The refused porter still finds the pier (a failed target is left out for a while), but nobody ever believes the depot is full: both belief expectations fail. |

## When you need less

- If the game already knows where each carrier should go, it needs neither the goals nor the ranking: submit
  `shelter:enter` itself. The world's refusals still hold.
- If the choice is a rule — one place, or a fixed order — it is not a choice at all; one world action and no
  actors will do.
- The survey is worth declaring only when approaches can differ or be blocked. With one always-open approach
  per place, the game's answer is a constant and can be content.
- The cover-versus-nearness weighing needs two carriers that could sensibly differ. With one carrier, a single
  goal and a single ranking are enough.
