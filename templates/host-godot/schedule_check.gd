extends SceneTree
## Headless check that a Godot game can set a part's interval and wake policy, visit every tick up to a target,
## name the clock owner, wake a part and give a command for a later tick.
##   godot --headless --path . -s res://schedule_check.gd -- <export folder>

var _bad := 0


func _check(ok: bool, what: String) -> void:
	print("  ok   " if ok else "  FAIL ", what)
	_bad += 0 if ok else 1


func _open(dir: String) -> BlackAxiomSession:
	var s := BlackAxiomSession.new()
	var r = s.open(dir, "warehouse", 1, null, ["wh:shortage_followup"])
	_check(not (r is Dictionary and r.has("error")), "opens")
	s.set_action_route("performs")
	return s


func _init() -> void:
	var dir: String = OS.get_cmdline_user_args()[0]
	var s := _open(dir)
	for m in ["set_schedule", "schedules", "set_wake_policy", "wake_policy", "wake", "advance_to", "set_clock_owner", "submit_at",
			"clock_owner", "step_tick_as", "due_commands", "suspend_part", "resume_part", "suspended_parts", "limits", "set_limits",
			"coordinator_limits", "set_coordinator_limits", "set_agency_queue_depth", "set_observation_demand"]:
		_check(s.has_method(m), "the session has %s" % m)
	if _bad > 0:
		print("FAIL")
		quit(1)
		return

	var policy = s.set_retention_policy({"agency_receipts": 0})
	_check(policy.get("agency_receipts") == 0, "retire actor receipts after delivery")

	# An interval: the agency takes part every third tick, the world in every tick.
	var set = s.set_schedule("agency", 3, 0)
	_check(set == {"every_n_ticks": 3, "offset": 0}, "set_schedule answers with the interval: %s" % [set])
	_check(s.schedules() == {"agency": {"every_n_ticks": 3, "offset": 0}}, "schedules reads it back")
	_check(s.set_schedule("world", 3, 0).has("error"), "the world has no interval of its own")
	_check(s.set_schedule("agency", 0, 0).has("error"), "an interval of no ticks is refused")
	var ran := []
	for i in 6:
		var report = s.step()
		if report.ran.agency.ran:
			ran.append(int(report.tick))
	_check(ran == [3, 6], "the agency ran on ticks 3 and 6 of 2 to 7: %s" % [ran])
	_check(s.tick() == 7, "the world advanced with every tick")

	# The story has an interval of its own, counted from its offset.
	_check(s.set_schedule("narrative", 4, 1) == {"every_n_ticks": 4, "offset": 1}, "the narrative takes an interval and an offset")
	var told := []
	for report in s.advance_to(int(s.tick()) + 8, 64):
		if report.ran.narrative.ran:
			told.append(int(report.tick))
	_check(told == [9, 13], "the narrative ran on ticks 9 and 13 of 8 to 15, four apart and one off: %s" % [told])
	_check(s.set_schedule("narrative", 1, 0).has("every_n_ticks"), "and back to every tick")

	# advance_to visits every tick and gives one report each.
	var reports = s.advance_to(18, 64)
	_check(reports is Array and reports.size() == 3 and int(reports[2].tick) == 18, "advance_to(18) from 15 gives three reports, the last at 18")
	_check(s.advance_to(18, 64) == [], "advance_to a tick already reached does nothing")

	# A wake policy: never due on its interval, the agency is woken by the shortage and the hand carries.
	_check(s.set_schedule("agency", 1000, 999).has("every_n_ticks"), "an interval that will not come due in this check")
	_check(s.set_wake_policy("agency", ["wh:shortage"]) == {"agency": ["wh:shortage"]}, "set_wake_policy answers with the policy")
	_check(s.wake_policy() == {"agency": ["wh:shortage"]}, "wake_policy reads it back")
	_check(s.set_wake_policy("world", ["wh:shortage"]).has("error"), "the world has no wake policy")
	var at := int(s.tick()) + 2
	var receipt = s.submit_at(at, {"type": "wh:pick", "params": {"target": "bay:shelf", "quantity": 3}})
	_check(not receipt.has("error"), "submit_at takes a command for a later tick: %s" % [receipt])
	var due = s.due_commands()
	_check(due.size() == 1 and int(due[0].tick) == at and due[0].command.type == "wh:pick", "due_commands lists it until its tick")
	var woken := []
	var types := []
	for report in s.advance_to(at + 6, 64):
		for e in report.world_events:
			types.append("%s@%d" % [e.type, int(report.tick)])
		if report.ran.agency.ran:
			woken.append([int(report.tick), report.ran.agency.woken_by])
	_check(types.has("wh:shortage@%d" % at), "the command took effect in the tick it was given for: %s" % [types])
	_check(woken.size() >= 1 and woken[0][0] == at + 1 and woken[0][1].size() == 1, "the shortage woke the agency in the next tick, and the report names it: %s" % [woken])
	_check(types.has("wh:carry@%d" % (at + 1)), "the woken hand carried in that tick")

	var restored := BlackAxiomSession.new()
	var loaded = restored.load(dir, "warehouse", s.save(), null, false)
	_check(not loaded.has("error") and restored.retention_policy().get("agency_receipts") == 0,
			"restore the receipt policy after the actor carried")
	_check(restored.state_hashes() == s.state_hashes(), "restore the same world after receipt retirement")

	# The host's own wake, and clearing a policy.
	_check(s.set_wake_policy("agency", []) == {}, "no types, no policy")
	var w = s.wake("agency", "the player looked")
	_check(w == {"part": "agency", "reason": "the player looked"}, "wake answers with the part and the reason")
	var next = s.step()
	_check(next.ran.agency.ran and next.ran.agency.woken_by == ["the player looked"], "and the part takes part in the next tick: %s" % [next.ran.agency])
	_check(not s.step().ran.agency.ran, "once")

	# The clock owner is named; the session's own step still ticks.
	_check(s.set_clock_owner("game:clock") == {"clock_owner": "game:clock"}, "set_clock_owner answers with the owner")
	_check(s.set_clock_owner("").has("error"), "an empty owner is refused")
	_check(s.clock_owner() == "game:clock", "clock_owner reads it back")
	var before := int(s.tick())
	s.step()
	_check(int(s.tick()) == before + 1, "step ticks in the owner's name")
	var stray = s.step_tick_as("game:someone_else", before + 2, 64)
	_check(stray.has("error") and stray.error == "NOT_AUTHORISED" and int(s.tick()) == before + 1, "a tick called for in another name is refused, and nothing moves: %s" % [stray.get("error")])
	_check(not s.step_tick_as("game:clock", before + 2, 64).has("error") and int(s.tick()) == before + 2, "and in the owner's name it is taken")
	_check(s.due_commands() == [], "nothing is left waiting")

	# Limits: how much may wait, and how much the actors perceive in one tick.
	_check(s.limits().keys() == ["max_due_commands", "max_host_commands", "max_retained_outcomes"], "limits names the three session limits")
	_check(s.set_limits({"max_due_commands": 8, "max_host_commands": 8, "max_retained_outcomes": 8}) == s.limits() and s.limits().max_due_commands == 8, "set_limits sets them")
	_check(s.set_limits({"max_due_commands": 0, "max_host_commands": 8, "max_retained_outcomes": 8}).has("error"), "a limit of nothing is refused")
	_check(not s.set_coordinator_limits(16, 32).has("error") and s.coordinator_limits() == {"max_in_flight": 16, "max_queue_depth": 32}, "the coordinator's limits are set and read back")
	_check(not s.set_agency_queue_depth(64).has("error") and s.set_agency_queue_depth(0).has("error"), "the actors' perception is bounded for a tick, and not to nothing")
	_check(s.set_observation_demand("agent:wren", 500) == {"actor": "agent:wren", "demand": 500}, "the game says how closely an actor is watched")
	_check(s.set_observation_demand("agent:nobody", 500).has("error"), "and not for an actor there is none of")

	# A held part: the actors are asked nothing while the world goes on, and catch up when let back.
	var h := _open(dir)
	_check(not h.suspend_part("agency").has("error") and h.suspended_parts() == ["agency"], "the game holds the actors out of the ticks")
	h.submit_at(3, {"type": "wh:pick", "params": {"target": "bay:shelf", "quantity": 3}})
	var asked := 0
	var seen := []
	for report in h.advance_to(7, 64):
		asked += 1 if report.ran.agency.ran else 0
		for e in report.world_events:
			seen.append(e.type)
	_check(asked == 0 and seen.has("wh:shortage") and not seen.has("wh:carry") and int(h.tick()) == 7, "held, they are asked nothing; the shelf runs short and stays short")
	_check(not h.resume_part("agency").has("error") and h.suspended_parts() == [], "the game lets them back")
	var back = h.step()
	var after := []
	for e in back.world_events:
		after.append(e.type)
	_check(back.ran.agency.ran and after.has("wh:carry"), "and at the next tick the hand learns of the shortage and carries: %s" % [after])
	# The budget of a tick: how much one tick may do. Below 1 is "none named" and means the session's own default,
	# so a game that passes 0 gets the same ticks as one that calls step().
	var none := _open(dir)
	var named := _open(dir)
	for b in [none, named]:
		b.submit({"type": "wh:pick", "params": {"target": "bay:shelf", "quantity": 3}})
	var with_none = none.advance_to(4, 0)
	var with_named = named.advance_to(4, 1000)
	var shown_none := []
	var shown_named := []
	for report in with_none:
		shown_none.append(report.ran.agency.shown.size())
	for report in with_named:
		shown_named.append(report.ran.agency.shown.size())
	_check(shown_named.max() > 1, "a tick shows the actors every event it committed: %s" % [shown_named])
	_check(shown_none == shown_named, "a budget of 0 is the default, not a budget of one: %s against %s" % [shown_none, shown_named])
	_check(none.step_tick(5, 0).ran.agency.shown == named.step_tick(5, 1000).ran.agency.shown, "and so for step_tick")
	_check(none.step_tick_as(none.clock_owner() if none.clock_owner() != null else "", 6, -3).has("tick"), "and for step_tick_as")
	print("PASS" if _bad == 0 else "FAIL")
	quit(0 if _bad == 0 else 1)
