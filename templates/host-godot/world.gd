extends Node
## Optional: your game is the world. It fills the world slot in EDICT's place, through the same contract, from the same
## export: what exists is read from the package's `initial_records`, and the names are the project's own.
##
## Yours to write is `_apply`: what each action does here, and when it is refused. The rest is the contract, and stays.
## The actions below are the warehouse example's.

const INSTANCE_ID := "host:world"

var tick := 0
var entities := {}     # id -> {type, attrs, active}
var balances := {}     # account id -> {resource: quantity}
var journal: Array = []
var queue: Array = []  # submitted, not yet committed
var receipts := {}     # operation id -> receipt
var _cause := ""       # the operation being applied: its events name it


func setup(export_dir: String, world_id: String) -> bool:
	var pack = JSON.parse_string(FileAccess.get_file_as_string(export_dir.path_join(world_id + ".edictpack.json")))
	if pack == null:
		return false
	var records: Dictionary = pack.initial_records
	for e in records.get("entities", []):
		entities[e.id] = {"type": e.type, "attrs": e.get("attrs", {}).duplicate(), "active": true}
	for i in records.get("individuals", []):
		entities[i.id] = {"type": "individual", "attrs": {}, "active": true}
	for a in records.get("accounts", []):
		balances[a.id] = {}
		for resource in a.get("balances", {}):
			balances[a.id][resource] = int(a.balances[resource])
	tick = 1
	return true


# ---------------------------------------------------------------------------------------------------- yours to write

## Change nothing until every condition holds: a refused action leaves the world as it was.
func _apply(action: String, params: Dictionary, actor: String) -> Dictionary:
	match action:
		"wh:pick":
			return _move("account:" + params.target, "account:bay:orders", int(params.quantity), action, params, actor)
		"wh:carry":
			return _move("account:bay:dock", "account:" + params.target, 1, action, params, actor)
		"core:register_decision_provider", "core:set_belief", "core:set_beliefs", "core:set_goal":
			return _done()  # the agency's own bookkeeping: take it, or record it if your world shows it
	return _refuse("INVALID_SCHEMA", "this world does not know %s" % action)


func _move(from: String, to: String, quantity: int, action: String, params: Dictionary, actor: String) -> Dictionary:
	if balances.get(from, {}).get("wh:crate", 0) < quantity:
		return _refuse("PRECONDITION_FAILED", "%s does not hold %d" % [from, quantity])
	if balances[to].get("wh:crate", 0) + quantity > 10 and to != "account:bay:orders":
		return _refuse("PRECONDITION_FAILED", "%s is full" % to)
	balances[from]["wh:crate"] -= quantity
	balances[to]["wh:crate"] = balances[to].get("wh:crate", 0) + quantity
	_emit(action, [params.target], params, actor)
	var short: bool = balances["account:" + params.target].get("wh:crate", 0) < 2
	if short != entities[params.target].attrs.short:
		entities[params.target].attrs.short = short
		_emit("entity.attribute_set", [params.target], {"entity": params.target, "key": "short", "value": short, "previous": not short})
		_emit("wh:shortage" if short else "wh:restocked", [params.target], {"target": params.target})
	return _done()


func _done() -> Dictionary:
	return {"status": "completed"}


func _refuse(code: String, message: String) -> Dictionary:
	return {"status": "failed", "code": code, "message": message}


## Every change is an event: it is how actors perceive and how the narrative follows.
func _emit(type: String, subjects: Array, payload: Dictionary, actor: String = "") -> void:
	journal.append({
		"event_id": "%s:%d" % [INSTANCE_ID, journal.size() + 1], "source": INSTANCE_ID, "sequence": journal.size() + 1,
		"tick": tick, "type": type, "subject_ids": subjects, "payload": payload, "visibility": "public",
		"actor_id": null if actor.is_empty() else actor, "correlation_id": _cause, "schema_version": 1})


# -------------------------------------------------------------------------------------------------------- the contract

func _describe() -> Dictionary:
	return {"instance_id": INSTANCE_ID, "engine_type": "host_world", "engine_version": "0.1.0"}


func _frontier(_scope: String) -> Dictionary:
	return {"revision": "r%d" % journal.size(), "cursor": journal.size(), "tick": tick}


## One operation id is taken once: asked again, it is answered from its receipt. Nothing changes yet: a world commits
## when it is advanced, so that nobody sees a change before the tick it belongs to.
func _submit(intent: Dictionary) -> Dictionary:
	var id: String = intent.operation_id
	if not receipts.has(id):
		receipts[id] = {"operation_id": id, "status": "queued", "authority_revision": _frontier("").revision}
		queue.append(intent.duplicate(true))
	return receipts[id]


func _status(operation_id: String) -> Dictionary:
	return receipts.get(operation_id, {"error": "UNKNOWN_REFERENCE", "message": "no receipt for %s" % operation_id})


## The tick: what was submitted is applied, in the order it came.
func _advance_to(target: int, _budget: int) -> Dictionary:
	tick = target
	for intent in queue:
		_cause = intent.operation_id
		var actor = intent.get("actor_ref")
		var receipt := _apply(intent.action_type, intent.get("parameters", {}), "" if actor == null else str(actor))
		receipt["operation_id"] = _cause
		receipt["authority_revision"] = _frontier("").revision
		receipts[_cause] = receipt
	queue.clear()
	return _frontier("")


func _read_events(after: int, limit: int, _observer: Dictionary) -> Dictionary:
	var events := journal.slice(after, after + limit)
	return {"events": events, "next_cursor": after + events.size()}


func _query_at(query: Dictionary, _observer: Dictionary, _at: Variant) -> Variant:
	match query.get("kind", ""):
		"entities_of_type":
			var found := []
			for id in entities:
				if entities[id].type == query.entity_type:
					found.append({"id": id, "entity_type": entities[id].type, "available": entities[id].active})
			return found
		"entity_available":
			return [{"available": entities.has(query.entity_id) and entities[query.entity_id].active}]
		"entity_attr":
			var attrs: Dictionary = entities.get(query.entity_id, {}).get("attrs", {})
			return [{"value": attrs[query.key]}] if attrs.has(query.key) else []
		"facts", "relationship", "world_fact":
			return []
		"observer_knows":
			return [{"knows": false}]
	return {"error": "UNSUPPORTED", "message": "unknown query kind %s" % query.get("kind", "")}


func _state_hash() -> String:
	return JSON.stringify([tick, entities, balances, journal.size(), queue]).sha256_text()


func _export_checkpoint() -> Dictionary:
	return {"tick": tick, "entities": entities, "balances": balances, "journal": journal, "queue": queue, "receipts": receipts}.duplicate(true)


func _restore_checkpoint(saved: Dictionary) -> Dictionary:
	tick = int(saved.tick)
	entities = saved.entities.duplicate(true)
	balances = saved.balances.duplicate(true)
	journal = saved.journal.duplicate(true)
	queue = saved.queue.duplicate(true)
	receipts = saved.receipts.duplicate(true)
	return _frontier("")
