# The ferry

## What belongs to the office, and what belongs to the person?

Use `run:no_deed` as a control for `run:remembered`. Then compare `run:put_right`
with `run:inherited`. In one case an explanation changes personal blame.
In the other a successor pays a debt without sharing the previous skipper's warmth.
Inspect the heir's action, regard and remaining debt separately in [the project](project.json).

For a council, try replacing its representative while a bargain is outstanding.
Test whether private motives stay with the outgoing person. Compare the [watch](../alife/README.md),
where a leader acts from uncertain information and hears what happened to an order.

> Somebody gives up their berth so that another's medicine can cross. A third person's cargo is left on the quay because of
> it. Years later the one who was helped should still favour them, the one who lost by it should still hold it against them,
> and whoever inherits the ferry should inherit what it owes. This should happen between any people, with or without the
> player.

The content names nobody. [project.json](project.json) declares what a favour is, what it costs, what a skipper wants and
what makes two people friends. Everybody in its living runs is created while the world runs.

| To see how to | Look at |
|---|---|
| let one deed mean two things to two people | the effects of `ferry:stand_aside`, then `perception:helped` and `perception:wronged` |
| let the same wish fall on whoever earned it | the `targets` of `action:honour_debt` and `action:sabotage` |
| make somebody an actor when they come to matter | `promotions` |
| pass on an obligation but not a feeling | `ferry:succeed` |
| take a motive away again | `ferry:put_right` |
| let a story wait for years at no cost | `ferry:old_debt`: one node, waiting on a relationship |

The four parts keep to their own work. The world says what is owed and refuses a berth given twice. Each skipper decides for
themselves. The story waits for a second favour and then asks the game to show a friendship: it arranges no meeting and
chooses for nobody.

The living runs go two years: the deed, with a save and load in the middle; the same years without it; the wrong put right;
and the heir, who owes what the ferry owes and feels none of what its skipper felt.

`validate` gives eleven `ENGINE_REFUSED ... unknown command type` warnings, for scenario steps that name the project's own
actions. They are a known fault of the tool; the run carries the steps out.

```powershell
scribe run blackaxiom-sdk/examples/ferry
```
