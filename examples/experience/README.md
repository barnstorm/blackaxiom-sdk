# When does a return change the next production decision?

An author wants a quality controller who learns from past returns. A customer can return a lot
even while the office is suspended. Should that return affect the controller's next decision?

Hold the opportunity at tick 16 fixed and vary the path to it. Each case reloads at tick 7.
The world must confirm actions. A controller decides what to try. A development can make
evidence available to the controller and a committed choice can begin another development.

Run from the SDK root.

~~~sh
scribe run examples/experience run:episode --json
scribe run examples/experience run:two --json
scribe run examples/experience run:refused --json
scribe run examples/experience run:direct --json
scribe run examples/experience run:one --json
~~~

| Case | Input | Completed / failed reviews | Notices | Learned risk | Committed action |
|---|---|---|---|---|---|
| episode | Report and confirmation establish the first return. A second return arrives at tick 9. | 2 / 0 | 2 | 750 | Test |
| incomplete | Same inputs except confirmation. The complaint stays open. | 1 / 0 | 1 | 500 | Release |
| batch | Two distinct returns at tick 2 | 2 / 0 | 2 | 750 | Test |
| two | Returns at ticks 2 and 9 | 2 / 0 | 2 | 750 | Test |
| refused | Same returns, suspend the office at tick 8 | 1 / 1 | 1 | 500 | Release |
| direct | Two notices supplied directly | 0 / 0 | 2 | 750 | Test |
| one | Only the first return | 1 / 0 | 1 | 500 | Release |

## Trace the handoffs in [project.json](project.json)

1. In `episode`, a report at tick 2 opens a complaint. Confirmation at tick 4 makes
   OMEN request a verified return, committed at 5. In `two` the run starts from that
   verified outcome instead. In `direct` the run supplies just the notices.
2. EDICT commits `quality:return`. OMEN opens a `quality:review` instance per return.
   Its `quality:issue` node requests `quality:notice` for the designated controller.
3. Follow the request through the session. EDICT checks `office:quality.cleared`.
   The OMEN node branches on the result. On refusal there is no notice to learn from.
4. NEXUS carries the committed event. ANIMUS applies `quality:lesson` to the recipient.
   Each notice moves the estimate halfway toward 1000. The world holds the persistent belief.
5. When the lot is ready, testing competes with release at 600. In the second-return run,
   inspect the intent's `basis.goal_beliefs` for `agent.risk`, the notice event ID and the previous
   value 500. The readiness cue appears in `action_beliefs`. Check the resulting world event too.

6. The committed test opens a separate follow-up. OMEN records `quality:sample` with
   outcome `started`. A release leaves no sampling occurrence. Check this in `refused`
   where both returns exist, yet the second notice could not be issued.

A decision can survive compression while its explanation changes. Direct notices tell
us nothing about an office refusal or an unresolved complaint. This example assumes
one outstanding complaint and a fixed recipient for the review. For overlapping cases,
try [a development per thing](../../guides/narrative-developments.md#one-development-or-one-for-each-thing)
and check that only the intended case closes.
`batch` exercises two new operations. Replaying a single ID is a different test.

## One event, different decisions

~~~sh
scribe run examples/experience run:shared --json
scribe run examples/experience run:swap --json
~~~

Two controllers share an archetype and manage separate lots. Both receive the same
`quality:shift` event through visible delivery. Compare the event IDs in each intent's
`basis.action_beliefs`. At tick 17 only the controller with two prior notices chooses
testing. Swap the earlier recipient and the decisions reverse. The uninformed controller
has no risk estimate. Recipient targeting governs learning here. It does not prove
confidentiality of the source events.

When adapting this pattern, name the incoming evidence, the owner's refusal condition
and the downstream event a different participant could observe. If only the decision
matters, the direct input may suffice. If another process needs the earlier history,
preserve the corresponding records. See the [contract index](../../specs/README.md).

Try changing the learning rate from 500 to 300 in a disposable copy. Two notices then give 510
and release wins. Check that the old estimate and action assertions fail. For a hidden cause
compare [Senses](../senses/README.md). For a later development that depends on the actor's
outcome compare [Market](../market/README.md).
