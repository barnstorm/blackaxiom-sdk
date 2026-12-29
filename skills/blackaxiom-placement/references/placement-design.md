# BlackAxiom placement design
## Compose a place, then check what someone can do and see there

**Status** — Proposed host algorithm, version 1. Works in a modeling tool, an engine editor or a running game. The operation names below are pseudocode. No new BlackAxiom package, schema or service is assumed.

**Decision** — Make checking a placement the reusable operation. An artist supplies one pose, a prefab supplies several linked poses, and a generator proposes alternatives. All are evaluated against the same scene. Only the choices the author delegates enter search. A pier, room, tree stand, cargo stack or needle can be a candidate. A grid is optional.

Start with the smallest useful interaction. Select a patch beside a net. Show a hand-composed needle and twine, a loose tool, a lidded kit or an empty patch. Explain that the kit fits closed but its lid hits the shutter. Let the artist keep the patch empty across regeneration.

## 1. Who owns each answer?

| Question | Owner and boundary |
|---|---|
| What name identifies this concept? | The project's NEXUS vocabulary. Persist kind and qualified ID. Resolve to the shared label number for the active vocabulary only. |
| Which references carry this symbol? | Optional SIGIL discovery or a host index. Use labels for a reference, find for a symbol, select for combinations. Scope the view first. Resolve results in the host. |
| Which surface, transform, file, prefab or region is that? | Host bindings. Store locators outside SIGIL. The asset, its placement and a region each have their own identity. |
| Is it supported and can someone use it? | Host geometry, animation, physics and route checks supply evidence. The world owner decides actual access, reservations, occupancy and changes. |
| What is true now? | EDICT when selected, otherwise the game's authority. An offline file records authored initial conditions. Never maintain a second inventory in the catalog. |
| Who noticed? | Host sensors deliver justified observations. ANIMUS or the game's own agent system maintains beliefs. OMEN may respond to declared events. None is needed to dress a scene. |

Follow NEXUS §25, SIGIL SG01–03 and ANIMUS §8 when those services are present. Use the existing NEXUS coordination boundary for cross-engine messages. Keep spatial code with the host. SCRIBE may author declarations. ORACLE is unnecessary. Do not introduce a shared engine scene graph.

A placement reference might be (port, placement, p17). Its model might be (art, asset, bench7). A catalog contribution might associate that model with (mark, coast:net_repair). These are illustrative project names. A counting desk made from the same model receives no repair mark automatically. Distinguish explicitly attached labels from matches obtained by following a binding or testing region membership. Retain the reason and scope for each match.

## 2. Host inputs and outputs

These are logical data requirements. Map them to existing host data and leave irrelevant fields absent.

| Input | Minimum useful information |
|---|---|
| Snapshot | Document or world revision, catalog identity if used, units, up axis, handedness, world/local conversion, affected extent and relevant neighbors |
| Existing placement | Persistent reference, asset binding, parent transform, physical occupancy, explicit roles, provenance, editable degrees of freedom |
| Asset or composition | Local attachment frames, contact footprints or feet, occupied shapes, articulated sweeps, optional exposed supports and use poses. Treat child geometry in its parent's frame. |
| Opportunity | Point and orientation, edge interval, surface patch, terrain band or volume with owner, frame, permitted choices and capacity. A volume alone supplies no support. |
| Request | Scope, activity, role counts, exact choices, allowed substitutes, forbidden regions, protected views, hard checks, weighted preferences, optional fill policy and work limits |
| Result | Preview of additions, retained items, moves and explicit removals, bindings, role assignments, checks and witnesses, scores, unresolved obligations, spent budget and revision |

Model source and edit rights independently. A generated object can be pinned. An authored object can grant rotation only. Protect existing work by default. Reserve deliberate negative space as a persistent exclusion with its own identity. An optional empty choice leaves a vacancy for this run only.

Use stable IDs independent of filenames, array positions and node paths. A duplicate receives a fresh placement ID and remapped internal links. A rename retains identity. Persist accepted generated IDs by stable slot or occurrence key. On reimport, preview only the source owner's edits, preserve other scopes and flag unresolved bindings. Never silently match by nearest position.

## 3. Spatial proposal and validation

### Generate alternatives in the host's frame

