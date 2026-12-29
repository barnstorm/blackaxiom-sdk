# Examples

For scene authoring, [extend a workshop and a quay from Python](placement/README.md).
Inspect the exported drafts directly or reopen both scenes in Blender or Godot.

## Start with the consequence you want to see

From the SDK directory with [SCRIBE installed](../QUICKSTART.md), run the two cases below.
Both contain the same fight. Watch what changes in the captain's beliefs.

~~~sh
scribe run examples/alife run:rumour
scribe run examples/alife run:missed
~~~

Each row is another experiment. Open its project and compare the inputs under `living_runs`.
For example, run `scribe run examples/shelter run:last_bay` to see a refused actor find another place.

| Question | Compare | What to watch |
|---|---|---|
| Can several histories compete for one person’s attention? | [Three roles](roles/README.md) · `run:ordinary`, `run:surge`, `run:resume` | Check what stays open after each choice. |
| Can an episode teach an actor and change its next decision? | [Quality control](experience/README.md) · `run:episode`, `run:two`, `run:direct`, `run:swap` | Change the source of experience and the recipient. Follow the chosen action back into a new development. |
| Can an opponent learn about me without assuming everyone plays like me? | [Draft](draft/README.md) · `run:learns`, `run:stranger`, `run:recovery` | Compare the opening move after three losses, a new opponent and two wins. |
| What can happen offscreen? | [A-Life](alife/README.md) · `run:market`, `run:watch`, `run:embodied` | Jobs have capacity. A captain can issue a bad order. A host can take and release an actor. |
| What changes when the player walks away? | [Market](market/README.md) · `run:watched` and `run:back_on_rounds` | A guard completes the same duty at different levels of detail across a save. |
| Can a plan fail without ending the story? | [Market](market/README.md) · `run:caught` and `run:fled` | A refusal leaves the merchant with a decision when time runs out. |
| How do I connect a navigation system? | [Shelter](shelter/README.md) · `run:unsurveyed`, `run:surveyed`, `run:blocked` | Local evidence changes which distant destination looks useful. |
| Can an actor know too much? | [Senses](senses/README.md) · `run:closed_seven` and `run:closed_eight` | Swap the broken machine behind a wall. Compare the uninformed operator's actions. |
| Who pays when an institution changes priorities? | [Freight](logistics/README.md) · `run:regular` and `run:urgent` | Follow the parcel, the missing stock and the coins. |
| Does a new office holder inherit a grudge? | [Ferry](ferry/README.md) · `run:remembered`, `run:put_right`, `run:inherited` | Separate personal blame from an obligation that survives succession. |
| Who acts when the player takes control? | [Warehouse](warehouse/README.md) · `run:restock` and `run:host_carries` | Compare executor, committed balance and obligation. |

Each project stands alone. Combine the ideas by tracing one shared event through the world,
the observers, their choices and the consequences. Test a missing observer or a failed action
before adding more content. For a game-owned world try [decisions](decisions/README.md).
For a catalogue of possible targets try [discovery](sigil/README.md).

## More starting points

- [SIGIL](sigil/README.md) offers [six different cases](../guides/association-discovery.md). Compare a noisy lookout, a tile draft, private archive notes, a closed quay, a political pledge and a factory waiting for equipment. Run the independent NEXUS reader alone or compare both providers and replay a session.

- [decompositions.md](decompositions.md): requirements taken apart, with the tempting wrong answer for each. Read this
  before your first design.
- [warehouse](warehouse/README.md): one requirement followed all the way to a running host. Start here.
- [market](market/README.md): "we need a quest system and NPC AI for this", and why neither was needed. Witnesses, hearsay,
  the best of several targets, a week's deadline.
- [ferry](ferry/README.md): one favour that one person remembers with gratitude and another with a grudge, years later,
  between people nobody named. Debts, sabotage, an heir, and a story that waits.

- [Shelter and Draft](decisions/README.md) run directly in Rust. Compare distant and local navigation,
  [hear and see a fault](decisions/README.md#senses), play a complete board game and
  [watch a CPU change tactics](decisions/README.md#adaptation).

For further SCRIBE examples in a sibling checkout, see the following projects.

- `blackaxiom-scribe/examples/alife`: the source of [Crossroads](alife/README.md), with recorded measurements for calibration.
- `blackaxiom-scribe/examples/stock`: a ledger with rules, and an incident that follows it. It does not export as it
  stands.

Do not learn the architecture from `blackaxiom-game`, `blackaxiom-settlement` or `blackaxiom-link`: two are scratch work
and one is retired.
