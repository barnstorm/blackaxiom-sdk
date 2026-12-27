class_name BlackAxiomHost
extends Node
## The host over one BlackAxiom session. Put it in your scene, call `start`, call `step` once for each simulation tick,
## and connect its signals to what your game shows.
##
## The host shows, takes input and carries out what it has claimed. It never writes world state: it submits commands,
## and the world's receipt says what happened.

signal world_event(event: Dictionary)   ## something happened in the world: show it
signal action_wanted(intent: Dictionary)   ## a claimed actor acts: animate it, then call `action_shown`
signal task_wanted(request: Dictionary)   ## the narrative asks the host for something: do it, then call `task_done`
signal failed(error: Dictionary)

var session: BlackAxiomSession
var _shown := {}     # intent id -> intent: given to the game to animate
var _at_world := {}  # intent id -> intent: handed to the world, which has not answered yet
var _asked := {}     # request id: given to the game, not answered yet


## Opens a SCRIBE export folder. `own_world`: a Node that fills the world slot (see world.gd), or null for EDICT.
## `chooser`: a Node with `_decide(request) -> int` (see chooser.gd), or null to let the engine choose.
func start(export_dir: String, world_id: String, graphs: Array = [], own_world: Node = null, chooser: Node = null, world_seed: int = 1) -> bool:
	session = BlackAxiomSession.new()
	if not _ok(session.open(export_dir, world_id, world_seed, own_world, graphs)):
		return false
	# The export says whether the actors perceive how things are at the start. Only before the first step.
	var bindings = JSON.parse_string(FileAccess.get_file_as_string(export_dir.path_join(world_id + ".actorbindings.json")))
	if bindings is Dictionary and bindings.get("perceive_setup", false) and not _ok(session.perceive_setup()):
		return false
	# Send each actor's action to the world as the world action its definition names in `performs`.
	if not _ok(session.set_action_route("performs")):
		return false
	return chooser == null or _ok(session.set_host_chooser(chooser))


## Your game carries this actor's actions out itself, from its next decision on.
func claim(actor: String) -> bool:
	return _ok(session.claim(actor, "host:view"))


## A command from the player or the game. The world may refuse it: read the receipt, or wait for the event.
func command(type: String, params: Dictionary) -> Dictionary:
	return session.submit({"type": type, "params": params})


## One simulation tick. Zero uses the session's default work budget.
func step(budget: int = 0) -> void:
	var report = session.step() if budget <= 0 else session.step_tick(int(session.tick()) + 1, budget)
	if not _ok(report):
		return
	for event in report.world_events:
		world_event.emit(event)
	# The world's final answers to what this host submitted. Queued is not done: only these say what happened.
	for receipt in report.get("host_receipts", []):
		if receipt.status in ["completed", "failed", "rejected", "cancelled", "expired"] and _at_world.has(receipt.operation_id):
			_at_world.erase(receipt.operation_id)
			_report(receipt.operation_id, receipt)
	for intent in session.host_intents():
		if not _shown.has(intent.id) and not _at_world.has(intent.id):
			_shown[intent.id] = intent
			action_wanted.emit(intent)
	for request in session.host_requests():
		if not _asked.has(request.request_id):
			_asked[request.request_id] = true
			task_wanted.emit(request)


## Read after stepping when a deadline depends on whether the actors had time to respond.
func actor_backlog() -> Dictionary:
	return session.actor_backlog()


## The animation of a claimed actor's action has ended. `happened` false: it could not be carried out (the way was
## blocked), nothing is sent to the world, and the actor thinks again.
func action_shown(intent_id: String, happened: bool = true, code: String = "BLOCKED") -> void:
	var intent: Dictionary = _shown[intent_id]
	_shown.erase(intent_id)
	if not happened:
		_ok(session.report_outcome(intent_id, false, code))
		return
	var receipt = session.submit({"intent": intent_id, "executor": intent.executor, "epoch": intent.epoch})
	if not _ok(receipt):
		return
	if receipt.status in ["completed", "failed", "rejected"]:
		_report(intent_id, receipt)
	else:
		_at_world[intent_id] = intent


func task_done(request_id: String, ok: bool = true, code: String = "OK") -> void:
	_asked.erase(request_id)
	_ok(session.report_outcome(request_id, ok, code))


func _report(intent_id: String, receipt: Dictionary) -> void:
	var ok: bool = receipt.status == "completed"
	_ok(session.report_outcome(intent_id, ok, "OK" if ok else str(receipt.get("code", "WORLD_REFUSED"))))


func _ok(answer: Variant) -> bool:
	if answer is Dictionary and answer.has("error"):
		push_error("BlackAxiom: %s: %s" % [answer.error, answer.get("message", "")])
		failed.emit(answer)
		return false
	return true
