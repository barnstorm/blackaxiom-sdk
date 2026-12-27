# The market

## Follow one guard beyond the camera

From the SDK root run `scribe run examples/market run:watched` and then
`scribe run examples/market run:back_on_rounds`. Both raise demand for Bram at tick 2
and reload at tick 5. Only the second lowers it at tick 6. Check `detail` for
`embodied` versus `event_based` with a four-tick decision interval. In both cases
`bram_goes`, `bram_arrests` and `duty_fulfilled` verify travel, one arrest and a settled duty.

Now compare `run:on_screen`. A host claims execution and supplies the outcomes.
Changing detail alone did not give it control. The test uses supplied movement results.
For a physical route see [Shelter](../shelter/README.md).

**Break the plan.** In `run:fled` the target has gone. Follow the refusal to the deadline
and the merchant's response. In `run:unseen` the guard never got the lead.
The same empty stall can have different causes. [A-Life](../alife/README.md) shows
how a witness can become a persistent actor in the first place.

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
| ask the world about the thing a development is about | `market:the_stall`, and `{"role": "market:the_stall"}` in the request of `market:week_passed`; `run:two_stalls` |
| let the story ask and the merchant decide | `market:go_unanswered`, then `goal:close_up` |

Run `scribe validate` to check the action names and declared parameter types. Run the scenario to see which actions the world permits at each tick.

```powershell
scribe run blackaxiom-sdk/examples/market
```
