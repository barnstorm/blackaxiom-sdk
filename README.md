# BlackAxiom SDK

[Release notes and upgrade steps](RELEASE-NOTES.md) · [Pinned repositories](RELEASE-MANIFEST.json)

Build a world that keeps moving when the player leaves. Give places work to offer,
people reasons to compete for it, and institutions decisions of their own. Let a witness
carry news across town. What happens next can depend on who heard it in time.

**How can the parts work together?** Follow [one complaint through two reviews and a decision](examples/experience/README.md).
See the [offline specifications and addenda](specs/README.md) for the requirements at each handoff.

**Try one change.** In [A-Life at a crossroads](examples/alife/README.md), Dee walks
away a tick before a fight. The fight still happens. The captain never hears about it.
Then [follow a guard](examples/market/README.md) through travel, arrest, refusal and
a deadline, even as the simulation changes detail.

| What do you want to build? | Start with a working example |
|---|---|
| An opponent that learns your tactics and eases off after winning | [Adaptive tile drafting](examples/draft/README.md) |
| A busy town with limited work and a watch that can be wrong | [Offers, promotions, collectives and handoff](examples/alife/README.md) |
| Travellers who choose shelter and change plans when a bay fills | [Travel costs and local approaches](examples/shelter/README.md) |
| A factory where hearing a fault and seeing it lead to different actions | [Occlusion and hidden causes](examples/senses/README.md) |
| A supply network that responds to scarcity without a player | [A hub, two depots and a mill](examples/logistics/README.md) |
| A feud that ends differently when the truth comes out | [Private memories, succession and debt](examples/ferry/README.md) |
| A story that develops when a worker fails | [A shortage with a deadline](examples/warehouse/README.md) |

[Choose an experiment](examples/README.md) · [Run the SDK](QUICKSTART.md) · [Guide a coding agent](SKILL.md)

Start with the [quickstart](QUICKSTART.md), [agent skill](SKILL.md) or [example index](examples/README.md). Check out sibling repositories at the [recorded pins](RELEASE-MANIFEST.json) with the [installer](installation/README.md).

## Already have a world?

Keep the parts your game handles. [The standalone decision examples](examples/decisions/README.md)
let a courier compare approaches and a board opponent adapt across matches.
[The host guide](guides/host-integration.md) shows where to supply observations,
execute actions and return outcomes.

## What can the host discover?

Try [six examples](guides/association-discovery.md). A ring behind a shutter can have two sources. A player can take the last available tile, a party can withhold its pledge and a mill can wait for equipment. Compare the same queries through the independent reader and SIGIL. For a complete session, close the quay and replay the host's earlier answers.

| Goal | Start here |
|---|---|
| Run the examples with public dependencies | [NEXUS-only client](examples/sigil/nexus-only/README.md) |
| Compare both readers with the SIGIL repository present | [SIGIL examples](examples/sigil/README.md) |
| Build a catalog in SCRIBE | [Lookout walkthrough](guides/association-discovery.md#author-an-observation-catalog) |
| Place or audit objects indoors and outdoors in a game engine or modeling tool | [Placement skill](skills/blackaxiom-placement/SKILL.md) and [algorithm design](skills/blackaxiom-placement/references/placement-design.md) |
| Extend an authored workshop or quay from Python | [Run the same placement in Blender and Godot](examples/placement/README.md) |
| Review the integration | [Qualification summary](installation/sigil/README.md) |
