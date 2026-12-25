extends RefCounted
# A hand-written return path.

var _session: Object
var _game: Object
var _actors := {}


func bind(worker_id: int) -> void:
	_session.claim("agent:worker_%d" % worker_id, "game")
	_actors[worker_id] = "agent:worker_%d" % worker_id


func step() -> void:
	var report: Dictionary = _session.step()
	for intent: Dictionary in _session.host_intents():
		var action: String = str(intent.get("action", ""))
		match action:
			"action:carry":
				_game.workers[0].job = "carrying"
				_session.report_outcome(intent.id, true, "CARRYING")
			_:
				_session.report_outcome(intent.id, false, "UNKNOWN")
