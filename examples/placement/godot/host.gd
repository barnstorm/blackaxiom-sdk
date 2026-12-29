extends SceneTree

const COLORS = {"oak": "bd7a43", "dark": "78442a", "cloth": "409e9e", "stone": "a4a9b1"}

func position_of(part: Array) -> Vector3:
    return Vector3(part[1], part[3], -part[2]) / 1000.0

func size_of(part: Array) -> Vector3:
    return Vector3(part[4], part[6], part[5]) / 1000.0

func add_rows(scene: Node3D, rows: Array) -> void:
    for row in rows:
        var parent := Node3D.new()
        parent.name = row.id
        parent.set_meta("placement_id", row.id)
        parent.set_meta("instance_id", scene.name)
        parent.set_meta("namespace", "placement")
        scene.add_child(parent)
        parent.owner = scene
        for part in row.parts:
            var box := BoxMesh.new()
            box.size = size_of(part)
            var mat := StandardMaterial3D.new()
            mat.albedo_color = Color(COLORS[part[0]])
            box.material = mat
            var obj := MeshInstance3D.new()
            obj.mesh = box
            obj.position = position_of(part)
            parent.add_child(obj, true)
            obj.owner = scene

func round_trip(scene: Node3D, path: String, rows: Array) -> Node3D:
    var packed := PackedScene.new()
    if packed.pack(scene) != OK or ResourceSaver.save(packed, path) != OK:
        return null
    scene.free()
    var saved := ResourceLoader.load(path, "PackedScene", ResourceLoader.CACHE_MODE_IGNORE) as PackedScene
    if not saved:
        return null
    var copy := saved.instantiate() as Node3D
    if copy.get_child_count() != rows.size():
        return null
    for row in rows:
        var parent := copy.get_node_or_null(NodePath(row.id)) as Node3D
        if not parent or parent.get_meta("placement_id") != row.id or parent.get_child_count() != row.parts.size():
            return null
        for i in row.parts.size():
            var obj := parent.get_child(i) as MeshInstance3D
            if not obj.position.is_equal_approx(position_of(row.parts[i])):
                return null
            if not obj.mesh.size.is_equal_approx(size_of(row.parts[i])):
                return null
    return copy

func run(folder: String) -> bool:
    var data = JSON.parse_string(FileAccess.get_file_as_string(folder.path_join("preview.json")))
    var source := folder.path_join("authored.tscn")
    var result := folder.path_join("preview.tscn")
    if not data or FileAccess.file_exists(source) or FileAccess.file_exists(result):
        return false
    var scene := Node3D.new()
    scene.name = data.region
    add_rows(scene, data.existing)
    scene = round_trip(scene, source, data.existing)
    if not scene:
        return false
    add_rows(scene, data.additions)
    scene = round_trip(scene, result, data.existing + data.additions)
    if not scene:
        return false
    scene.free()
    print("PASS Godot ", data.region, " ", data.selected)
    return true

func _initialize() -> void:
    var folders := OS.get_cmdline_user_args()
    for folder in folders:
        if not run(folder):
            push_error("Could not build or verify " + folder)
            quit(1)
            return
    quit(0 if folders.size() else 1)
