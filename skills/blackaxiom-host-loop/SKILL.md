---
name: blackaxiom-host-loop
description: Use when writing or changing game code that carries out BlackAxiom actors' decisions, reports how they ended, or tells a session what happened in the game - code that touches host_intents, report_outcome, claim, submit, step, set_action_route or perceive_setup, in GDScript or Rust. Also when the game's names for its things or orders differ from the names in the export, when about to add a table or file that maps actions to game orders, when an actor's action "does nothing" in the game, and before reporting such wiring as done.
---

# BlackAxiom host loop

The code between a game and a BlackAxiom session holds no name of its own. Every thing and every word in it is one
the content declares, the SDK's host runs the loop, and an act is done when the game says it ended.

For which engine does what, use the [`blackaxiom` skill](../../SKILL.md). This one is only the loop. The host's own
rules are in [host integration](../../guides/host-integration.md).

## What the wiring is

Four parts, in this order. Build nothing else.

1. **The SDK's host, unchanged.** Copy the SDK's [`templates/host-godot/host.gd`](../../templates/host-godot/host.gd)
   (Rust: [`templates/host-rust/src/main.rs`](../../templates/host-rust/src/main.rs)). It opens the export, sets the action route, claims, submits the held intent to
   the world and reports from the world's receipt. Open the session through it; if the game already opens a
   `BlackAxiomSession` itself, move that to `host.start`.
2. **One handler for every action.** Connect `action_wanted`. Give the game the intent's own fields and nothing else:

   | The game needs | It is already in the intent |
   |---|---|
   | which thing acts | `entity` (`individual:wren`) |
   | what it does | `performs` (`wh:carry`) |
   | with what | `params` (`{"target": "bay:shelf"}`) |
   | which decision this was | `id` |

   Claim from the export, not by name: every actor in `<world>.actorbindings.json` (`actors`) whose `entity` the game
   has. A new actor in the export is then claimed with no change here.
3. **The game says when it ended.** Keep `thing + word -> intent id` for acts in flight. When the game's own message
   says the act ended, call `host.action_shown(id, happened, code)`. If the game refuses the order, call it at once
   with `false` and the game's reason.
4. **One place steps each session.** `host.step()` on a timer. Nothing else calls `step`.

```gdscript
extends Node
var host: BlackAxiomHost
var shop: Shop
var _running := {}   # "thing word" -> intent id


func _ready() -> void:
	host.action_wanted.connect(_on_action_wanted)
	shop.told.connect(_on_told)


func _on_action_wanted(intent: Dictionary) -> void:
	if intent.performs == null:   # the content gave this action no world action: there is no word to pass
		host.action_shown(intent.id, false, "NO_WORLD_ACTION")
		return
	var key := "%s %s" % [intent.entity, intent.performs]
	if _running.has(key):   # that thing is still doing that word: a second id here would lose the first
		host.action_shown(intent.id, false, "BUSY")
		return
	var refused: String = shop.tell(intent.entity, intent.performs, intent.params)
	if refused != "":
		host.action_shown(intent.id, false, refused.to_upper())   # the actor thinks again
		return
	_running[key] = intent.id


func _on_told(thing: String, word: String, state: String) -> void:
	var key := "%s %s" % [thing, word]
	if _running.has(key):
		var id: String = _running[key]
		_running.erase(key)
		host.action_shown(id, state == "done", state.to_upper())
```

A new action, a new actor or a new parameter in the export needs no change to this file. That is the test of it.

Every act the game takes must end with a message from the game, also when it fails or is taken over. An act with no
end message leaves its actor waiting for good. Add the message in the game; do not add a timer here.

## When the game tells the session what happened

A hit, a collapse, an arrival: the game says it to the session as a command the content declares, through one module
and nowhere else.

1. **The game makes the event in the content's terms.** Its `type` is the world action's id and its `params` are that
   action's declared parameters, with world ids for the things it names. Game-only data (a position, a weight the
   content has no field for) stays on the event beside `params` and is not sent.
2. **The sender changes nothing.** It passes `type` and `params` as they are. The session takes text, whole numbers,
   true or false, lists, and dictionaries with text keys, and refuses a fraction or a vector with an error: where the
   content declares a field for such a value, the game makes it a whole number when it makes the event.
