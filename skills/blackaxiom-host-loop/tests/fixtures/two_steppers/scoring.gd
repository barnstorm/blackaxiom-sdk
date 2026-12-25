extends Node
var host: BlackAxiomHost


func judge() -> void:
	var receipt := host.command("shop:count", {})
	if receipt.has("error"):
		push_error(str(receipt))
	host.step()
