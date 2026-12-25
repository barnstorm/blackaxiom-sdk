extends Node
var host: BlackAxiomHost


func _on_tick_timer() -> void:
	host.step()
