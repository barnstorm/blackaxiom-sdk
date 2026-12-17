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

`validate` gives nine `ENGINE_REFUSED ... unknown command type` warnings, for scenario steps that name the project's own
actions. They are a known fault of the tool; the run carries the steps out.

```powershell
scribe run blackaxiom-sdk/examples/market
```
