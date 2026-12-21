# The freight hub

## Let an institution act without a player

Run `run:regular`, `run:urgent` and `run:mill_shut`. Follow the depot that loses the
allocation. The interesting decision is what it can do next. Compare [the watch](../alife/README.md)
for a leader assigning work through other actors, then [Warehouse](../warehouse/README.md)
for what happens when a shortage lasts past a deadline.

To adapt this to faction politics, replace the parcel with a scarce escort.
Ask which district seeks help elsewhere when the escort goes to its rival.
That is a proposed experiment. The runnable project accounts for freight and money.

> A hub has one parcel and two depots are short. The depot that goes without has to do something about it, and what it does
> should depend on its own situation. This should work for any two depots, with no characters and no player.

Nothing in [project.json](project.json) names a winner or says what the loser does. Both depots have the same goals and the
same actions. They differ in one fact: the north depot supplies a clinic and cannot wait (`critical`), the south depot can.

| Who ranks higher | Who gets the parcel | What the other one does |
|---|---|---|
| South, 20 against 10 | South | North cannot wait. It pays the mill three coins for a parcel. |
| North, raised to 30 | North | South can wait. It queues. Nobody pays, and the mill keeps its stock. |
| South, and the mill has stopped selling | South | North would buy, finds nobody selling, and queues after all. |

One changed priority moves the parcel, the money and the mill's stock. No rule says so: it follows from who lost and why
they cared.

## Run it

Run from the folder that holds the repositories. Make a copy of the project before you edit it.

~~~sh
scribe validate blackaxiom-sdk/examples/logistics
scribe run blackaxiom-sdk/examples/logistics
scribe export blackaxiom-sdk/examples/logistics
cargo run --locked --manifest-path blackaxiom-sdk/examples/logistics/Cargo.toml
cargo run --locked --manifest-path blackaxiom-sdk/examples/logistics/Cargo.toml -- 5
~~~

The last two run the export in [a host of its own](src/main.rs), without SCRIBE, OMEN or ORACLE. It plays two rounds: one with
the declared priorities, one with north's priority set to the number after `--` (30 if you leave it out; 20 is a tie, which
goes to north). It ends with an error if a parcel is made or lost at any tick, if the wrong depot is served, or if the other
depot does not act on its own reason.

## Try one change

| Change, in a copy | Run to read | Expected difference |
|---|---|---|
| **Change the actor:** north's `critical` to `false` | `run:regular` | `north_buys` observed 0, `north_queues` 1, `paid` 0: the same world, and north now waits |
| **Change the world:** south's `priority` from 20 to 5 | `run:regular` | North gets the hub's parcel. South queues, and nobody pays. |
| Put two parcels in the hub | `run:refused` | `one_shipment` observed 2: it was the empty hub that refused, and nothing else |
| Move the priority step from tick 2 to tick 3 | `run:urgent` | South gets the parcel: the dispatcher had already made its plan |

**Why there is a window.** A plan that is already made keeps the ranking it was made with. So the dispatcher's goal waits for
the hub to open (`only_if`), and whatever the decision should rest on is posted by then.

## Who owns what

| What | Owner |
|---|---|
| Parcels, coins, priorities, the window, and every refusal: an empty hub, a depot that is not short, a buyer without the money | the world, EDICT — **authored** |
| Which depot to serve: the short one with the highest priority it believes in | the dispatcher, ANIMUS — **authored** |
| What to do about losing: `goal:stay_open` comes before `goal:queue`, for a depot that cannot wait | each depot, ANIMUS — **authored** |
| The clock, opening the window, and one priority | the host — **supplied by the game** |
| One parcel, three coins, the numbers 10, 20 and 30, a clinic | **only illustrative** |

Each transfer is one world action: the parcel and the coins move together or not at all.

## When you need less

- The dispatcher here always serves the highest number. If that is all yours will ever do, it is a rule and not a choice: let
  the game submit `logistics:replenish` itself. It earns an actor when hubs weigh things differently or can be wrong.
- If every depot reacts to a shortage in the same way, that is a rule too. The depots are actors because they do not.
- Add OMEN if a shortage should be remembered as a story, or a promised delivery should fall due.
- The sketch [domain-packs/logistics/design.json](../../domain-packs/logistics/design.json) only clears a shortage flag. This
  example is the one that moves stock.
