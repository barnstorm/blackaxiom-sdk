extends Node
## Optional: your game chooses. Each request carries its candidates in the engine's own order, each with what the actor
## believes and remembers behind it. Answer with an index, or -1 to do nothing this time. Answering 0 is what the
## engine would have done.
##
## Keep the choice a function of the request (and of saved state): a choice from an unseeded random number cannot be
## replayed.

func _decide(request: Dictionary) -> int:
	match request.get("kind", ""):
		"narrative":
			return -1  # the narrative asks this actor to act. 0 accepts; with no chooser it is declined.
		_:
			return 0 if not request.get("candidates", []).is_empty() else -1
