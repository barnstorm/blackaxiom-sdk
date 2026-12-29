"""Run in a fresh Blender background process. Never edit the open document."""

import json
import sys
from pathlib import Path

import bpy
from mathutils import Vector

COLORS = {
    "oak": (0.58, 0.28, 0.09, 1),
    "dark": (0.21, 0.09, 0.04, 1),
    "cloth": (0.06, 0.38, 0.39, 1),
    "stone": (0.40, 0.43, 0.48, 1),
}


def add(rows, region):
    for row in rows:
        parent = bpy.data.objects.new(row["id"], None)
        bpy.context.collection.objects.link(parent)
        parent["placement_id"] = row["id"]
        parent["instance_id"] = region
        parent["namespace"] = "placement"
        for color, x, y, z, w, d, h in row["parts"]:
            bpy.ops.mesh.primitive_cube_add(size=1)
            obj = bpy.context.object
            obj.parent = parent
            obj.location = Vector((x, y, z)) / 1000
            obj.dimensions = Vector((w, d, h)) / 1000
            material = bpy.data.materials.get(color) or bpy.data.materials.new(color)
            material.diffuse_color = COLORS[color]
            obj.data.materials.append(material)


def round_trip(path, rows):
    bpy.ops.wm.save_as_mainfile(filepath=str(path))
    bpy.ops.wm.open_mainfile(filepath=str(path))
    parents = [o for o in bpy.context.scene.objects if "placement_id" in o]
    assert len(parents) == len(rows)
    for row in rows:
        (parent,) = [p for p in parents if p["placement_id"] == row["id"]]
        children = list(parent.children)
        for _, x, y, z, w, d, h in row["parts"]:
            match = next(
                o
                for o in children
                if (o.matrix_world.translation - Vector((x, y, z)) / 1000).length < 1e-5
                and (o.dimensions - Vector((w, d, h)) / 1000).length < 1e-5
            )
            children.remove(match)
        assert not children


if not bpy.app.background:
    raise RuntimeError("Use a fresh background process")
for name in sys.argv[sys.argv.index("--") + 1 :]:
    folder = Path(name).resolve()
    data = json.loads((folder / "preview.json").read_text())
    authored, preview = folder / "authored.blend", folder / "preview.blend"
    if authored.exists() or preview.exists():
        raise FileExistsError(folder)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    add(data["existing"], data["region"])
    round_trip(authored, data["existing"])
    add(data["additions"], data["region"])
    round_trip(preview, data["existing"] + data["additions"])
    print("PASS Blender", data["region"], data["selected"])
