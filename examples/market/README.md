# The market

> When someone steals from a market stall, the people who are there see it and remember who did it. People who weren't there
> don't know, unless somebody tells them. If a guard finds out, the guard should go and arrest the thief, choosing the best
> target if there are several. If nobody has been arrested within a week, the merchant loses patience and closes the stall.
> We need a quest system and NPC AI for this.

Neither was written. [decomposition.md](decomposition.md) is what the [template](../../templates/decomposition.md) looks like
filled in, with the assumptions put back to the designer; [project.json](project.json) is all the rest.

| To see how to | Look at |
|---|---|
| limit who knows | `market:steal` (`witnessed`), `witnessed_events`, `perception` |
| pass news on | the facts `market:steal` asserts, `action:tell`, `perception:told` |
| go somewhere, then act | `action:go`, and `agent.location` in `action:arrest` |
| take the best of several | `rank_by` in `action:arrest` |
| start one development for each event | `activation_triggers` in `market:theft_followup` |
| let the story ask and the merchant decide | `market:go_unanswered`, then `goal:close_up` |

```powershell
scribe run blackaxiom-sdk/examples/market
```

## Whose decision was it?

The deadline in this project is an authored opportunity. OMEN requests `market:go_unanswered`.
The world decides whether it can happen. The merchant can then pursue `goal:close_up`.
A story request grants no right to close someone else's stall.

For a response that starts with the actor's memory instead, run
`scribe run blackaxiom-sdk/examples/ferry run:torn` and compare `run:cleared`.
The same skipper can retaliate or repay. The [ferry experiment](../ferry/README.md)
changes the priority of the grievance while keeping the debt and actors fixed.
