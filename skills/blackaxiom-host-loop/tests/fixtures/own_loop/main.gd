extends Node
var session: BlackAxiomSession
var shop: Node
var _working := {}
var _at_world := {}


func _on_tick() -> void:
	var report = session.step()
	for receipt in report.get("host_receipts", []):
		if _at_world.has(receipt.operation_id):
			_settle(receipt.operation_id, receipt)
	for intent in session.host_intents():
		if _working.has(intent.entity):
			continue
		var refusal: String = shop.tell(intent.entity, intent.performs, intent.params)
		if refusal == "":
			_working[intent.entity] = intent
		elif refusal != "busy":
			session.report_outcome(intent.id, false, refusal)


func _on_told(thing: String, word: String, state: String) -> void:
	var intent: Dictionary = _working[thing]
	_working.erase(thing)
	if state != "done":
		session.report_outcome(intent.id, false, "BLOCKED")
		return
	_at_world[intent.id] = true
	_settle(intent.id, session.submit({"intent": intent.id, "executor": intent.executor, "epoch": intent.epoch}))


func _settle(intent_id: String, receipt: Dictionary) -> void:
	if receipt.status == "queued":
		return
	_at_world.erase(intent_id)
	var ok: bool = receipt.status == "completed"
	session.report_outcome(intent_id, ok, "OK" if ok else "WORLD_REFUSED")
