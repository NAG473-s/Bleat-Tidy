"""Vertex-painted low-poly mesh tools shared by the Blender gardens."""

import json
import math
from pathlib import Path

import bpy
from mathutils import Matrix, Quaternion, Vector

TAU = math.tau


def linear(hex_color):
    values = [int(hex_color[i : i + 2], 16) / 255 for i in (0, 2, 4)]
    return tuple(v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4 for v in values) + (1,)


def orchard_paint():
    name = "Hand-painted orchard colours"
    existing = bpy.data.materials.get(name)
    if existing is not None:
        return existing
    paint = bpy.data.materials.new(name)
    paint.use_nodes = True
    bsdf = paint.node_tree.nodes.get("Principled BSDF")
    bsdf.inputs["Roughness"].default_value = 0.92
    attribute = paint.node_tree.nodes.new("ShaderNodeVertexColor")
    attribute.layer_name = "Paint"
    paint.node_tree.links.new(attribute.outputs["Color"], bsdf.inputs["Base Color"])
    return paint


class Part:
    """An editable, named mesh, with a colour for each face."""

    def __init__(self, group, name):
        self.group, self.name = group, name
        self.vertices, self.faces, self.colours = [], [], []

    def face(self, indices, colour):
        self.faces.append(indices)
        self.colours.append(colour)

    def sheet(self, indices, colour, underside=None):
        """Two distinct faces for thin cloth or petals seen from either side."""
        self.face(indices, colour)
        points = [Vector(self.vertices[i]) for i in indices]
        offset = (points[1] - points[0]).cross(points[2] - points[0]).normalized() * 0.0007
        first = len(self.vertices)
        self.vertices.extend(v - offset for v in reversed(points))
        self.face(tuple(range(first, first + len(points))), underside or colour)

    def loops(self, rings, colour):
        start = len(self.vertices)
        n = len(rings[0])
        for ring in rings:
            self.vertices.extend(ring)
        self.face(tuple(start + i for i in reversed(range(n))), colour)
        for k in range(len(rings) - 1):
            for i in range(n):
                j = (i + 1) % n
                base = start + k * n
                self.face((base + i, base + j, base + j + n, base + i + n), colour)
        end = start + (len(rings) - 1) * n
        self.face(tuple(end + i for i in range(n)), colour)

    def egg(self, pos, size, colour, sides=10, tiers=5, angle=0):
        x, y, z = pos
        sx, sy, sz = size
        rings = []
        for j in range(tiers + 1):
            lat = -1.53 + 3.06 * j / tiers
            rings.append(
                [
                    (
                        x + sx * math.cos(lat) * math.cos(TAU * i / sides + angle),
                        y + sy * math.cos(lat) * math.sin(TAU * i / sides + angle),
                        z + sz * math.sin(lat),
                    )
                    for i in range(sides)
                ]
            )
        self.loops(rings, colour)

    def limb(self, start, end, r1, r2, colour, sides=7):
        a, b = Vector(start), Vector(end)
        axis = (b - a).normalized()
        base = Vector((0, 0, 1)) if abs(axis.z) < 0.92 else Vector((0, 1, 0))
        u = axis.cross(base).normalized()
        v = axis.cross(u)
        self.loops(
            [
                [
                    tuple(p + r * (math.cos(TAU * i / sides) * u + math.sin(TAU * i / sides) * v))
                    for i in range(sides)
                ]
                for p, r in ((a, r1), (b, r2))
            ],
            colour,
        )

    def board(self, pos, size, colour, bevel=0.05):
        x, y, z = pos
        w, d, h = (s / 2 for s in size)
        c = min(bevel, w * 0.45, d * 0.45)

        def ring(w, d, height):
            return [
                (x + px, y + py, z + height)
                for px, py in [
                    (-w + c, -d),
                    (w - c, -d),
                    (w, -d + c),
                    (w, d - c),
                    (w - c, d),
                    (-w + c, d),
                    (-w, d - c),
                    (-w, -d + c),
                ]
            ]

        rim = min(c * 0.6, h * 0.5)
        self.loops(
            [
                ring(w - rim, d - rim, -h),
                ring(w, d, -h + rim),
                ring(w, d, h - rim),
                ring(w - rim, d - rim, h),
            ],
            colour,
        )

    def finish(self):
        mesh = bpy.data.meshes.new(self.name)
        mesh.from_pydata(self.vertices, [], self.faces)
        mesh.update()
        colours = mesh.color_attributes.new(name="Paint", type="FLOAT_COLOR", domain="CORNER")
        palette = {c: linear(c) for c in set(self.colours)}
        for poly, c in zip(mesh.polygons, self.colours):
            for idx in poly.loop_indices:
                colours.data[idx].color = palette[c]
        mesh.materials.append(orchard_paint())
        obj = bpy.data.objects.new(self.name, mesh)
        self.group.objects.link(obj)
        return obj


