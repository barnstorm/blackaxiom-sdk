# What an operator may know

## Separate suspicion from identification

Compare `run:closed_seven` with `run:closed_eight`, then open the wall with
`run:open_seven`. A sound can justify investigating while the source remains
uncertain. For the same test without space or sound, swap a hidden card in
[the bidding project](bid/project.json) and compare `run:low` with `run:other_card`.

Carry this distinction into [the witness example](../alife/README.md).
Test who could identify the culprit before allowing a report to name anyone.

> A press thumps in a workshop. A corridor is on the other side of a wall; a yard is far off. The thump is the same
> whether the press is sound or damaged. What each operator does should depend only on what reaches them: a sound
> through the wall, a sight of damage only where there is a view, nothing at all in the yard. This should hold for
> any operators, in any rooms, with no player watching.

The rules in [project.json](project.json) apply to every operator. All three share one archetype and
differ only in where they are. The wall and the reach of sound are facts of the world, one attribute per room, and
no rule names a room.

## What happens

| The press thumps | The workshop | The corridor, wall closed | The yard |
|---|---|---|---|
| sound | hears it, goes to look | hears it, goes to look | hears nothing, works on |
| damaged | sees the damage, stops it | hears it, goes to look, and believes nothing about damage | hears nothing, works on |
| damaged, wall opened | sees the damage, stops it | sees the damage, stops it | hears nothing, works on |

The control is `run:damaged` beside `run:sound`: the same sound, a different hidden cause. The corridor operator
does exactly the same thing in both and believes nothing about damage in either. The workshop operator, who has the
view, is the only one whose choice differs. In `run:wall_open` the workshop operator has stepped out to the yard —
where an operator is is the game's to move — so the corridor operator is the one in reach when the wall opens.
`run:stepped_out` is the same world with the sighted operator gone: the damage shows to nobody, and nobody stops
anything.

## Which machine is damaged?

Run `scribe run blackaxiom-sdk/examples/senses run:closed_seven` and then `run:closed_eight`.
Both presses thump at tick 3. Only the damaged machine changes between runs. The workshop is empty.

| Run prefix | Corridor operator's evidence | Check |
|---|---|---|
| `closed_` at tick 4 | Both sources audible. Neither sound carries a diagnosis. | Both thumping beliefs true, both damage beliefs absent, zero stops |
| `open_` at tick 9 | The wall opens before the thumps. Sight identifies the damaged press. | One stop, only that press stops running |
| `quiet_` at tick 14 | The wall stays closed and there are no more thumps. | One inspection, both sounds expired, neither diagnosis learned |

The sound names a machine and a room. An absent damage belief means the operator cannot tell.
Only sight teaches damage, and the stop receipt goes to the operator who acted.
Change the corridor's `sees` to true in a copy. The closed runs should now fail on the damage belief for
the faulty machine. The other machine remains unknown.

## How the thump travels

`senses:thump` raises the press's counter. Two stabilization rules then work through the rooms, one room at a
time: every room that `hears` the workshop gets a `senses:sound` event, witnessed at that room; every room that
`sees` the workshop gets a `senses:sight` event, if the press is damaged, witnessed at that room. Each room's own
`hears` and `sees` decide, so opening the wall is one attribute on one room, and a room that reaches nowhere
hears nothing. Each of the two presses has a pair of rules and its own room counters.
This small example scales with the number of press and room combinations. For a large level, let the game
supply the audible and visible events from its spatial queries instead.

A witnessed event reaches the individuals who are in its place, and nobody else. The sound reading expires after
three ticks and the sight after eight: the operators go back to their work when the reading fades, and by the end
of `run:damaged` nobody still believes the thumping.

## Run it

Run from the folder that holds the repositories. Make a copy of the project before you edit it.

~~~sh
scribe validate blackaxiom-sdk/examples/senses
scribe run blackaxiom-sdk/examples/senses
scribe export blackaxiom-sdk/examples/senses
~~~

## Try one change

| Change, in a copy | Run to read | Expected difference |
|---|---|---|
| **The wall:** corridor's `sees` from `false` to `true` | `run:damaged` | `corridor_dark` observed true and `corridor_never_stops` 1: the corridor operator now sees the damage and goes for the stop — the workshop operator was first, and the world refused the second |
| **The reach:** corridor's `hears` from `true` to `false` | `run:damaged` | `two_sounds` observed 1 and `corridor_looks` 0: the thump reached one room, and the corridor operator never even looks |
| **The fade:** the sight reading's `expires_after` from 8 to 4 | `run:wall_open` | `corridor_sees` observed null: the corridor operator still stopped the press, but by the end of the run nobody remembers seeing the damage |
| **The ranking:** `goal:stop`'s `priority_class` from 30 to 5 | `run:damaged` | `workshop_stops` observed 0 and the press runs on: with the stop demoted below the look, the workshop operator only goes to look |
| **The limit:** Blue's `knows` `agent.limit` from 400 to 250 | the bid's `run:low` | `blue_raises` observed 0 and `blue_never_passes` 1: 300 now passes Blue's limit, so Blue passes |
| **The bid:** the announced `amount` from 300 to 600 | the bid's `run:low` | The same flip: the goal weights, not a script, choose raise against pass |

## Who owns what

| What | Owner |
|---|---|
| The press, its damage and counter, the rooms, which room hears and which sees, and every refusal (a thump or a stop on a stopped press) | the world, EDICT — **authored** |
| Which events exist, and who witnesses them: sound and sight are witnessed at a room | the world, EDICT — **authored** |
| What each operator believes: the thumping they heard, the damage they saw, and when it fades | each operator, ANIMUS — **authored** perceptions |
| What each operator wants: stop the seen damage (class 30), look at the heard press (20), work (10) | each operator, ANIMUS — **authored** |
| The hidden cause, where the operators are, the wall, when the press thumps, the bid and the card | the host — **supplied by the game** |
| Two presses, three rooms, three ticks of sound, eight of sight, 400 against 300 | **only illustrative** |

The steps of a living run stand in for what a game would send: the thump, the damage, the wall, a move, a bid.
Nothing else drives anything.

## When you need less

- If every actor may know everything — no wall, no distance — you need no witnessed events and no places: public
  events and one perception rule will do.
- If who may know what never changes, a game function that filters the events it hands each actor is enough. The
  witnessed event earns its keep when the world's own facts decide — a door opens, someone walks away — and the
  content should not name who is where.
- The card game needs none of it: see [bid](bid/project.json).

## The bid, with no senses at all

[Red holds a card that only Red knows](bid/project.json) and makes a public bid. Blue raises or passes by weighing
the bid against a limit only Blue knows, through the goals' `weights`: at 300 against a limit of 400, raise; at
600, pass. A different hidden card changes nothing (`run:other_card`), and Blue believes nothing about the card:
the draw reaches the drawer alone. Red, who made the bid, waits for the answer.

~~~sh
scribe validate blackaxiom-sdk/examples/senses/bid
scribe run blackaxiom-sdk/examples/senses/bid
~~~
