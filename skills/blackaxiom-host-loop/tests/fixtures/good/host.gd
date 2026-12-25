class_name BlackAxiomHost
extends Node
# Stands in for the SDK's host.gd, which is used unchanged.

signal action_wanted(intent: Dictionary)
var session: Object


func step() -> void:
	var report = session.step()
	for intent in session.host_intents():
		action_wanted.emit(intent)


func action_shown(intent_id: String, happened: bool = true, code: String = "BLOCKED") -> void:
	if not happened:
		session.report_outcome(intent_id, false, code)
		return
	session.submit({"intent": intent_id})