LAYOUT_TEMPLATES = {
    "orchard": "obstwiese",
    "vicarage": "pfarrgarten",
    "allotment": "schrebergarten",
    "palace_park": "schlosspark",
    "front_garden": "vorgarten",
}


def water_patch(group, name, centre, half_size, slope=0):
    """Visual-only empty. Its local XY plane follows the drawn water surface."""
    obj = bpy.data.objects.new(name, None)
    group.objects.link(obj)
    obj.empty_display_type = "CIRCLE" if name.startswith("Wasserkreis") else "CUBE"
    obj.empty_display_size = 1
    obj.location = centre
    obj.rotation_euler.x = slope
    obj.scale = (*half_size, 1)


def prepare_model(group, filename, layout=None):
    """Seed a freshly generated collection from the original marker-only layouts."""
    group["game_model"] = filename
    layout = layout or LAYOUT_TEMPLATES.get(filename)
    if layout is None:
        return
    path = Path(__file__).resolve().parents[1] / "assets" / "gardens" / (layout + ".gltf")
    nodes = json.loads(path.read_text(encoding="utf-8"))["nodes"]
    for node in nodes:
        marker = bpy.data.objects.new(node["name"] + "." + filename, None)
        group.objects.link(marker)
        kind = node["name"].split(".")[0]
        if kind in {"Schaf", "Ziege"}:
            marker.empty_display_type = "ARROWS"
        elif kind in {"Block", "Mauer", "Luecke", "Kies", "HohesGras", "Weide", "Priel", "Koog"}:
            marker.empty_display_type = "CUBE"
        else:
            marker.empty_display_type = "CIRCLE"
        x, y, z = node.get("translation", [0, 0, 0])
        marker.location = (x, -z, y)
        sx, sy, sz = node.get("scale", [1, 1, 1])
        marker.scale = (sx, sz, sy)
        qx, qy, qz, qw = node.get("rotation", [0, 0, 0, 1])
        marker.rotation_mode = "QUATERNION"
        marker.rotation_quaternion = Quaternion((qw, qx, -qz, qy)).normalized()
        for key, value in node.get("extras", {}).items():
            marker[key] = value


def export_model(group, path):
    # Export a single draw mesh. The named pieces stay editable in the .blend file.
    bpy.ops.object.select_all(action="DESELECT")
    bpy.context.view_layer.update()
    separate = bool(group.get("game_parts"))
    depsgraph = bpy.context.evaluated_depsgraph_get()
    transforms = {
        obj: obj.evaluated_get(depsgraph).matrix_world.copy()
        for obj in group.objects
        if obj.type == "MESH" and not separate
    }
    copies = []
    for original in group.objects:
        if original.type != "MESH":
            continue
        if separate:
            original.select_set(True)
            continue
        copy = original.copy()
        copy.parent = None
        copy.matrix_world = Matrix.Identity(4)
        copy.data = original.data.copy()
        copy.data.transform(transforms[original], shape_keys=True)
        bpy.context.scene.collection.objects.link(copy)
        copy.select_set(True)
        copies.append(copy)
    if not separate:
        bpy.context.view_layer.objects.active = copies[0]
        if len(copies) > 1:
            bpy.ops.object.join()
        merged = bpy.context.view_layer.objects.active
        merged.name = path.stem
        if not merged.matrix_world.is_identity:
            merged.data.transform(merged.matrix_world.copy(), shape_keys=True)
            merged.matrix_world = Matrix.Identity(4)
    for obj in group.objects:
        if obj.type == "EMPTY":
            obj.select_set(True)
    animation = {}
    if clip := group.get("game_animation"):
        # A single scene clip drives all four independent walkers in Bevy.
        animation = {
            "export_animation_mode": "SCENE",
            "export_anim_scene_split_object": False,
            "export_frame_range": True,
            "export_nla_strips_merged_animation_name": clip,
            "export_anim_slide_to_zero": True,
        }
    bpy.ops.export_scene.gltf(
        filepath=str(path),
        export_format="GLB",
        use_selection=True,
        # Exclude empty scenes when the source has one editing scene per asset.
        use_active_scene=True,
        export_yup=True,
        export_extras=True,
        export_cameras=False,
        export_lights=False,
        **animation,
    )
    if not separate:
        bpy.data.objects.remove(merged, do_unlink=True)
    bpy.ops.object.select_all(action="DESELECT")
