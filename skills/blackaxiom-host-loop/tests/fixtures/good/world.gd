extends Node
# The game fills the world slot. Its rules are its own code, so it tells world actions apart.


func _apply(action: String, params: Dictionary, actor: String) -> Dictionary:
	match action:
		"shop:carry":
			return {"status": "completed"}
	return {"status": "rejected", "code": "INVALID_SCHEMA"}


# The game makes its own things and names them. That is its business.
func spawn(n: int) -> String:
	return "worker:%d" % n