1. Use the authored pose unchanged for audit. Offer existing qualified items before adding anything. A full group contributes its explicitly declared roles once. Allocate distinct witnesses for distinct needs unless sharing is explicitly allowed.
2. Resolve allowed assets from exact references or explicit symbol filters. Apply an artist's allowlist as a restriction. Keep source and instance matches separate. Rank by local activity, palette and context only where the brief allows variation.
3. For a socket, align the mating frames. With column vectors use **world pose = target frame × allowed rotation × inverse(asset attachment frame)**. Convert back through the parent inverse when writing. Reject singular frames. Bake or account for nonuniform scale in contacts and bounds. Check mirrored orientation and winding.
4. For a wall, curb, rail or shoreline, clip the allowed intervals by footprint width and gaps. Sample endpoints, preferred distances and spaced alternatives along arc length. Recheck corners and overhangs in 3D.
5. For a floor, counter or terrain patch, sample the valid polygon including holes. For each heading erode by the rotated support footprint where practical, otherwise test the full footprint against the patch. Use area-weighted triangles or spaced samples. A center hit alone is insufficient. Check individual bearing points for legs.
6. On terrain, collect heights and normals under contacts. Compare slope, maximum height difference and permitted foot adjustment separately. Fit upright, surface-aligned or articulated poses according to the asset. Do not tilt a building automatically. Test ground penetration, edge setbacks and any declared flood, tide, erosion or seasonal envelope. A floating asset needs a water support rule. A hanging asset needs its attachment and swing clearance.
7. For a group, transform child shapes together. Use a coarse bound for pruning, then confirm with constituent shapes. Respect authored internal contacts. Recurse only into exposed variable positions. Reject cycles and cap depth and total descendants.

### Validate in increasing order of cost

| Check | Example failure witness |
|---|---|
| Ownership, lock, count and permitted pose | Moving the bench would move a pinned child |
| Support and attachment | Back foot is 70 mm above the stone, adjustment allows 40 mm |
| Occupancy, keep-clear and dynamic sweeps | Rack crosses the boat haul line at high tide |
| Approach, working pose and interaction | Stool fits but the worker cannot pull it out |
| Connectivity | Cart cannot turn from quay to warehouse with this stack present |
| Required composition or sightline | Sign is hidden from the authored street approach |

Use the host's broad phase to find possible interference, then actual proxies or geometry for confirmation. Allow intended bearing contact within declared tolerance. Check both directions of interference, including a new solid inside an existing door sweep. Model shared use space separately from permanent exclusion. Validate required routes with the actual movement profile, including width, height, turn and steps. Re-evaluate the complete arrangement because two individually safe placements may jointly close a route.

Every hard check returns **pass**, **fail** or **unknown**, plus the responsible object, measured quantity and limit where possible. Missing geometry, unloaded neighbors and untested navigation remain unknown. An offline artist may retain a provisional proposal with outstanding checks. Require all mandatory checks before declaring a result valid or requesting a live commit.

## 4. Bounded search

Build a local index by role and support type, plus a spatial index of nearby solids, sweeps and protected areas. Compile project labels once. Keep candidate geometry and row indices local to the host. Work on demand or when inputs change.

~~~text
compose(snapshot, request, limits)
    check fixed work and reserve protected voids
    bind existing witnesses and compute remaining role counts
    search a reversible overlay on the snapshot
    return the best verified proposals, witnesses and stop reason

visit(overlay)
    stop if work limit reached, recording which limit
    derive outstanding obligations including required child roles
    if no required or optional choices remain
        check all final constraints and routes
        retain a diverse complete answer if verified
        return
    choose a ready required role with fewest feasible candidates
    if only optional choices are ready and no required role remains
        choose the next optional choice
    if no role is ready, report the dependency that prevents progress
    for candidate in ranked alternatives, including skip for optional choices
        debit budget and check local hard constraints
        save unknown checks for review, skip unverified candidates
        stage pose, role counts, occupied shapes and child opportunities
        if remaining requirements can still be met, visit(overlay)
        restore all changes including consumed slots and skipped choices
~~~

Resolve dependencies before counting possibilities. If a required needle needs a table that does not exist, add a required support choice with alternatives for existing surfaces or new table groups. Include an entire group when it can discharge several roles. Never prune solely because a future support has yet to be introduced. A cycle with no base support is an explicit conflict. Use conservative upper bounds on remaining supply.

Score complete valid arrangements. For each preference measure a value from 0 to 1 and multiply by its declared weight. Normalize by the fixed sum of weights for the brief, with zero total giving tied scores. Score occupancy against a target range so adding clutter cannot accumulate unlimited points. Use explicit penalties for disturbing preferred items. Rank partial choices for search order only. Keep diverse alternatives by grouping equivalent assets, pose neighborhoods and member sets. Prefer fewer edits on ties. For controlled variation use a stable seeded tie order keyed by request, role, support and candidate. Save accepted poses for exact replay across different geometry engines.

An illustrative interactive cap is 32 poses per role, 256 attempted placements, 8 expensive route tests, depth 4 and 3 alternatives. These numbers are starting knobs, not measured budgets. Count failed samples and cap catalog scans, children and total work as well. Separate generation depth from search stack size. Never claim impossibility when sampling, truncation or missing data prevented an exhaustive check. Report verified answers even if optimization was cut short. If none passed, leave the scene intact and distinguish conflict, unknown and exhausted budget.

