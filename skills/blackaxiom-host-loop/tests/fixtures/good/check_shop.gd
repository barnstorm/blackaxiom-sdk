extends SceneTree
# A headless check of the game. It may name what it expects.
var host: BlackAxiomHost


func _run() -> void:
	var acted := []
	host.action_wanted.connect(func(i): acted.append(i.action))
	host.step()
	assert(acted == ["action:carry"])
