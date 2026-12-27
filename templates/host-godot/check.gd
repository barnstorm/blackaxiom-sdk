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


func _init() -> void:
	var dir: String = OS.get_cmdline_user_args()[0]
	print("library: ", BlackAxiomSession.features())
	print("EDICT is the world")
	_run(dir, null)
	print("the game is the world (world.gd)")
	var world = load("res://world.gd").new()
	_check(world.setup(dir, "warehouse"), "reads the same export")
	_run(dir, world)
	_check(world.balances["account:bay:shelf"]["wh:crate"] == 2, "its own shelf holds 2 crates")
	world.free()
	var args := OS.get_cmdline_user_args()
	var alife := args[1] if args.size() > 1 else dir.path_join("../../alife/dist").simplify_path()
	_check(preload("res://backlog_check.gd").run(alife), "actors report and recover from spent decision and delivery budgets")
	print("PASS" if _bad == 0 else "FAIL")
	quit(0 if _bad == 0 else 1)
