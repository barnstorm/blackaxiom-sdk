# ANIMUS in a game that already has a world

> Our game has its own world code and we are keeping it. We only want its people to weigh things for themselves.

**Most projects should not start here.** Declare the world and let EDICT keep its rules: see [shelter](../shelter/README.md), the same
question declared, [senses](../senses/README.md) and [the tile table](../draft/README.md). This one is for a game that links ANIMUS alone.

Run from the folder that holds the repositories.

~~~sh
cargo run --release --locked --manifest-path blackaxiom-sdk/examples/decisions/Cargo.toml
~~~

The shelter check prints `Porter pier -> depot -> pier. Courier pier. Reopened: depot.` and stops with an error if any choice differs.

## One CPU turn on your board

See `board()` in [main.rs](src/main.rs). The game owns the two legal moves and their public values.
ANIMUS gets only the permitted observations. Amber offers four points and denies one, jade offers
two and denies five. Run the command above to see Blue propose amber with denial weight 0 and
jade with weight 1000. Change the second weight to 100 and the assertion expecting jade fails.
Each comparison starts with a fresh seat. The host still has to recheck legality and commit a move.

Use a plain maximum if points alone always decide. For a whole match with persistent private learning
see [draft](../draft/README.md). This single-turn demonstration links neither OMEN nor ORACLE.

## Try one change

| Change in [shelter.rs](src/shelter.rs) | Expected difference |
|---|---|
| The depot's first approach from `(true, 800)` to `(false, 800)` | It stops at `assert_eq!(near, "depot")` with `pier`: the covered way in is closed |
| The porter's cover weight from `1000` to `100` | It stops at the same place with `pier`: the porter now weighs things as the courier does |

## Who owns what

| What | Owner |
|---|---|
| Places, approaches, whether a place is open, the clock, and carrying a choice out or refusing it | **your game.** Here it is a few lines of Rust that stand in for one. |
| What each actor believes, and which goal and step it picks | ANIMUS |
| The goals, actions and weights | **authored**, here in Rust. SCRIBE can export them as data instead. |
| The numbers, the storm, the two places | **only illustrative.** No navigation mesh runs. |

The choice is a proposal. Your world must still be able to refuse it, and must tell the actor what came of it. If you find yourself
writing turns, stock or refusals for that, stop: that is what EDICT is for.
