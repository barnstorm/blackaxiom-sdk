extends RefCounted
# A second place that advances the same session.

var session: Object


func resolve(facts: Dictionary) -> void:
	session.submit({"type": "shop:count", "params": facts})
	var report: Dictionary = session.step()
