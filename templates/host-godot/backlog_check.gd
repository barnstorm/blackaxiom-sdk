extends RefCounted
## The SDK's alife example has five actors. Start with time for only one decision.
const Host = preload("res://host.gd")


static func run(export_dir: String) -> bool:
	var host := Host.new()
	var failures := []
	host.failed.connect(func(error): failures.append(error))
	var ok := host.start(export_dir, "crossroads") and _exercise(host)
	host.free()
	if not ok or not failures.is_empty():
		push_error("Actor backlog check failed. Session errors: %s" % [failures])
		return false
	return true


static func _exercise(host: Host) -> bool:
	host.step(1)
	var waiting := host.actor_backlog()
	print("One decision budget: ", waiting)
	if not waiting.has_all(["oldest_due_decision_tick", "missed_decision_windows",
			"decision_starvation_risk", "deferred_events", "deferred_observations", "oldest_age_ticks"]):
		return false
	if waiting.missed_decision_windows < 1 or not waiting.decision_starvation_risk:
		return false
	if waiting.oldest_due_decision_tick == null or waiting.oldest_due_decision_tick > host.session.tick():
		return false
	# Finishing an action can wake its actor after this tick's decision phase.
	# Distinguish those new wakes from a decision stuck at the original tick.
	var caught_up := waiting
	for i in range(16):
		host.step()
		caught_up = host.actor_backlog()
		if caught_up.missed_decision_windows == 0:
			break
		if caught_up.oldest_due_decision_tick == null or caught_up.oldest_due_decision_tick <= waiting.oldest_due_decision_tick:
			return false
	print("Default decision budget: ", caught_up)
	if caught_up.missed_decision_windows != 0 or caught_up.decision_starvation_risk or caught_up.oldest_due_decision_tick != null:
		return false

	# Bound delivery separately. A burst must be visible until the agency has caught up.
	if host.session.set_agency_queue_depth(2).has("error") or host.session.set_coordinator_limits(8, 2).has("error"):
		return false
	for i in range(6):
		if host.command("core:set_attr", {"entity": "site:north", "key": "wave_%d" % i, "value": i}).has("error"):
			return false
	host.step()
	var queued := host.actor_backlog()
	print("Bounded delivery: ", queued)
	if queued.deferred_events + queued.deferred_observations == 0 or queued.oldest_age_ticks == null:
		return false
	for i in range(35):
		host.step()
		var remaining := host.actor_backlog()
		if remaining.deferred_events == 0 and remaining.deferred_observations == 0:
			print("Delivery recovered: ", remaining)
			return remaining.oldest_age_ticks == null
	return false
