# Decompositions

Each has the tempting answer first, because that is the one to recognise.

## 1. "Guards should come running when they hear a fight."

*Tempting:* a signal from the fight to every guard in range, and a state machine in the guard.

- The fight is an event in the world. It is `witnessed`, so only those there know of it: **EDICT**.
- Hearing it is a perception rule; going is a goal and an action: **ANIMUS**.
- Who *could* hear, if it depends on walls and distance: the **game engine** knows, so it tells the actor. It reports the
  observation; it does not give the order.
- Running, pathfinding, drawing a sword: **game engine**.

## 2. "A door needs a key."

*Tempting:* an actor, a belief, an action `unlock` with a plan.

- A door, `locked`, and an action whose precondition is the key: **EDICT**. That is all.
- The animation and the rattle when it is refused: **game engine**.
- Only if somebody should *look for* a key does **ANIMUS** come in. Not every noun needs every engine.

## 3. "The merchant remembers that you cheated him and charges you more."

*Tempting:* an `angry_at_player` flag in the game, and a price multiplier in a script.

- The cheating was an event, and what the merchant holds of it is a belief: **ANIMUS**. Someone who did not see it and was
  not told does not know.
- Trust between two people, if others act on it too: a relationship dimension in **EDICT**.
- The asking price is his choice; the sale, and whether the money is there, is a world action: **EDICT**.
- Whether to retaliate, forgive or keep trading is his choice (**ANIMUS** or a game decider).
  **OMEN** can organize a later encounter if the design calls for one. Time passing alone requires no story.

## 4. "If the player spares the bandit, he comes back in chapter three."

*Tempting:* `if spared_bandit:` in chapter three's script.

- Spared or not is a fact that follows from what was done: **EDICT**.
- A development waits for that fact and, later, for a good moment: **OMEN**.
- Whether he comes: he has his own reasons, so the story *asks* him: **ANIMUS**, through his decision.
- If he died in the meantime, the role cannot be filled and the development ends another way. Plan for it.
- His entrance: **game engine**.

## 5. "Units should choose the best target."

*Tempting:* ORACLE, because something is evaluated. Or an expression with scores in the project.

- Moment to moment, in a battle, with positions: that is the **game engine's** own AI. Nothing here is persistent.
- If it is a decision of a lasting actor ("which village do we raid?"): goals in **ANIMUS**, which already chooses; the
  best of several is `rank_by` on the action's target.
- If the game has its own formula: a chooser in the **host**. If you want a search with a budget: **ORACLE**.

## 6. "Invoices over 10,000 need two approvals within five days." (not a game)

*Tempting:* a workflow engine.

- Invoice, amount, approvals, and an approval refused if the same person gives both: **EDICT**.
- The five days and what happens after: an obligation in **OMEN**.
- Reminding people and showing the form: the **host**.
- No ANIMUS, unless you *simulate* the approvers.

## 7. "Show a health bar over each villager."

*Tempting:* a health component that counts down.

- Health is a fact: **EDICT**. The bar reads it from events and queries: **game engine**.
- Damage from a hit is a command. The bar changes when the event arrives, not when the sword does.

## 8. "Two mods should agree on what iron is."

*Tempting:* a mapping table from one mod's names to the other's.

- One of them defines it, and the other imports it: **NEXUS** vocabulary through SCRIBE's `imports`. Two different
  definitions of one name are reported as a conflict. A translation table would hide it.

## The questions behind these

1. Would it still be true if nobody were looking? → EDICT.
2. Could somebody be wrong about it? → that somebody has a belief: ANIMUS.
3. Does it wait, or fall due? → OMEN.
4. Is it only about how it looks, sounds or moves? → the game engine.
5. Is there a second name or a second copy? → go back.
