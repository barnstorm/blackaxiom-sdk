# Decomposition of: a theft at a market stall, who knows of it, and what comes of it

Asked for, in their words:

> When someone steals from a market stall, the people who are there see it and remember who did it. People who weren't
> there don't know, unless somebody tells them. If a guard finds out, the guard should go and arrest the thief, choosing
> the best target if there are several. If nobody has been arrested within a week, the merchant loses patience and closes
> the stall. We need a quest system and NPC AI for this.

No quest system and no NPC AI need to be written. The content is in [project.json](project.json).

## The names (one for each thing, used everywhere)

| Name | Kind | Means |
|---|---|---|
| `market:stall` | thing | a stall; `stall:fruit` is the one the story follows, `stall:bread` stands beside it |
| `place`, `merchant`, `trading`, `unanswered` | facts of a stall | where it stands; who runs it; open for business; robbed, and a week passed with no arrest |
| `market:goods` | amount | what a stall has, counted in coppers' worth |
| `guard`, `arrested` | facts of a person | one of the watch; under arrest |
| `stole` | fact of a person | stole goods worth this much. "Who did it" and "how bad" are one fact. |
| `seen_at` | fact of a person | was last seen at this place |
| `market:steal`, `market:arrest`, `market:go_unanswered`, `market:close_stall` | action and its event | the four things that can happen |
| `action:go`, `action:arrest`, `action:tell`, `action:close_stall` | what an actor decides to try | each names the world action that carries it out |
| `market:theft_followup`, `market:arrest_due` | development, obligation | a theft, and the arrest that is then due |
| `worth_telling`, `is_place`, `watch_told`, `order_kept` | beliefs only | an actor's own bookkeeping; never world facts |

One tick is one hour. A week is 168 ticks.

## Who owns each part

| Part of the requirement | Owner | How |
|---|---|---|
| someone steals | EDICT | `market:steal`. Refused if the stall is closed or has too little, or the thief is elsewhere or under arrest. Anybody may submit it: the player, a script, an actor. |
| the people who are there see it | EDICT | the event is `witnessed`: the world records who was at the place |
| and remember who did it | ANIMUS | perception rules: `<thief>.stole`, `<thief>.seen_at`. Nothing fades. |
| the others do not know | EDICT, ANIMUS | they cannot read the event |
| unless somebody tells them | ANIMUS decides, EDICT carries | `goal:tell_watch`; `core:transmit_information` over `channel:word_of_mouth`, an hour later |
| a guard finds out, goes, arrests | ANIMUS | `goal:keep_order`, planned as `action:go` then `action:arrest`, from belief |
| whether the arrest succeeds | EDICT | only a guard, only in the same place, only someone still free |
| the best target | ANIMUS | `rank_by: stole`: the greatest theft first. Going costs nothing, so distance does not outweigh it. |
| nobody arrested within a week | OMEN | obligation `market:arrest_due`, 168 ticks, one for each theft |
| so it has gone unanswered | OMEN asks, EDICT commits | `market:go_unanswered` sets `unanswered` |
| the merchant loses patience and closes | ANIMUS, then EDICT | his `goal:close_up` and `market:close_stall`. The story does not close the stall for him. |
| who chooses, if not ANIMUS. Why? | nobody | no reason to replace it. No ORACLE, no chooser. |
| the theft, the walk, the arrest, the shutters, a quest log | host or game engine | from events and queries. `run:on_screen` has a host carry out a guard's actions. |

## Assumptions to confirm with the designer

1. *Best target* is the thief who stole the most, even if another is nearer. For nearest first, remove `"cost": 0`
   from `action:go`.
2. *Nobody has been arrested* is taken literally: any arrest after the theft calms the merchant, even of another thief.
3. Witnesses send word to one guard, not to every guard. That guard is the only one who acts.
4. An arrest, who is of the watch, and a stall that went unanswered are public. Only thefts and comings and goings need
   a witness.
5. An arrested thief stays where he is and cannot steal. A jail was not asked for.
6. A guard who does not find the thief tries again a day later.

## Nobody needs to build

Memory, perception, planning, target choice, rumour, a quest state machine, a timer, saves. ANIMUS, EDICT, OMEN and the
session have them. Walking, animation and the quest screen are the game engine's.

Missing or limited, and where:

- **In this content:** `market:theft_followup` names no stall. Its trigger takes the stall from the theft
  (`context_map`), the role `market:the_stall` is that stall, and the request reads it:
  `"parameters": {"stall": {"role": "market:the_stall"}}`. So one graph serves every stall (`run:two_stalls`). The
  merchant's `goal:close_up` still names `stall:fruit`: a second merchant who should lose patience needs a goal of
  their own.
- **Not in the engine (ANIMUS):** two things learned in one tick about the same fact of the same person: the first one
  stays. The thief who steals and leaves within one hour is remembered where he stole.
- **In this content:** a belief holds one value, so of two thefts by one thief the witness remembers the later.
- **Host:** the project relies on `perceive_setup` (who is a guard, which places exist), so the host must call it before
  the first tick.
- **Host:** do not start `market:theft_followup` by name. Its trigger starts it, once for each theft; naming it as well
  starts a second one.

## How we will know

| Run | It shows |
|---|---|
| `run:caught` | seen, told, arrested once; the witness still knows a week later; the stall still trades. The other guard was not told, does not know, and does nothing. Saved and loaded midway. |
| `run:best_target`, `run:both_thieves` | the worse thief first, then the other, each once |
| `run:worst_though_farther` | the worse thief although another is at hand |
| `run:fled` | a refusal: the thief is gone, the world refuses the arrest, nobody is arrested, the stall closes |
| `run:unseen` | the bad ending, and nobody who knows: no word, no guard, no arrest; after a week the merchant closes. The stall that was not robbed is not marked. |
| `run:two_stalls` | two thefts at two stalls: each starts its own week, and each week asks the world about its own stall |
| `run:not_yet` | the same an hour earlier: still trading |
| `run:on_screen` | a host carries out the guard's actions and it comes out the same |
| `scenario:refusals` | everything the world refuses, whoever asks |

## Checks

- [x] No fact is kept in two places. `stole` and `seen_at` are records of the world; actors hold beliefs about them.
- [x] No name has a second name.
- [x] Each part still makes sense with the others switched off. Without OMEN the merchant stays patient. Without ANIMUS
      the world still refuses and records, and the host can submit the same actions. This follows from the design; it was
      not run.
- [x] Nothing here scripts what an actor will do.
