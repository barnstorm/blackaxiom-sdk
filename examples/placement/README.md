# Extend a workshop and a quay with Python

Run [place.py](place.py) once. Open either result in Blender, Godot, both, or your own host. The same Python process handles geometry decisions and authors a separate SCRIBE draft for each example. It runs outside the host. Neither adapter imports BlackAxiom.

| Input | Authored work | Proposed change | Try changing one measurement |
|---|---|---|---|
| [Interior](interior.json) | A bench, a net and a protected strip | Keep the center clear. Place the kit 540 mm to the right. | Append [240, 900] to the clear intervals. The kit moves to −540 mm. |
| [Exterior](exterior.json) | Three quay sections and measured footing heights | Leave a 1,400 mm cart route. A leaves 1,250 mm. B needs 70 mm of adjustment against 40 allowed. C fits. | Set route to 1250. A now fits exactly. Restore 1400 and set adjustment to 70 to choose B. |

## Run from the SDK root

Use Python 3.11 or newer with the matching [BlackAxiom Python wheel](https://github.com/barnstorm/blackaxiom-python/releases) installed. See the [release pins](../../RELEASE-MANIFEST.json). Put SCRIBE on PATH, set BLACKAXIOM_SCRIBE to its executable or pass --scribe with an absolute path. The examples use the [market project](../market/project.json) as existing content. No SIGIL executable, live session or 3D tool is needed for this step.

~~~sh
python -B examples/placement/test_place.py
python -B examples/placement/place.py .work/placement
~~~

Use a fresh output directory each time. Select one example with --case interior or --case exterior. To customize, copy the two input JSON files into another directory, edit them and pass --inputs pointing to that directory. Use --project to start from a different compatible SCRIBE project. These fixtures reserve their own reference IDs and refuse collisions with the base project.

Each case has its own preview.json, project.json and dist directory. Compare the two lists of existing and added objects in the preview. The script verifies each declared association in the exported SIGIL catalog and checks that the in-memory source fingerprint stayed unchanged. If every location fails, the preview has zero additions and the draft omits the proposed mark. Try a route of 2000. An empty result means no sampled pose passed.

## Inspect either host

These PowerShell examples assume the default output above. Replace the executable paths for your machine. On another shell, pass absolute paths to the two case directories after the double dash. You may also pass one directory alone.

~~~powershell
$root = (Resolve-Path .work/placement).Path
$ex = (Resolve-Path examples/placement).Path
& "C:/Program Files/Blender Foundation/Blender 5.0/blender.exe" -b --factory-startup --python-exit-code 1 --python "$ex/blender_host.py" -- "$root/interior" "$root/exterior"
& "$HOME/Godot/Godot_v4.7.2-stable_win64_console.exe" --headless --log-file "$root/godot.log" --path "$ex/godot" --script host.gd -- "$root/interior" "$root/exterior"
~~~

[Blender](blender_host.py) writes authored.blend and preview.blend. [Godot](godot/host.gd) writes authored.tscn and preview.tscn. Each adapter builds the authored snapshot, saves and reopens it, adds the proposal, saves a separate preview, then reopens and checks IDs, positions and sizes. Look for PASS for each case. Both refuse to overwrite their existing scene files. Open the files in an editor and frame all objects. The scenes use simple colored boxes without cameras or game logic.

## Substitute your own host

1. Supply the selected objects and nearby blockers as a snapshot. In these fixtures a part is [material, x, y, z, width, depth, height] with center coordinates in millimetres, right-handed Z up. The first support part defines its bounding box. Interior offsets are relative to the bench center. For the quay, pad lifts above each slab are ordered left near, left far, right near, right far. Missing contact data disqualifies that site.
2. The [planner](place.py) returns existing geometry, additions, the selected offset or site and rejection witnesses. The patch uses the region as instance ID, placement as namespace and each row ID as local ID. The adapters store the local ID under placement_id. Blender converts to metres. Godot maps positions to (x, z, −y) in metres. Keep file locators and transforms out of the catalog.
3. For an already open scene, resolve existing IDs and apply only additions in one reversible edit. Recheck the source revision first. Do not rebuild existing objects as these fresh fixture adapters do. If the project already contains the same references, reconcile the owning scopes instead of registering new ones. Preserve the previous scene and project until the pair is accepted.
4. Replace the box and interval tests with host queries where needed. The interior checks an axis-aligned envelope. The exterior assumes otherwise empty slabs and tests a straight cross-section and four adjustable feet. The examples do not establish navigation, tides, swept clearance or whether an actor knows about an object. See the [placement design](../../skills/blackaxiom-placement/references/placement-design.md) before promoting a preview to gameplay.
