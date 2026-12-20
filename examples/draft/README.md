# The tile table

> Two players take turns to draft tiles, and a computer player should play better against someone who keeps beating it. No
> script of moves, and nobody is told which tile to take.

Everything is in [project.json](project.json). There is no code. A tile is worth one thing to the player in the first seat and
another to the player in the second. Five points win, or the higher score when the tiles run out.

All players have the same three reasons to take a tile:

| Goal | Takes | When |
|---|---|---|
| `goal:win` | a tile that wins now | always first, if there is one |
| `goal:score` | the tile worth most to me | appeal 500 |
| `goal:deny` | the tile worth most to the player across | appeal = how wary I am of *this* player, 0 to 1000 |

The world keeps how wary each player is of each other player. Losing to somebody closes a quarter of the distance to 1000.
Beating them takes a tenth off.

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

## Try one change

Make a copy of the project, change one thing, and run it. The run fails where the play differs, and shows what it observed.

| Change, in a copy | Run to read | Expected difference |
|---|---|---|
| **Change who sits there:** Green instead of Red in matches 4 and 5 | `run:learns` | `blue_denies` 0, `blue_scores` 5: three losses to Red say nothing about Green |
| **Change the world:** jade's `second` from 5 to 3 | `run:first` | `red_wins` 0: nothing wins for Red now, and the same opening wins for Blue |
| **Change the taste:** `expected_benefit` of `goal:score` from 500 to 200 | `run:learns` | Blue denies from match 2. `red_wary` ends at 577, so Red starts to deny too |
| Remove the rule `draft:lesson` | `run:learns` | `red_wins` 5: Blue loses the same way every time |
| Swap `first` and `second` in every deal | `run:learns` | Red loses three times, then denies and wins. Nothing belongs to Blue |

## Who owns what

| What | Owner |
|---|---|
| Tiles, seats, scores, whose turn it is, when a match ends, and every refusal | the world, EDICT — **authored** |
| How wary one player is of another, and what a result does to it | the world, EDICT — **authored** |
| Which reason matters now, and which tile serves it | each player, ANIMUS — **authored** |
| Dealing a match: who sits where. A person at the table sends the same `draft:take`. | the host — **supplied by the game** |
| Four tiles, their worth, five points, a quarter and a tenth | **only illustrative** |

**The players do not keep the rules; the world does.** In `run:miscalled` the game tells the wrong player to move. They try, and
the world refuses them until it really is their turn. When both moves land in one tick, the match still has one result: it is
settled once for the table (`draft:result`), not once for each move.

**A tile is read once per turn, for any number of tiles.** `draft:show` is one rule over every free tile. To add a tile, add an
entity and raise the table's `tiles`.

**What a player may know.** Everything here is open on the table. How wary Blue is goes to Blue alone. For hidden cards, send what a
player may see to that player only, as `perception:wary` does.

## When you need less

- The same opponent every time, or no memory: leave out `goal:deny`, the dimension and its two rules.
- A search several moves deep: let your own code or ORACLE choose, and keep the world.
  See [decision providers](../../guides/decision-providers.md).
- No computer players: leave out the actors. The world still keeps the turns and the score.

ANIMUS also has a bounded learning rule of its own (addendum 01, A8). SCRIBE cannot declare it yet, so this example keeps the
lesson as a record in the world.