Cache only while dependencies match. Invalidate affected supports, nearby overlaps, dependent children and route checks when obstacles or terrain change. A narrow doorway can affect distant destinations. Invalidate the connected route query when local coverage is uncertain. Across streamed boundaries include a margin for the largest relevant swept shape and consult shared route constraints. Give each placement one owning region. Defer cross-boundary acceptance if that information is unavailable.

## 5. Commit and perception

**Modeling tool or engine editor.** Stage a preview in a temporary collection or layer. Keep source assets linked where possible. Recheck revisions and apply selected changes as one undoable edit. For separate catalogs prepare the owned scope diff and record a recoverable before-image. If either write fails restore or reconcile before publishing. Export persistent bindings, units, accepted transforms and outstanding checks. Reopen and verify identities and world poses in the receiving tool.

**Running game.** Distinguish decorative instances from objects that change gameplay. Submit consequential changes through existing host commands to the world owner. Respect the session's tick boundary, expected state and operation identity. Revalidate competing claims. Materialize confirmed results only. Reconcile an uncertain response before retrying. If group atomicity is required and unsupported, defer the group. A refused command leaves no phantom prop or observation. The game may already own these operations.

**Observer.** Check legibility from intended viewpoints independently of collision and route tests. A recognizably draped net helps someone search for a needle. A hidden socket supplies no visible cue. Share an authored expectation about likely locations only with observers entitled to know it. Do not expose hidden object IDs, exact transforms, the generator seed or unrestricted discovery results. A sound can justify a direction, a glimpse a class, and an inspection an identity. Failure to see under a folded net leaves its contents unknown. A deliberate absence must survive regeneration.

## 6. Worked decisions

All dimensions and scores below are illustrative fixture inputs, in metres. They are not measurements of a game scene.

**Inside a repair shop.** Pin a bench and net. Reserve an empty hook. Require one needle and keep the shutter operable. A clear tabletop patch is 0.60 × 0.36. A 0.42 × 0.24 authored kit fits closed, but the lid rises 0.30 into 0.22 of available clearance. Reject it. A 0.32 × 0.18 needle-and-twine arrangement and a 0.20 × 0.04 loose needle pass the supplied local checks. With weights 3 for activity fit and 2 for free workspace, scores (1, 0.5) and (0.6, 1) yield 0.80 and 0.76. Offer both. An empty choice cannot satisfy the required role. If the artist already placed a needle, count it and offer to leave the patch alone.

**Outside on a quay.** Place one upright drying rack along a curved edge. Keep a 1.40 cart route into the shop. Rack depth is 0.85 including projecting feet. At A the clear cross-section is 2.10, leaving 1.25. Reject A. At B it is 2.50, leaving 1.65, but bearing heights span 0.07 against 0.04 allowed adjustment. Reject B. At C the cross-section is 2.40, leaving 1.55, and the height span is 0.03. C advances to setback, wind sweep, tide and cart-turn checks. With no route query in the modeler, show C as provisional. In the engine, test the loaded cart from the quay through the door with the indoor stool pulled out. If that fails, try a permitted alternate stool pose, then another rack position. Never move a pinned stool.

**Beyond furnishing.** The same procedure can place a market stall, a grove or a building cluster. Replace tabletop contacts with foundations or root footprints. Include canopy, sight corridors, service access and growth envelopes only where requested. A scenic background grove need not expose interaction slots or simulate individual trees.

## 7. Acceptance and research basis

| Change | Expected observation |
|---|---|
| Switch a pose between manual, template and generated origin | Identical geometry verdicts and explicit labels, independent edit rights |
| Duplicate, rename, reimport and reopen | Distinct placement identities, same asset, other owners' edits preserved |
| Force a dead end after placing a parent | No leftover shapes, counts, child slots or catalog changes |
| Block the sole exit across a region seam | Combined proposal rejected or deferred if the neighbor is missing |
| Refuse the live command or change the snapshot | No confirmed scene change, explain cause and refresh |
| Move a hidden tool with identical observer evidence | No new knowledge or changed search choice from privileged placement data |

Measure preparation time, correction time, accepted suggestions, samples, expensive checks, peak memory and latency by scope size. Compare against manual reuse of the same prefab. Report rendered visual review, physical tests and player search trials separately. A scoring win does not establish visual quality.

The design adapts [nested authored choices](https://tinysubversions.com/spelunkyGen2/), [activity-centered composition](https://graphics.stanford.edu/~mdfisher/actSynth.html), [support sampling](https://aihabitat.org/docs/habitat-lab/habitat.datasets.rearrange.samplers.receptacle.html), [checkable object states](https://behavior.stanford.edu/omnigibson/object_states.html), [declarative constraints](https://arxiv.org/abs/2406.11824) and [human scene grammar](https://pmc.ncbi.nlm.nih.gov/articles/PMC5705766/). The search policy, scoring examples, exterior rules and budgets here are design decisions for evaluation.
