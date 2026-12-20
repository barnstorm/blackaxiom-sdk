# The ferry

> Somebody gives up their berth so that another's medicine can cross. A third person's cargo is left on the quay because of
> it. Years later the one who was helped should still favour them, the one who lost by it should still hold it against them,
> and whoever inherits the ferry should inherit what it owes. This should happen between any people, with or without the
> player.

The content names nobody. [project.json](project.json) declares what a favour is, what it costs, what a skipper wants and
what makes two people friends. Everybody in its living runs is created while the world runs.

Run from the blackaxiom-sdk repository. If you are reading an installed copy of the skill, use the repository for this
command. Make a copy of this folder before you edit it: the shipped project is the passing side of every row below.

~~~sh
scribe validate examples/ferry
scribe run examples/ferry
~~~

`validate` checks the declarations and prints the package hash of each part. `run` carries out the scenario and the eight
living runs, and prints each expectation with what it observed. `scribe run examples/ferry <run id>` runs one of them.

**Try one change.** Each row is one experiment: the edit, the run to read, and the lines that change when the edit crosses
the line. Every row has been run in both directions.

| Question | Run to read | One edit | Expected difference |
|---|---|---|---|
| What does one deed do, years later? | `run:remembered` beside `run:no_deed` | Delete the `ferry:stand_aside` step at tick 4 from `run:remembered` | `thinks_well` observed 0, `repaid` 0, `sabotage` 0, `one_story` 0: the years pass, nobody is favoured and nobody is harmed |
| What does the correction do? | `run:put_right` | Delete the `ferry:put_right` step at tick 301 | `forgiven` observed 1: the grudge acts after all |
| What decides between a grudge and a debt? | `run:torn` beside `run:cleared` | Change `goal:get_even`'s `priority_class` from 30 to 5. It holds for the whole project, so `run:remembered` loses its `sabotage` too | `revenge` observed 0, `repay` 1: with the grudge demoted, the same world gets the debt repaid |
| Does the run really save and load? | `run:remembered` | Change `save_load_at` from 400 to 734 | None: the same expectations pass, from a session loaded between the asking and the choosing |
| Does the heir inherit the debt? | `run:handover` | Delete the effect of `ferry:succeed` that sets the heir's `owes` | `inherited` observed null: the world owes nobody |
| Can a feeling be inherited? | `run:handover` | Add a perception on `ferry:succeed` that tells the heir `regard` 60 toward the one owed | `unknown` observed 60: the run catches an invented memory |
| Is the second grant really refused? | `scenario:refusals` | Change step:16's `expect` from `failed` to `completed` | The scenario fails at step:16 with `(not as expected)` |
| Whose rule refuses it? | `run:one_berth` | Change the precondition of `ferry:grant_passage` from `gt` 0 to `ge` 0 | `only_once` observed 2, `none_left` observed -1: the world granted a berth it no longer had |
| Does the story steer anybody? | any run | Delete `ferry:old_debt` from `graphs` (and the two `development` expectations that name it) | None: every actor result is the same |

## Who owns what

| What | Owner | Where it is written |
|---|---|---|
| Which berth is open, who is owed a crossing, who lost a cargo | the world, EDICT — **authored** | the attributes `berths`, `owes`, `losses`, and the `world_actions` |
| The refusal of a berth given twice | the world — **authored** | the precondition of `ferry:grant_passage` |
| What each person thinks of another | each actor, ANIMUS — **authored** perceptions, the actor's private beliefs | the `regard` dimension, `perception:felt` |
| Who waits, who is owed, who wronged me | each actor's memory — **authored** | `perception:asked` (expires after seven days), `perception:helped`, `perception:wronged` |
| Which want comes first | each actor — **authored** | `goal:get_even` (class 30) over `goal:honour_debt` (20) over `goal:fill_berth` (10) |
| Who becomes an actor | **authored** promotions; the session makes them | `promotion:licensed`, `promotion:heir` |
| What the story may surface | OMEN — **authored** graph; the game shows it | `ferry:old_debt`, `host_actions` |
| Submitting commands, saving, loading | the host — **supplied by the game** | a run's steps stand in for the game's commands, `save_load_at` for its saves |

