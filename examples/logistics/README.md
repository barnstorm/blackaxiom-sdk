# The freight hub

> One parcel is available and two depots are short. The dispatcher sends it to the depot with the highest
> priority, the world refuses a second shipment because the hub is empty, and the depot that lost asks for
> the next one. This should happen for any two priorities, with or without a player.

The content names no winner. [project.json](project.json) declares a hub, two depots and one parcel, and a
window the hub opens before anything ships. Which depot is served comes out of a ranking the dispatcher
holds; the living runs pick the winner by changing one priority while the world runs.

The domain sketch [domain-packs/logistics/design.json](../../domain-packs/logistics/design.json) only flips a
shortage flag: its `replenish` sets `short` to false and moves nothing. This example is the one that moves
stock: `logistics:replenish` transfers the parcel from the hub's account to the depot's, and EDICT refuses
the transfer when the hub holds none.

| To see how to | Look at |
|---|---|
| declare one shipment, and no more | the `balances` of `hub:dispatch`, and the precondition of `logistics:replenish` |
| let one number decide between two short depots | the `targets` of `action:dispatch`, with `rank_by: priority` |
| make a decision wait for what the host changed | the `window` attribute, the `only_if` of `goal:dispatch`, and each run's first step |
| refuse a shipment with nothing moving | the step at tick 5 of `run:refused` |
| give the loser its own next choice | `goal:queue` and `action:queue` |

## Run it

Run from the folder that holds the repositories. Make a copy of the project before you edit it.

~~~sh
scribe validate blackaxiom-sdk/examples/logistics
scribe run blackaxiom-sdk/examples/logistics
scribe export blackaxiom-sdk/examples/logistics
cargo run --locked --manifest-path blackaxiom-sdk/examples/logistics/Cargo.toml
cargo run --locked --manifest-path blackaxiom-sdk/examples/logistics/Cargo.toml -- 5
~~~

The host steps the exported project through two dispatch rounds and checks both. The first round uses the
declared priorities, so the parcel goes south (20 over 10). The second round sets north's priority to the
number after `--`, 30 by default: any number at or above 20 sends the parcel north, anything below 20 leaves it south, and exactly 20 is a tie the engine's own order gives to
north. The program exits nonzero when the hub and the two depots ever hold other than one parcel between
them, when the wrong depot is served, or when the loser stays quiet.

## The window, and why it is there

The host opens the dispatch window at tick 2, the way a game opens it at nine in the morning. The
dispatcher's goal is possible only while the window is open, so the plan that chooses the depot is formed
after the board has carried the priorities. A plan already formed keeps the ranking it was formed with:
move the priority step of `run:urgent` from tick 2 to tick 3, after the window, and the run fails, because
the plan was formed with the old ranking and the parcel still goes south. The changed priority is on the
board a tick later, and nothing re-plans a plan that still looks sound.

What each part holds at the end of a round is also one tick behind what the world did: the depots see the
shipment has left before they ask for the next one. This is the engines' own order, not a delay to work
around: submit early what a decision should rest on.

## Who owns what

- **The world, EDICT** [authored]: the parcels, the accounts, the priorities, the window, and every
  refusal. Nothing moves except by `logistics:replenish`, which refuses a depot that is not short, a hub
  with no parcel, and a closed window. Parcels are conserved because the transfer is one world action.
- **The actors, ANIMUS** [authored]: the dispatcher reads the public board and ranks the short depots by
  the priority it believes; the depot that lost wants a place in the next round and backorders. Nobody is
  told who won: each learns it from the board.
- **The host** [supplied by the game]: the clock, the window, one priority from the command line, and the
  reading of the balances through the session. It never writes world state directly: it submits commands
  and reads receipts.
- **Left out**: OMEN, ORACLE, and a chooser in the host. A game that already knows which depot to serve
  needs neither dispatcher nor ranking: it can submit `logistics:replenish` itself. A game that wants a story
  about a depot kept waiting can add OMEN. One that wants a different way of choosing can give ANIMUS a
  decision profile, or choose in the host.
- **Only illustrative**: the two depots, the one parcel, and the numbers 10, 20 and 30.

## Try one change

Each row is an edit you can make in a copy of the project. Predict the second result before you run it.

| Change | Result |
|---|---|
| Lower south's declared priority in `project.json` from 20 to 5, run `run:regular` | North receives the parcel. The run fails on every expectation that named south, which is the point: the winner was the ranking, not the content. |
| Move the priority step of `run:urgent` from tick 2 to tick 3 | The parcel still goes south and the run fails: the plan was formed with the old ranking. |
| Give the hub two parcels in `project.json` and run `run:refused` | The second shipment leaves, and the run fails on `one_shipment` and `one_transfer`: the refusal was the empty hub. |
| Run the host with `-- 5` | The second round still goes south, and the host says so without failing: 5 is below 20. |
