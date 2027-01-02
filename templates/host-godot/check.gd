extends SceneTree
## Headless proof of the template on the warehouse example, twice: with EDICT as the world, and with world.gd.
##   godot --headless --path . -s res://check.gd -- <export folder>

var _bad := 0


func _check(ok: bool, what: String) -> void:
	print("  ok   " if ok else "  FAIL ", what)
	_bad += 0 if ok else 1


func _run(dir: String, own_world: Node) -> void:
	var host := BlackAxiomHost.new()
	var seen := []
	var when := {}
	var acted := []
	host.world_event.connect(func(e):
		seen.append(e.type)
		if e.type in ["wh:shortage", "wh:restocked"]:
			when[e.type] = e.tick)
	host.action_wanted.connect(func(i): acted.append(i.action); host.action_shown(i.id))
	host.task_wanted.connect(func(r): host.task_done(r.request_id))
	var chooser = load("res://chooser.gd").new()
	_check(host.start(dir, "warehouse", ["wh:shortage_followup"], own_world, chooser), "opens")
	_check(host.claim("agent:wren"), "the host claims the actor")
	host.step()
	host.command("wh:pick", {"target": "bay:shelf", "quantity": 3})
	for i in 7:
		host.step()
	_check(acted == ["action:carry"], "the actor decided to carry, once, and the host showed it")
	_check(seen.count("wh:shortage") == 1 and seen.count("wh:carry") == 1 and seen.count("wh:restocked") == 1, "short, carried, restocked")
	var short = host.session.query({"kind": "entity_attr", "entity_id": "bay:shelf", "key": "short"})
	_check(short.items[0].value == false, "the world says the shelf is not short")
	var obligation: Dictionary = host.session.provider_query("narrative", {"kind": "state"}).items[0].instances["instance:1"].obligations[0]
	_check(obligation.status == "fulfilled" and obligation.disposition == "restocked", "the obligation was met")
	_check(when == {"wh:shortage": 3, "wh:restocked": 5}, "each change came at its tick: %s" % when)

	# A save restores into a fresh session. A host's own world is restored from what it exported.
	var saved = host.session.save()
	_check(saved.get("unsaved", []).is_empty(), "every slot saves")
	var again := BlackAxiomSession.new()
	var fresh = null if own_world == null else load("res://world.gd").new()
	var loaded = again.load(dir, "warehouse", saved, fresh, false)
	_check(not loaded.has("error") and again.state_hashes() == host.session.state_hashes(), "and loads to the same state %s" % loaded.get("message", ""))
	# Release the sessions before freeing their borrowed adapters.
	again = null
	if fresh != null:
		fresh.free()
	host.free()
	chooser.free()


func _settlement(dir: String) -> void:
	var host := BlackAxiomHost.new()
	_check(host.start(dir, "warehouse"), "opens accounts fixture")
	var payment := {"commitment": "commitment:delivery", "from_account": "account:wren", "to_account": "account:porter"}
	var commands := [
		["core:create_individual", {"id": "individual:porter", "display_name": "Porter", "place": "place:floor"}],
		["core:create_account", {"id": "account:wren", "owner": "individual:wren"}],
		["core:create_account", {"id": "account:porter", "owner": "individual:porter"}],
		["core:produce", {"account": "account:wren", "resource": "wh:crate", "quantity": 4}],
		["core:create_commitment", {"id": payment.commitment, "debtor": "individual:wren", "creditor": "individual:porter",
			"resource": "wh:crate", "quantity": 4, "reservations": [{"account": "account:wren", "resource": "wh:crate", "quantity": 4}]}],
		["core:transition_commitment", {"commitment": payment.commitment, "to": "accepted"}],
		["core:settle_commitment", payment],
	]
	for command in commands:
		var pending := host.command(command[0], command[1])
		var done := false
		for receipt in host.session.step().host_receipts:
			if receipt.operation_id == pending.operation_id:
				done = receipt.status == "completed"
		_check(done, command[0])
	for account in ["account:wren", "account:porter"]:
		var balance = host.session.query({"kind": "balance", "account": account, "resource": "wh:crate"}).items[0]
		var expected := 0 if account == "account:wren" else 4
		_check(balance.balance == expected and balance.available == expected, "exact funding settled once at " + account)
	host.free()


