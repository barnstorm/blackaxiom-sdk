---
name: blackaxiom-placement
description: Place, dress, generate or audit indoor and outdoor scenes in a game engine or modeling tool using BlackAxiom-compatible labels, authored compositions, spatial constraints and observer-aware checks. Use for prop placement, terrain dressing, regional layouts, reusable templates, SIGIL bindings, reimport and controlled regeneration. Works without a running BlackAxiom session.
---

# BlackAxiom placement

Read [the placement algorithm](references/placement-design.md) for the search, host boundaries and worked examples. Apply it to the user's actual host. The algorithm is a design. Discover the available commands and schemas before writing code or data.

## Extend authored work from Python

When the SDK is available, follow `examples/placement/README.md` from its root. Run
`python -B examples/placement/place.py .work/placement` with a fresh destination and the matching
BlackAxiom wheel and SCRIBE. Use the workshop for protected spaces and the quay for contact and route
constraints. Either fixture can be inspected without a 3D application. Select the adapter the user uses.

1. Read the existing SCRIBE source with `Project.read` and take its fingerprint. Capture the host revision separately. Use `Project.edit()` for each alternative. Keep candidate transforms in a host preview.
2. Propose additions against existing placements and explicit exclusions. Resolve each accepted object's `Reference(instance_id, namespace, local_id)`. Inspect current contributions before calling `draft.asset.represents(ref, mark, scope=owner)`. Preserve other scopes. Adding a mark cannot express a deletion.
3. Run `draft.export(fresh_directory)`. Check the SIGIL associations against the proposed references in both directions. Keep the output provisional until the host verifies the geometry. A mark alone cannot create a physical object or establish an actor's knowledge.
4. Reopen the host preview, check retained and added objects, then change one constraint to force a different choice or no addition. For a live document, apply only the approved delta after checking revisions. Use the host's own scene operations and preserve undo.

## Start from the existing scene

1. Identify the requested outcome, host, units, axes, active selection, scale, project conventions and whether this is an audit, preview, authored edit, bake or live action. Respect read-only and review gates. If the user requested execution and the host is available, carry out the work and inspect the result.
2. Inspect existing assets, layout, entry views, routes, lights, movement profiles, active world owner and available queries. Reuse the project's vocabulary and placement tools. Choose a bounded area and include neighbors that can affect it. Avoid changing unrelated work.
3. State the brief as required roles and counts, fixed choices, permitted variation, intentionally empty spaces, hard checks and preferences. Preserve existing authored choices unless the request delegates them. Treat missing measurements as unknown. Ask only when an unresolved decision blocks meaningful work.

## Bind and compose

- Use stable reference triples and typed symbols when integrating with NEXUS. Resolve explicit associations through SIGIL or the host's existing index. Keep file paths, nodes, contact geometry and transforms in the host. Keep asset labels separate from placement labels. Never grant an interaction from a mark.
- For an audit, check existing poses directly. For a replacement, identify which specific degrees of freedom can change. For generation, count existing witnesses first. Allow a single item, a linked authored composition, a generated group or an optional vacancy to compete for the same opportunity.
- Use points, lines, patches and volumes already supplied by the scene. Check support frames and clearance before scoring. Try the most constrained ready requirement first. Stage changes reversibly, expose child supports, and backtrack on conflicts. Bound samples, expansion and expensive checks. Preserve pinned descendants and protected absences.
- **Interiors** — Check door and shutter sweeps, headroom, moving furniture, worker poses, reach, negative space and approach from adjoining rooms.
- **Exteriors** — Check full terrain contact, slope, edge and water conditions, overhangs, movement corridors, sightlines and region seams. Account for growth, weather or seasonal states when the brief calls for them.
- **Transitions** — Trace a relevant route across the threshold with both sides populated. A route width at one cross-section does not establish passage. Use the host's real traversal profile if available.
- Keep unknown checks visible. Reject hard failures before ranking. Offer genuinely different alternatives when useful. Explain the decisive measurement or tradeoff. A budget cutoff leaves an unresolved search.

## Apply through the host

**Modeling tool.** Work in a reversible collection, layer or equivalent. Preserve linked originals, pivots, local axes and source identity. Inspect from the intended camera and a diagnostic angle. Export or bake when requested. Hand off missing gameplay checks explicitly.

**Engine editor.** Use native scene instances, undo and existing collision and navigation tools. Recheck the assembled result, save and reopen when persistence is in scope, and verify duplicate and reimport behavior if bindings changed.

**Running game.** Route consequential changes to the authority. Respect refusals and reconcile uncertain outcomes. Only expose to observers what sensors, reports or established knowledge justify. For a perception test, move a concealed object while holding sensory evidence fixed and check for information leakage.

## Finish with evidence

Report what changed and where, what remained locked or empty, the chosen placement and strongest rejected alternative, hard failures or unverified checks, and how to revisit the result. Provide requested scene files, before/after views or measurements when available. Distinguish a proposed layout from an applied edit, visual review from physical verification, and offline checks from gameplay tests. If host access is absent, provide a concrete placement proposal using the supplied dimensions and label assumptions explicitly.
