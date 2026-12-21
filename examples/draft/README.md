# The tile table

From the SDK root, run these with the SCRIBE build pinned by this SDK.

~~~sh
scribe run examples/draft run:learns
scribe run examples/draft run:stranger
scribe run examples/draft run:recovery
~~~

Look for `blue_wary` ending at 468 for Red, 250 for Green on first meeting,
and 601 for Red after the sixth match. The last match starts at 468. Blue
goes back to scoring, loses, and becomes more cautious again. Check `spectator`
to see why a player who sits out learns nothing. For a game that keeps its
own board, compare the [Rust decision example](../decisions/README.md#adaptation).

> Two players take turns to draft tiles, and a computer player should play better against someone who keeps beating it. No
> script of moves, and nobody is told which tile to take.

Everything is in [project.json](project.json). There is no code. A tile is worth one thing to the player in the first seat and
another to the player in the second. Five points win, or the higher score when the tiles run out.

All players have the same three reasons to take a tile:

| Goal | Takes | When |
|---|---|---|
| `goal:win` | a tile that wins now | always first, if there is one |
| `goal:score` | the tile worth most to me | appeal 500 |
| `goal:deny` | the tile worth most to the player across | appeal = how wary I have become of *this* player, 0 to 1000 |

Each player learns how wary to be of each other player, by two **learning rules**. Losing to somebody closes a quarter of the
distance to 1000. Beating them takes a tenth off. The goal reads it as `{agent.across}.wary`, so it serves every opponent.

| Match | Wary of Red | Blue opens with | Result |
|---|---|---|---|
| 1, 2, 3 | 0, 250, 437 | amber, its best tile | Red takes jade and wins |
| 4 | 577 | **jade**, the tile Red needs | Blue wins |
| 5, against Red | 520 | jade | Blue wins |
| 5, against Green instead | 0 | amber | Green takes jade and wins |

Blue did not become a better player. It learned something about Red. And by now Red is getting wary of Blue.

## Run it

Run from the folder that holds the repositories.

~~~sh
scribe validate blackaxiom-sdk/examples/draft
scribe run blackaxiom-sdk/examples/draft
~~~

`run:learns` is also saved and loaded after tick 40, between two matches: what Blue learned survives a save.

## What changes the next move?

In `run:recovery`, Blue plays Red a sixth time. The previous two wins reduced its estimate to 468.
The weight in `goal:deny` reads the current opponent through `{"belief": "{agent.across}.wary", "weight": 1000}`.
At 468 it loses to the score goal's 500. Blue takes amber again, loses and reaches 601.
Look for `blue_scores` 4, `blue_denies` 2 and `red_wins` 4. Green has no estimate of Red.

The game supplies seats. The world's settlement rule emits one result, and the two learning rules route
it to the winner and loser. The game never has to select a move from a win count. Only feed confirmed
outcomes into these rules. A second event ID describes new evidence.

To check a repeated event ID and evidence hidden even from a named recipient, run
`cargo test --manifest-path blackaxiom-animus/Cargo.toml --test learning`.
These are separate provider tests. The default evidence retention is 100 ticks.
Keep the original event identity and handle retries beyond that window in your game.

## Try one change

Make a copy of the project, change one thing, and run it. The run fails where the play differs, and shows what it observed.

| Change, in a copy | Run to read | Expected difference |
|---|---|---|
| **Change who sits there:** Green instead of Red in matches 4 and 5 | `run:learns` | `blue_denies` 0, `blue_scores` 5: three losses to Red say nothing about Green |
| **Change the world:** jade's `second` from 5 to 3 | `run:first` | `red_wins` 0: nothing wins for Red now, and the same opening wins for Blue |
| **Change the taste:** `expected_benefit` of `goal:score` from 500 to 200 | `run:learns` | `blue_denies` 5, `red_wins` 2: Blue opens with jade after one loss and wins three matches. That wears its wariness down, so it opens with amber again in match 5 and loses |
| **Change the learner:** `rate` of `learning:lost` from 250 to 600 | `run:learns` | `blue_denies` 5, `red_wins` 2: one loss is enough to change how Blue opens. Two wins later it has eased below 500, and it loses match 4 the old way |
| Remove the rule `learning:lost` | `run:learns` | `red_wins` 5: Blue loses the same way every time |
| Swap `first` and `second` in every deal | `run:learns` | Red loses three times, then denies and wins. Nothing belongs to Blue |

## Who owns what

| What | Owner |
|---|---|
| Tiles, seats, scores, whose turn it is, when a match ends, and every refusal | the world, EDICT — **authored** |
| How wary I have become of somebody, and what a result does to it | each player, ANIMUS — **authored** learning rules |
| Which reason matters now, and which tile serves it | each player, ANIMUS — **authored** |
| Dealing a match: who sits where. A person at the table sends the same `draft:take`. | the host — **supplied by the game** |
| Four tiles, their worth, five points, a quarter and a tenth | **only illustrative** |

**The players do not keep the rules; the world does.** In `run:miscalled` the game tells the wrong player to move. They try, and
the world refuses them until it really is their turn. When both moves land in one tick, the match still has one result: it is
settled once for the table (`draft:result`), not once for each move.

**A tile is read once per turn, for any number of tiles.** `draft:show` is one rule over every free tile. To add a tile, add an
entity and raise the table's `tiles`.

**What a player may know.** Everything here is open on the table, and how wary Blue is stays with Blue. For hidden cards, send
what a player may see to that player only, as `perception:mine` does.

## When you need less

- The same opponent every time, or no memory: leave out `goal:deny` and the two learning rules.
- A search several moves deep: let your own code or ORACLE choose, and keep the world.
  See [decision providers](../../guides/decision-providers.md).
- No computer players: leave out the actors. The world still keeps the turns and the score.
- Something the whole town should know, such as a feud or a debt: keep it in the world as a relationship, and let players
  perceive it. A lesson is private.
