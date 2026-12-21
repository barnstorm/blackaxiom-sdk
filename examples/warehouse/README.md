# The warehouse

## Who notices when the player walks away?

Compare `run:restock` with `run:dock_empty` in [the project](project.json).
Wren tries to help even with an empty dock. Follow `refused`, `unmoved`,
`missed` and `told` in that order. A failed intention leaves the shortage
open long enough for the manager to hear about it. In `run:host_carries`,
check the host outcome and the shelf balance separately.

Next let two organisations compete for that last crate in [Freight](../logistics/README.md).
For a deadline involving witnesses and travel, open [Market](../market/README.md).

> When a customer order leaves a shelf nearly empty, a worker should notice and restock it. If nobody does in time, the
> floor manager has to be told.

| Part | Owner | In [project.json](project.json) |
|---|---|---|
| bays, crates, no more than 10 to a bay, never made or lost | EDICT | `entity_types`, `resources` (`max_per_account`), `checks` |
| picking and carrying, and when they are refused | EDICT | `world_actions` `wh:pick`, `wh:carry` |
| what *short* means | EDICT, once | `rules`: they set `short` and emit `wh:shortage` and `wh:restocked` |
| noticing | ANIMUS | `perception`: a change of `short` becomes a belief |
| wanting it stocked, deciding to carry | ANIMUS | `goals`, `actions`. Nobody tells Wren to go. |
| choosing | ANIMUS | nothing to write |
| "in time", and what follows if not | OMEN | `graphs`: the obligation `wh:restock_due` |
| the order arriving; telling the manager; the walk with the crate | host | a command; `wh:notify_manager`; a claimed actor |

`short` is one word throughout: the world's attribute, Wren's belief, the goal, and the test.

```powershell
scribe run blackaxiom-sdk/examples/warehouse
```

| Run | It shows |
|---|---|
| `scenario:limits` | the world alone refuses too many, and a full shelf |
| `run:restock` | one pick, one carry, the obligation met |
| `run:dock_empty` | the carry is refused, nothing moves, the deadline passes, the manager is told |
| `run:host_carries` | a host takes Wren over and carries the crate; the world and the story come out the same |

Then [host-rust](../../templates/host-rust/src/main.rs) and [host-godot](../../templates/host-godot/README.md) run this
same export, and the second also runs it with a world written in GDScript.
