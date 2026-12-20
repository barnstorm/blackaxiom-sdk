# Sensing a world and changing a decision

Run from the blackaxiom-sdk repository beside blackaxiom-animus and blackaxiom-nexus.
If you are reading an installed copy of the skill, use the repository for this command.

~~~sh
cargo run --release --locked --manifest-path examples/decisions/Cargo.toml
~~~

The executable checks the examples and prints the decisions. [main.rs](src/main.rs) creates an ANIMUS
kernel per player once. It declares a small fixed set of possible goals and one action per goal.
Each player receives observations, then ANIMUS ranks eligible goals and plans a step.
The example reads the first step as a proposal. The game owns the world and the clock.
For execution with receipts, see the [session example](../warehouse/README.md).

**Try one change.** Each row below already runs both sides of an experiment with the command above.
Find the listed input in the linked Rust file and predict the second result. To test your own variant,
change that input and rerun. The matching assertion will report a different decision if your change
crossed the threshold: it stops the run at the changed decision, so each row also names the assertion
that stops it, what it reports, and what the unedited run prints. The assertions are ordinary
`assert!`s and fire in the release run too.

| Question | Input to vary | What you see |
|---|---|---|
| [Which approach is open?](src/shelter.rs) | Set the depot's approach A from `(true, 800)` to `(false, 800)` in its declaration | The run stops at `assert_eq!(near, "depot")` reporting `pier`: with only approach B, the depot scores −200 against the pier's −50. The unedited run prints the row's both sides: block A and the porter changes to the pier; reopen A and the depot wins again. |
| [What matters to this actor?](src/shelter.rs) | Change the porter's cover weight from `1000` to `100` (A open) | The run stops at the same `assert_eq!(near, "depot")` reporting `pier`: the porter now scores the depot at −220 against the pier's −95, the courier's arithmetic. In the unedited run the same readings give depot for the porter and pier for the courier. |
| [What can the operator see?](src/senses.rs) | Change `sense(&mut nearby, 3, false, true)` to use `true` for clear view | The run stops at `assert_eq!(nearby.choose(), "inspect")` reporting `stop`: visible damage of 1,000 outranks the sound's 600. The unedited run prints the row's other half: with no further signals, both operators propose work (`Both quiet: work.`). |
| [What can the bidder see?](src/senses.rs) | Change `red_hand` from `"ace"` to `"two"`, then `bid` from 300 to 600 | The hand change stops the run at `assert_ne!(control.red_hand, auction.red_hand)`: the two hands must differ for the either-hand check. The bid change stops it at `assert_eq!(first.0, "raise")` reporting `pass`. The unedited run prints the row: `Bid 300 with either hand: raise. Bid 600: pass.` — the hidden hand changes nothing, the public bid does. |
| [Is a threat worth a point?](src/board.rs) | Replace `&[("gain", 1000)]` with `&weights` on the opening board | The run stops at `assert_eq!(opening, "amber")` reporting `jade`: taking away Red's win is worth more than four amber points. The unedited run, with full weights on both seats, prints `Draft ["jade", "amber", "opal", "ruby"], score [6, 4]`: Jade for one and a 6–4 win, where score only gave Amber and a 6–7 loss. |
| [Whose results matter?](src/board.rs) | Replace `red.who` in `early.choose(&mut blue, red.who)` with `"stranger"` | The run stops at `assert_eq!(familiar, "jade")` reporting `amber`: Blue treats Red like a stranger, whose estimate is the default 500. The unedited run prints `Early board: fresh amber, against Red jade, against a stranger amber.` |

What is **authored** here is the Rust side: the declarations of goals, action preconditions,
utility weights and learning rules. What is **supplied by the game** in a real use is the rest: the
legal options, the observations, the timing, the confirmed results, and every applied move — only
the draft applies moves in this example. What is **only illustrative** is the scenery and its
numbers: the storm, the presses, the four tiles, the cards. ANIMUS holds each actor's beliefs and
private estimates in memory for this run. These examples use no SCRIBE export, EDICT, OMEN or
ORACLE. For a fixed response with no competing priorities or memory, a game function can answer
directly.

## Shelter

[Run the decisions in shelter.rs](src/shelter.rs). A storm is coming. A porter carrying dry goods
and a courier carrying an urgent message can both reach the pier or the depot.

