# From the author's words to one testable consequence

Copy this sheet outside the SDK. Replace every prompt. Use short answers and keep unknowns explicit.

## What must be possible?

> The author's original sentence

- What is the smallest outcome the author could observe?
- What may vary without rewriting the rule?
- Which code, content, clock, world, movement or decision providers already exist?
- What assumptions change the result? State the ones you made.

## Who owns each part?

| Question | Answer in the author's vocabulary | Owner and declaration, existing code, or omitted |
|---|---|---|
| What is true before the change? Who may commit or reject it? | | World provider |
| What event or observation reaches whom? Who cannot tell? | | Provider visibility and perception |
| Who has a choice? Which two legal actions compete, and why? | | Actor or game's decision function |
| Who executes the selected action? What confirms it? | | World or host executor |
| What can develop later? Can the actor decline? | | World rule, conditional development, or omitted |
| What survives a save, a retry, or a change of holder? | | Name the owner of each durable record |

Use one name for each fact, actor, action and event. List the name, kind, value type, writer and allowed readers.
Give changing participants a role. Do not encode their future choices in a sequence of test commands.

## How could we prove the idea wrong?

| Test | External input or single change | Expected observation and assertion ID | Actual result |
|---|---|---|---|
| Baseline | | | |
| Same setup with one cause removed or priority changed | | | |
| If private, same evidence with a different hidden truth | | | |
| If scarce, repeat after commitment and check refusal plus conservation | | | |

Choose the applicable rows. Predict outcomes before running. Change one assertion in a disposable copy to check that the test fails for that reason. Restore the original. If the outcome is a choice, also check the evidence or intent behind it.

## Handoff

- Give the commands that validated, ran and exported this source and the path to the output.
- Point to one field to edit and explain which assertion should now fail.
- Separate what the authored data does, what the game supplies, and anything untested or illustrative.
- Name the next unresolved decision. Add another consequence only after the first one works.
