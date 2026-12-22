# Decision providers: who chooses

Something must choose: which goal, which step, whether to accept. **By default ANIMUS does,** in a fixed and repeatable
way, and you write nothing. Replace it only for a reason, and replace only the choice, never what is true or what
happens.

| You want | Use | You write |
|---|---|---|
| sensible actors | ANIMUS's own selection and planner | goals and actions |
| a different taste between the same goals | the goal's `priority_class`, `urgency`, `preference`, `weights` | content |
| the game, a player or a model to choose | a **chooser** in the host | a function |
| a particular algorithm behind named actors | a **decision provider** and a decision profile | a provider, or ORACLE's |

For a CPU seat that actually plays a game, see [Draft](../examples/decisions/README.md#draft).

## A chooser

It receives the candidates as data, in the order ANIMUS prefers them, with the beliefs and memories behind each. It
answers with an index, or declines. Answering 0 is what ANIMUS would have done.

- Rust: `Session::set_decision_point`, as in [host-rust](../templates/host-rust/src/main.rs).
- Godot: a node with `_decide(request) -> int`, as in [chooser.gd](../templates/host-godot/chooser.gd).

| `kind` | The question | Declining means |
|---|---|---|
| `select_goal` | what to pursue now | nothing this time |
| `next_action` | which step of the plan | nothing this time |
| `assignment` | take an order it was given? | the order is declined |
| `proposal` | how to answer an offer | asked again later |
| `narrative` | do what the story asks? There are no candidates: 0 accepts. | refused |

**With no chooser, every `narrative` request to an actor is refused.** That is deliberate: a story may ask an actor, and
only the actor's side decides. See [narrative developments](narrative-developments.md).

## Which route did the request take?

The contract names what the session does. SCRIBE names what the author declares.
For example, [NEXUS §14](../specs/nexus/SPECIFICATION.md#14-narrative-interventions)
distinguishes three routes for OMEN's `request_world_action`. Check the resolved actor
and the graph's authority over that actor and operation.

| At dispatch | Route | Evidence |
|---|---|---|
| No actor | Establish opportunity | The world can commit or refuse. A notice can become evidence for competing [actor goals](../examples/roles/README.md). |
| Actor, no matching execution grant | Request motivation | The actor's decision authority can decline. A missing handler gives `NO_DECISION_HANDLER`. |
| Actor, matching execution grant | Direct execution | The world checks the action without asking the actor to choose it. A world veto still holds. |

To find the motivation request, look for `DecisionRequest::Narrative` in the
[Rust host](../templates/host-rust/src/main.rs) or `kind == "narrative"` in the
[Godot chooser](../templates/host-godot/chooser.gd). In Godot inspect `request.request.class`
on that callback for `request_motivation`. Keep the export fixed and compare answers
`-1` and `0` against the committed world events. A SCRIBE run without a chooser can
demonstrate refusal. It cannot show which choice a configured handler would make.
An accepted request alone establishes neither a durable goal nor a successful action.

## ORACLE

ORACLE is a library of decision algorithms with a contract. It holds no state of the world and nothing needs it. Use it when you want
*its* utility evaluation or search, with a work budget, behind chosen actors.

1. Bind the actors, in `project.json`:

   ```json
   {"decision_profiles": [{"id": "profile:hand", "archetype": "archetype:hand",
     "goal": {"provider": "oracle:reference", "budget": 16},
     "plan": {"provider": "oracle:reference", "budget": 200}}]}
   ```

2. Build the host with the `oracle` feature and register the provider under that name
   (`Session::register_oracle_provider`). [host-rust](../templates/host-rust/Cargo.toml) has both behind
   `--features oracle`. A provider of your own is registered with `Session::register_decision_provider`.

**An actor bound to a provider nobody registered does nothing,** and its journal says `PROVIDER_UNKNOWN`. `scribe run`
registers none, so a project with such a profile validates and then its living runs stand still. Prove the content
without the profile, and the profile in your host.

Outside actors altogether, a host may call ORACLE's algorithms directly: `blackaxiom-oracle/README.md`.

## When somebody asks for it by name

"Use the decision engine to check whether the invoice is approved" names the wrong part: that is a fact with a rule, and it
must hold whoever asks (EDICT). Ask yourself: *could two sensible people choose differently here?* If not, nothing is being
chosen. Build it where it belongs, and say clearly, first thing, that you did not use what they named and why. If they
still want it, ask before going on.

## Rules for any of these

- Choose from what the request contains. Reading the world directly gives the actor knowledge it does not have.
- Be repeatable: no clock, no unseeded random number. A slow or outside answer must be recorded to be replayed.
- Never change the world in a chooser. Return the choice; the world commits the action.
- Do not write a choice as content (an expression, a score) because there is a field for it. Choosing is an actor's or
  the host's work.
