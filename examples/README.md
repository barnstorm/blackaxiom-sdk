# Examples

- [decompositions.md](decompositions.md): requirements taken apart, with the tempting wrong answer for each. Read this
  before your first design.
- [warehouse](warehouse/README.md): one requirement followed all the way to a running host. Start here.

Then take the one that asks your question. Each gives a command, one thing to change, the difference to expect, and the
check that fails if it does not happen.

| Your question | Example | What runs | A plain game function is enough when |
|---|---|---|---|
| Why do two actors in one place choose differently? | [shelter](shelter/README.md): cover against distance, and the last free bay | EDICT and ANIMUS, declared. A step stands in for the game's navigation result. | everybody should do the same |
| What may an actor know? | [senses](senses/README.md): a sound behind a wall, a bid without the hand | EDICT and ANIMUS, declared | nothing is hidden |
| How does a computer player weigh its moves, and learn from its losses? | [draft](draft/README.md): win, score or deny, and a memory of who beat you | EDICT and ANIMUS, declared. No story, no ORACLE. | the best move is always the same rule |
| How does one deed follow people for years? | [ferry](ferry/README.md): debts, a grudge, a correction, an heir, and a story that waits | all three engines, declared | the people are few and fixed |
| Who gets the last one, and what does the other one do? | [logistics](logistics/README.md): one parcel, two depots with different reasons, no characters, and a host that runs the export without SCRIBE | EDICT and ANIMUS, declared | everybody reacts to a shortage in the same way |
| Is this a quest, or somebody's own choice? | [market](market/README.md): witnesses, hearsay, the best of several targets, a deadline | all three engines, declared | nobody but the player acts |
| Our game has its own world. Can we use only the actors? | [decisions](decisions/README.md) for a CPU turn or a navigation survey | ANIMUS alone, in Rust | you can let EDICT hold the world |

In the repositories, for features this SDK only names:

- `blackaxiom-scribe/examples/alife`: places, offers of work, witnesses, rumours, orders from a leader, fading beliefs,
  promotion of bystanders, a host that claims an actor, calibration.
- `blackaxiom-scribe/examples/stock`: a ledger with rules, and an incident that follows it. It does not export as it
  stands.

Do not learn the architecture from `blackaxiom-game`, `blackaxiom-settlement` or `blackaxiom-link`: two are scratch work
and one is retired.
