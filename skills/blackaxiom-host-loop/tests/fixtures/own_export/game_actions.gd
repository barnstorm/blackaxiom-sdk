extends Node
# Carries out what a claimed actor decided, through the game's own controls.

var host: BlackAxiomHost
var game: Node
var _running := {}   # "thing word" -> intent id


func _ready() -> void:
	host.action_wanted.connect(_on_action_wanted)
	game.told.connect(_on_told)


func _on_action_wanted(intent: Dictionary) -> void:
	var word: String = intent.performs
	var thing: String = intent.entity
	var at: String = str(intent.params.get("to", ""))
	var refused: String = game.tell(thing, word, at)
	if refused != "":
		host.action_shown(intent.id, false, refused)
		return
	_running["%s %s" % [thing, word]] = intent.id


func _on_told(thing: String, word: String, state: String) -> void:
	var key := "%s %s" % [thing, word]
	if state == "started" or not _running.has(key):
		return
	var id: String = _running[key]
	_running.erase(key)
	host.action_shown(id, state == "done", state.to_upper())


func _on_tick_timer() -> void:
	host.step()