The numbers (60 of regard per deed, seven days of waiting, 740 ticks for two years) and the people p1 to p6 are **only
illustrative**. Every name — `ferry:grant_passage`, `regard`, `waiting`, `owed` — is the same name in the world, the actors
and the story.

## A deed, and its absence

`run:remembered` and `run:no_deed` are the same two years; only the first has the deed at tick 4. Look at the effects of
`ferry:stand_aside`: the receiver's regard for the giver rises 60, the loser's falls 60, and the receiver's ferry now owes
the giver. `perception:helped` and `perception:wronged` carry those to the two skippers. Two years on, the first carries the
giver because the ferry owes them, and the second spoils the giver's cargo: `repaid`, `sabotage`, `loss`, and `not_them`
says the second gave the berth to somebody else. Delete the deed and every one of those observations goes to its neutral
value.

## The correction

`run:put_right` adds one step at tick 301, well before the choices. `ferry:put_right` sets the mistaken regard back to zero
and `perception:not_to_blame` clears `wronged_me`. The second skipper, told in time, spoils nothing; the first still repays.
A motive is taken away without touching the debt.

## A grudge against a debt

`run:torn` and `run:cleared` are the same world with one step more: the correction at tick 6. In `run:torn` the skipper's
first choice at the open berth is revenge, and the berth stays open; in `run:cleared` it is repayment. No step chooses for
the skipper: the steps only submit world events, and the ranking of the goals does the rest. Demote the grudge
(`priority_class` 5) and the same world gets the debt repaid. Delete the correction from `run:cleared` and it fails exactly
`run:torn`'s way: `revenge` 1, `repay` 0, `open` 1, `debt` still owed.

## Save and load in the middle

`run:remembered` saves after tick 400 and carries on from the loaded session, so the deed's memory and the debt cross a
save boundary on the way to the choices at tick 734. The report (`scribe run examples/ferry run:remembered --json`)
records the tick in `reloaded_at`. Move the boundary to 734, between the asking and the choosing, and nothing changes:
the run reads its expectations from state that survived the save.

## Succession

`run:handover` and `run:inherited`. `ferry:succeed` moves `owes` to the heir and closes the skipper's account;
`perception:inherited` tells the heir who is owed. Nothing tells the heir how to feel: `unknown` asserts no opinion of the
creditor, and `run:inherited`'s `no_warmth` asserts none of the old skipper's regard. Both halves are caught by an edit:
delete the effect that carries `owes` and `inherited` observes null; add a perception that hands over a feeling and
`unknown` observes it. The heir also repays (`heir_repays`) and the debt is then settled (`heir_clear`).

## A grant refused because the berth is taken

`scenario:refusals` step:16 asks again after step:15 gave the berth away. The world refuses, and the step records the
reason: `PRECONDITION_FAILED the precondition of ferry:grant_passage does not hold`. `run:one_berth` asserts the
consequence: exactly one `ferry:grant_passage` event, and no berth left. Flip the step's expectation and the scenario
fails; relax the precondition and the world hands out a crossing it no longer has.

## The story

`ferry:old_debt` is one node that waits for the helped person's regard for the helper to reach 100 — a second favour,
however much later. Then it asks the host to run `ferry:show_friendship`, and the game shows the friendship. It sets no
attribute, wakes no goal and refuses nothing. Leave the graph out and every actor result is the same: the whole suite
passes unchanged without it. In a copy of `run:remembered`, a second favour at tick 735 raises the regard to 100; the node
fires, the host answers, and the story resolves. The first skipper still repays, and the second answers the new wrong the
second deed did them: the story asked nobody to do anything.

## What can be left out

- **The story.** It only surfaces the friendship; a plain game function can react to a regard of 100 and show it. Keep
  OMEN when the consequence should outlive the people, or when it needs obligations and deadlines the game does not want
  to own.
- **ANIMUS.** For a fixed, small roster a game function can hold "who owes whom" and pick whom to carry. The game then
  owns the truth and the refusals itself. The ferry earns its actors when people come and go — licences, heirs — and each
  decides for itself, so the same content works between any people.
- **ORACLE.** Nothing here needs it: the choice is a ranking of declared goals, not a search.

`scribe export examples/ferry` writes `dist/`: the packages a host opens without SCRIBE.