func _recovery(dir: String, external: bool, refuse: bool) -> void:
	var world = load("res://world.gd").new() if external else null
	if external:
		_check(world.setup(dir, "warehouse"), "opens recovery fixture")
		if refuse:
			world.balances["account:bay:dock"]["wh:crate"] = 0
	var host := BlackAxiomHost.new()
	var offered := []
	host.action_wanted.connect(func(i): offered.append(i.id))
	_check(host.start(dir, "warehouse", ["wh:shortage_followup"], world) and host.claim("agent:wren"), "claim before save")
	host.step()
	host.command("wh:pick", {"target": "bay:shelf", "quantity": 3})
	for n in 7:
		host.step()
		if not offered.is_empty():
			break
	_check(offered.size() == 1, "one action before save")
	if offered.is_empty():
		host.free()
		if external:
			world.free()
		return
	var id: String = offered[0]
	var physical = host.session.save()
	host.action_shown(id)
	var queued = host.session.save()
	# Take the world's receipt without reporting it, to exercise the second save boundary.
	var answer = host.session.step()
	var answered = host.session.save()
	var state := "failed" if refuse else "committed"
	var carries := 0 if refuse else 1
	_check(answer.world_events.filter(func(e): return e.type == "wh:carry").size() == carries, "one world answer")
	host.free()
	if external:
		world.free()

	for phase in ["physical", "queued", "answered"]:
		var saved = {"physical": physical, "queued": queued, "answered": answered}[phase]
		var fresh := BlackAxiomHost.new()
		var provider = load("res://world.gd").new() if external else null
		var offers := []
		var events := []
		fresh.action_wanted.connect(func(i): offers.append(i.id))
		fresh.world_event.connect(func(e): events.append(e.type))
		var loaded := fresh.restore(dir, "warehouse", saved, provider)
		_check(not loaded.has("error") and offers.is_empty(), "cold load before dispatch " + phase)
		fresh.step()
		if phase == "physical":
			_check(offers == [id] and events.count("wh:carry") == 0, "resume unsubmitted work under the original id")
			fresh.action_shown(id)
			fresh.step()
		else:
			_check(not offers.has(id), "never offer the submitted id again " + phase)
		_check(events.count("wh:carry") == (0 if phase == "answered" else carries), "no repeated effect " + phase)
		_check(fresh.session.explain(id).state == state and fresh.session.host_intent_receipts().is_empty(), "executor reported " + state + " " + phase)
		fresh.free()
		if external:
			provider.free()


func _init() -> void:
	var dir: String = OS.get_cmdline_user_args()[0]
	print("library: ", BlackAxiomSession.features())
	print("EDICT is the world")
	_run(dir, null)
	_settlement(dir)
	_recovery(dir, false, false)
	print("the game is the world (world.gd)")
	var world = load("res://world.gd").new()
	_check(world.setup(dir, "warehouse"), "reads the same export")
	_run(dir, world)
	_check(world.balances["account:bay:shelf"]["wh:crate"] == 2, "its own shelf holds 2 crates")
	world.free()
	_recovery(dir, true, false)
	_recovery(dir, true, true)
	var args := OS.get_cmdline_user_args()
	var alife := args[1] if args.size() > 1 else dir.path_join("../../alife/dist").simplify_path()
	_check(preload("res://backlog_check.gd").run(alife), "actors report and recover from spent decision and delivery budgets")
	print("PASS" if _bad == 0 else "FAIL")
	quit(0 if _bad == 0 else 1)
