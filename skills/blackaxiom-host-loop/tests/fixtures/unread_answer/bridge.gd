extends RefCounted
# Sends what the game says to the session, and never looks at the answer.
var _session: BlackAxiomSession
var _cursor := 0


func deliver(events: Array) -> void:
	while _cursor < events.size():
		var e: Dictionary = events[_cursor]
		_cursor += 1
		_session.submit({"type": e.k, "params": e})
