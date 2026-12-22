# When does a return change the next production decision?

An author wants a quality controller who learns from past returns. A customer can return a lot
even while the office is suspended. Should that return affect the controller's next decision?

Run from the SDK root. Each case reloads at tick 7 and offers the same decision at tick 16.

~~~sh
scribe run examples/experience run:two --json
scribe run examples/experience run:refused --json
scribe run examples/experience run:direct --json
scribe run examples/experience run:one --json
~~~

| Case | Input | Completed / failed reviews | Notices | Learned risk | Committed action |
|---|---|---|---|---|---|
| two | Returns at ticks 2 and 9 | 2 / 0 | 2 | 750 | Test |
| refused | Same returns, suspend the office at tick 8 | 1 / 1 | 1 | 500 | Release |
| direct | Two notices supplied directly | 0 / 0 | 2 | 750 | Test |
| one | Only the first return | 1 / 0 | 1 | 500 | Release |

## Trace the handoffs in [project.json](project.json)

1. EDICT commits `quality:return`. OMEN opens a `quality:review` instance per return.
   Its `quality:issue` node requests `quality:notice` for the designated controller.
2. Follow the request through the session. EDICT checks `office:quality.cleared`.
   The OMEN node branches on the result. On refusal there is no notice to learn from.
3. NEXUS carries the committed event. ANIMUS applies `quality:lesson` to the recipient.
   Each notice moves the estimate halfway toward 1000. The world holds the persistent belief.
4. When the lot is ready, testing competes with release at 600. In the second-return run,
   inspect the intent's `basis.goal_beliefs` for `agent.risk`, the notice event ID and the previous
   value 500. The readiness cue appears in `action_beliefs`. Check the resulting world event too.

The two direct notices preserve the decision while skipping the reviews. They cannot establish
which return triggered a review or whether a review failed. Choose the input granularity by
what later consumers must know. The office and recipient are fixed here. These commands are
test inputs, and the example models decisions about lots without simulating manufacturing.

Try changing the learning rate from 500 to 300 in a disposable copy. Two notices then give 510
and release wins. Check that the old estimate and action assertions fail. For a hidden cause
compare [Senses](../senses/README.md). For a later development that depends on the actor's
outcome compare [Market](../market/README.md).
