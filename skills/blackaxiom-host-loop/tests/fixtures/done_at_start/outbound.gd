extends RefCounted
var _session: Object
var _game: Object


func read_intents() -> void:
	for intent: Dictionary in _session.host_intents():
		var refused: String = _game.tell(intent.entity, intent.performs, intent.params)
		if refused != "":
			_session.report_outcome(intent.id, false, refused)
		else:
			_session.report_outcome(intent.id, true, "DONE")