3. **Only declared events are sent.** At start, read the declared actions from the export's `<world>.symbols.json`
   (`symbols` with `kind: "action"`). An event whose `type` is not among them is not sent. Print those types once at
   start: a misspelt name and an event the content has no use for look the same, and a person has to tell them apart.
4. **Every answer is read.** `{error}` means it was not sent; a status of `rejected` or `failed` means the world said
   no. Count the refusals and show the first of each kind. `queued` means taken, not done: the world's own event on
   `world_event` shows that it happened. (`host.gd` does not yet pass on the later receipt of a command. Say so in
   your report if the game needs it; do not edit `host.gd`.)

```gdscript
func send_new() -> void:   # called once, just before host.step()
	while _next < game.events.size():
		var e: Dictionary = game.events[_next]
		_next += 1
		if not _declared.has(e.type):
			continue
		var receipt = host.command(e.type, e.params)
		if receipt.has("error") or receipt.get("status") in ["rejected", "failed"]:
			_refused(e.type, receipt)
```

**Content that does not exist yet.** The game takes the name and fields now, and you ask the designer for exactly
those in your report (`wh:spill` with `target`). Until the content declares them the event is not sent; once it does,
nothing here changes.

## When the game's names differ from the export's

The game calls it `haul` and the export calls it `wh:carry`; the game has `crew_0` and the export has
`individual:wren`. This is the moment the wiring goes wrong. The same thing has two names, and the fix is to make it
one name, in the game:

- **Things.** Each game thing carries its world id. Give it when the thing is made, from the export
  (`<world>.actorbindings.json`: `actors[actor].entity`) or from the level data that made it. The handler looks a thing
  up by that id.
- **A game thing the export does not declare** has no actor yet. Leave it unclaimed and name it in your report, with
  the id the content will have to use for it.
- **Words.** The game's orders are keyed by the world action they stand for. Rename the game's order, or have the
  content's `performs` name the game's word. One of the two changes; no third file joins them.
- **Events the game says** follow the same rule: `picked` with `bay` and `count` becomes `wh:pick` with
  `target: "bay:shelf"` and `quantity`, where the game makes it.
- **The wiring never picks an order.** It passes `performs` as it is, and the game answers: `""`, or its refusal,
  which you report with `action_shown(id, false, reason)`. The actor thinks again and the gap shows in the first run.
- **If new actions must work with no code change,** the game learns its orders from the export: every world action an
  actor action `performs` becomes an order the game takes, in one plain way, in the game's own file. The wiring is
  the same either way. This differs from a default order: the game does the word that was declared, under its own
  name, and never a different order in its place.

Then say so in your report, in these words: which names differed, which side you changed, and which declared words
the game carries out only in the plain way or not at all.

| You are about to write | Write this |
|---|---|
| `orders.json` or a `const` mapping actions to game orders | the game's order keyed by the world action |
| `events.json` mapping game events to world actions, or field renames in the sender | the game's event made with the declared name and fields |
| a name for content that does not exist yet, kept to yourself | the same name in the game and in your report, asked of the designer |
| a default order for an action that is not listed | `performs` passed as it is; the game's answer reported |
| a guess from the intent's shape (has a target, so it is a haul) | `performs` passed as it is; the game's answer reported |
| pairing an actor to a game thing by display name or by building its id | the world id carried by the game thing |
| success for an action with no world command "when the walk ends" | what `host.gd` already does with the receipt |
| `host_intents`, `report_outcome` or `set_action_route` in your own file | `host.gd`, unchanged |

## Check it

```
python -I scripts/check_host_loop.py <game folder> --export <export dist folder>
```

- `--exclude` takes folder or file names to leave out: the game's own checks and tools.
- `--sessions N` if the game opens more than one session.
- If the game fills the world slot itself, that file may name world actions. The check allows it.

It prints `PASS`, `FAIL` or `NOTHING TO CHECK` first, then each fault with its file and line. Fix every fault. Give the
first line of its output in your report, and its last line, which says what it cannot show.

| Rule | It found |
|---|---|
| `action-name` | an actor action's id in game code |
| `second-name` | a game data file that names an actor action |
| `built-id` | an actor's id put together from parts |
| `done-at-start` | success reported in the function that reads the intent |
| `two-steppers` | more places that step a session than the game has sessions |
| `unread-answer` | a `submit` or `command` whose answer nothing reads |
| `own-loop` (warning) | the intent loop written again outside the SDK's host |