The [interview with GSC programmer Dmitriy Iassenev](https://blog.jilecek.cz/blog/2022/04/13/a-life-emergent-ai-and-s-t-a-l-k-e-r-an-interview/)
describes a coarse travel graph connected to detailed local navigation, and places that give
inhabitants work. Here the place offers shelter. Wind protection is a property we chose for this example.
The approach samples stand in for results from a game navigation query. No navigation engine runs here.

| What supplies the observation | Pier | Depot |
|---|---|---|
| Distant travel cost | 100 | 300 |
| Local approach A | reachable, cover 50 | reachable, cover 800 |
| Local approach B | blocked, cover 950 | reachable, cover 100 |

1. Far away the porter knows both places are open. Local cover contributes zero. The pier is closer.
2. Materialize the same porter. For each place the game reports the best **reachable** cover.
   Even a cover value of 950 is useless behind a blocked gate. The porter values cover minus travel.
   The depot scores 500 against the pier's −50, before the common urgency of 100.
3. Give the courier the same observations. The courier values cover at one tenth as much.
   The pier wins with −95 against −220. Neither place names a preferred visitor.
4. Block approach A at the depot. Approach B still works, so the depot remains legal.
   Its score falls to −200. The porter changes course to the pier.
5. Block B too. The example checks that the depot becomes ineligible. Reopening A brings the
   porter back to the depot.

### Connecting actual navigation (design sketch)

| Design question | Where it belongs |
|---|---|
| Is the depot open? Is there a dry bay free? | The world owner, EDICT or the game. A reservation can still fail if another porter arrives first. |
| Can this body reach a bay? How exposed is the approach? | Game navigation. Attach clearance, wind exposure or slope to polygons or grid cells. Query with this body's traversal capabilities. |
| What can this actor know? | Report permitted observations against the same place identity. Keep a hidden obstruction unknown until detected. |
| Should I go there? | ANIMUS or a game decider weighs accessible alternatives against the actor's priorities. |
| How do I get there? | The game chooses the local path, steers and reports arrival or failure. An intent alone never consumes capacity. |

For a live game, query a bounded set of entrances near a relevant destination. Keep the winning approach
handle and navigation revision in the game. Invalidate that result when the route changes and recheck
before moving. Send only changed observations to interested actors. Avoid copying a grid into every mind.

The example changes a proposed destination before execution. A real handoff during travel also needs
one owner for movement, the same actor and operation identities, progress, cargo and any reserved bay.
Retire the coarse executor before the local one advances. If transfer cannot preserve a commitment,
keep the current representation. On departure, discard transient navigation samples and retain lasting
knowledge according to the game's observation rules. Test a blocked bay during transfer and check that
the porter neither delivers twice nor forgets the job.

## Senses

[An operator hears a press and checks it](src/senses.rs). A normal press and a damaged one can
make the same thump. The game samples the signal separately for each observer. ANIMUS receives a
reading with the source, evidence ID, confidence and expiry. Its goals decide how to respond.

| Observer | Available evidence | Proposed action |
|---|---|---|
| Three units away behind a wall | Loudness 600, damage unknown | Inspect either machine |
| Same distance with a clear view of damage | Loudness 600, visible damage 1,000 | Stop the press |
| Clear view of a working press | Loudness 600, no damage signal | Inspect, then resume work when the sound expires |
| Eight units away | Below hearing threshold and outside visual range | Continue work |

The two operators behind the wall have identical belief records, down to the evidence and
confidence. At tick 2 they can see the presses. At tick 3 the last sound and sight readings
expire. Both operators propose work, and the damaged press's diagnosis returns to unknown.

The wall blocks sight. Sound loses 100 per unit from 900 and must reach 300 to register.
Sight requires a clear view within four units. These are example game rules. Work has a standing
value of 200. The goals read loudness and visible damage directly. Confidence is recorded separately
and does not automatically multiply utility. Missing evidence stays unknown. The example proposes
actions only. A real shutdown still requires authorization and confirmation from the machine owner.

For a larger world, start with the game's nearby listeners, filter by range, then pay for occlusion
checks on the remaining candidates. A smell could persist in a ventilation zone after the source
leaves. Test what remains unknown and when the evidence stops being useful.

### Public bid, private hand

In [`bids`](src/senses.rs) the game owns Red's cards and publishes `red.bid`. Blue compares
that bid with its own limit of 400. Raising gets the limit as utility and passing gets the bid.
The check compares the entire belief records and proposed actions for two different hands
at bid 300. Blue's belief about `red.hand` must remain unknown. Raising the public bid to 600
makes passing more attractive. The example stops at the proposal. It implements no settlement.

## Draft

[Read the complete board and two CPU policies](src/board.rs). Blue and Red each start on two points.
Blue moves first. Take one unclaimed tile per turn. Seven points wins immediately. Otherwise the high
score when the tiles run out wins, with equal scores a draw.

| Tile | Blue gains | Red gains |
|---|---:|---:|
| Amber | 4 | 1 |
| Jade | 1 | 5 |
| Opal | 3 | 2 |
| Ruby | 2 | 1 |

Each seat is an actor. The board computes public facts for the active seat. A legal tile contributes
100 per point, 2,000 for winning now and 1,000 for taking a tile that would win for the opponent.
ANIMUS applies those weights. A taken tile fails eligibility even if its printed value is excellent.

| Opening policy | Blue's first move | What happens |
|---|---|---|
| Score only | Amber for four | Red takes Jade and wins 7–6. |
| Also value winning and blocking | Jade for one | Red takes Amber, Blue takes Opal, Red takes Ruby. Blue wins 6–4. |

Only the active CPU runs. The board rejects an out-of-turn move, a second claim on a tile and a move
after victory. A human seat can submit the same tile ID to the same function. The code checks both lines
of play. The heuristic sees immediate threats and makes no claim to optimal play.

### Changing the game

- **Hidden hands.** Give the seat its own hand and public evidence. Change a hidden card while holding the
  visible view fixed and verify that the CPU receives the same inputs.
- **Longer tactics.** For search several moves ahead, use a game decider or a suitable decision provider
  with a work budget and isolated hypothetical positions. Submit only the selected move to the live board.
  [Choosing a provider](../../guides/decision-providers.md) explains the options.
- **Larger boards.** These four tiles are fixed at load. For a large changing board, generate legal moves
  from the current position and bind targets. Avoid declaring a separate goal for every possible board state.
- **Optional parts.** EDICT can own a board's permitted changes if you want a declarative world. OMEN can
  track a campaign consequence across matches. The draft itself needs neither. A purely tactical opponent
  with no persistent beliefs or priorities can also use a game search directly.

## Adaptation

[Play several matches with the same Blue seat](src/board.rs). Here aggressive play means spending
a move to take something valuable away from Red, even when Red has no immediate winning move.

Blue still values its own points and immediate victories. It also values denial according to a private
estimate called pressure. ANIMUS supplies the bounded update and duplicate protection. The example host
explicitly feeds confirmed results to the adaptation rule and converts the estimate into a utility input.
This is a chosen policy for this CPU. The engine cannot infer that a particular loss deserves retaliation.

For each distinct public result, move one quarter of the remaining distance toward 1,000 after a loss
or toward zero after a win, truncating the delta toward zero. Keep the estimate across matches.
The sample rejects concealed evidence and checks that replaying a result cannot teach the CPU twice.

| Experience | Pressure | Amber value | Jade value | Next opening |
|---|---:|---:|---:|---|
| Fresh | 500 | 450 | 350 | Amber |
| Red wins with Jade once | 625 | 462 | 412 | Amber |
| Twice | 718 | 471 | 459 | Amber |
| Three times | 788 | 478 | 494 | Jade |
| Blue wins a separate scoring position | 591 | 459 | 395 | Amber |

The table compares the original opening, excluding the common urgency. Each tile earns 100 per own
point plus the opponent's points times pressure divided by ten, rounded down. The example also sets
Red's score to zero. On that identical early board a fresh CPU chooses Amber and experienced Blue
chooses Jade. After a scoring win Blue returns to Amber. No turn number or forced move drives the switch.

**Where learning changes play.** In [board.rs](src/board.rs), `teach_blue` ignores unfinished
games and draws. It takes the winner from the final score and passes a unique match ID to
`adapt`. The game registers one rule and one field per public opponent in this small roster.
Blue owns both estimates. `Board::choose` reads the appropriate field and supplies this term
to the same utility evaluator for every tile.

~~~rust
cpu.see(id, "deny", POINTS[i][them] * pressure / 10);
~~~

On the early board, Red's estimate is 788 while a stranger's defaults to 500. The run checks
`Early board: fresh amber, against Red jade, against a stranger amber.` Returning to Red still
gives Jade. The result IDs and estimates last only for this run. A longer campaign would need
stable player and match IDs and a retention policy for duplicate protection. OMEN could offer
a rematch after public defeats. Accepting it and deciding how to play remain separate choices.
