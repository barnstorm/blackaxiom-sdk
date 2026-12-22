# One person, three concurrent developments

Rowan is a father, a husband and an engineer. He promised to collect his child,
arranged to meet his spouse at the ferry and accepted a shift at the floodgate.
At the same water level a different personal history can make different things matter.
There is one actor, one roster entry and one opportunity to act at a time.

From the SDK root run `scribe run examples/roles`. For a trace use
`scribe run examples/roles run:resume --json`. Edit [project.json](project.json).

| Run | What changes | What the actor did | What remained open |
|---|---|---|---|
| ordinary | Three commitments, flood warning, time for one action | Collected his child | Meeting and shift |
| surge | Only the gauge reading changes | Checked the gate | Pickup and meeting |
| covered | No pickup promise, ordinary warning | Called his spouse | Shift |
| quiet | No warning | None of the three | All three |
| unbound | Same warning without prior commitments | None of the three | None |
| resume | As in surge with two more opportunities after reload | Checked the gate, collected his child, called his spouse | None |

## Where each part lives

1. Three prior events open separate OMEN instances. The father, husband and engineer roles
   each bind the same `individual:rowan` through the event's `target`. Each graph contains
   a single arc. An instance tracks the relevant history even while another concern wins.
2. One `river:warning` about Rowan satisfies all three waiting conditions. Each active instance
   requests a different reminder. EDICT can commit or refuse it. Follow the resulting
   `river:pickup_due`, `river:meeting_due` and `river:gate_due` events through NEXUS.
3. ANIMUS perception makes the corresponding concerns available to `agent:rowan`.
   When time is available, three eligible goals compete at 800, 600 and 400.
   A separate gauge observation contributes 600 to the engineer's goal.
   Look for `agent.danger` in the winning intent's `basis.goal_beliefs`.
   Try changing the gauge contribution to 300. Predict which goal wins before running.
4. EDICT commits the selected action. The matching instance observes it and closes.
   The other instances remain open. Inspect `narrative` and the actor's pending beliefs
   separately. In `run:resume` the reload at tick 14 precedes new opportunities at 17 and 24.
   No input names the action to take.

## Limits of the demonstration

The reminders are authored signals carried as world events for a fixed recipient.
They demonstrate a route for making a concern salient. They are visible to privileged
inspection and do not establish confidentiality. A private thought need not be published.
An actor can interpret the warning from existing beliefs alone. Use OMEN when a history
needs its own activation, continuity or resolution. A private observation needs a permitted
route before an external development can react to it.

The priorities are illustrative content. The test measures one choice per opportunity,
with no movement, simultaneous execution, personality model or inference of family relationships.
Binding a person to a role supplies a reference. The declared conditions, observations and
goals give it meaning. The request parameters name Rowan explicitly. This example tests
overlap for one person, leaving arbitrary recipient substitution outside the claim.
