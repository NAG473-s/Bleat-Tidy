"""Rebuild the editable orchard and the game meshes with Blender 4.3 or later."""

from pathlib import Path
import math
import random

import bpy
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets" / "models"
OUT.mkdir(parents=True, exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.name = "Die Obstwiese"
rng = random.Random(314)
TAU = math.tau


def collection(name):
    result = bpy.data.collections.new(name)
    scene.collection.children.link(result)
    return result


def linear(hex_color):
    values = [int(hex_color[i : i + 2], 16) / 255 for i in (0, 2, 4)]
    return tuple(v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4 for v in values) + (1,)


paint = bpy.data.materials.new("Hand-painted orchard colours")
paint.use_nodes = True
bsdf = paint.node_tree.nodes.get("Principled BSDF")
bsdf.inputs["Roughness"].default_value = 0.92
attribute = paint.node_tree.nodes.new("ShaderNodeVertexColor")
attribute.layer_name = "Paint"
paint.node_tree.links.new(attribute.outputs["Color"], bsdf.inputs["Base Color"])


class Part:
    """An editable, named mesh, with a colour for each face."""

    def __init__(self, group, name):
        self.group, self.name = group, name
        self.vertices, self.faces, self.colours = [], [], []

    def face(self, indices, colour):
        self.faces.append(indices)
        self.colours.append(colour)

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
        mesh.materials.append(paint)
        obj = bpy.data.objects.new(self.name, mesh)
        self.group.objects.link(obj)
        return obj


def animal(goat):
    group = collection("Ziege" if goat else "Schaf")
    body = Part(group, "Fell und Beine")
    head = Part(group, "Kopf und Ohren")
    detail = Part(group, "Hörner und Glöckchen" if goat else "Wollflocken und Glöckchen")
    fur, muzzle = ("d9995e", "b67548") if goat else ("f4e4c3", "454342")
    feet = "433c39" if goat else "51483e"
    for x in (-0.32, 0.32):
        for y in (-0.45, 0.46):
            body.limb((x, y, 0.17), (x * 0.95, y, 0.88), 0.083, 0.13, feet)
            body.egg((x, y - 0.025, 0.115), (0.112, 0.14, 0.12), "332f2c", 8, 4)
    body.egg((0, 0.03, 0.89), (0.48 if goat else 0.55, 0.77, 0.44 if goat else 0.53), fur, 14, 7)
    if goat:
        body.egg((0, -0.37, 1.08), (0.39, 0.34, 0.47), "e9bb80", 12, 6)
        body.limb((0, 0.65, 0.94), (0, 0.91, 1.27), 0.15, 0.048, "f4dbae")
        head.egg((0, -0.58, 1.40), (0.36, 0.34, 0.4), "e7b77d", 12, 6)
    else:
        for i in range(13):
            a = TAU * i / 13
            body.egg(
                (0.415 * math.cos(a), 0.585 * math.sin(a) + 0.03, 0.96 + 0.055 * math.sin(3 * a)),
                (0.185, 0.22, 0.21),
                ["f1dfbf", "f6e8ca", "ebd6b3"][i % 3],
                9,
                5,
                a,
            )
        body.egg((0, 0.79, 0.84), (0.17, 0.18, 0.2), fur)
        head.egg((0, -0.65, 1.27), (0.355, 0.33, 0.365), muzzle, 12, 6)
    face_z = 1.36 if goat else 1.22
    head.egg((0, -0.91, face_z - 0.095), (0.245, 0.264, 0.216), muzzle, 12, 5)
    head.egg(
        (0, -1.092, face_z - 0.095), (0.161, 0.083, 0.086), "584039" if goat else "353536", 10, 5
    )
    for s in (-1, 1):
        head.limb(
            (s * 0.22, -0.57, face_z + 0.13),
            (s * 0.61, -0.48, face_z + 0.13 if goat else face_z - 0.03),
            0.14,
            0.055,
            fur if goat else muzzle,
        )
        head.egg(
            (s * 0.47, -0.6, face_z + 0.13 if goat else face_z + 0.035),
            (0.13, 0.049, 0.067),
            "d99b85",
            9,
            4,
        )
        head.egg((s * 0.239, -0.855, face_z + 0.085), (0.078, 0.06, 0.076), "292c27", 10, 5)
        head.egg((s * 0.245, -0.906, face_z + 0.11), (0.026, 0.015, 0.025), "ffefd5", 8, 4)
        if goat:
            points = [
                (s * 0.19, -0.52, 1.69),
                (s * 0.235, -0.42, 1.99),
                (s * 0.265, -0.22, 2.18),
                (s * 0.28, 0.01, 2.245),
            ]
            for j in range(3):
                detail.limb(
                    points[j],
                    points[j + 1],
                    [0.12, 0.094, 0.055][j],
                    [0.095, 0.055, 0.013][j],
                    ["79654f", "9f8768", "c3ae87"][j],
                    9,
                )
    if goat:
        detail.limb((0, -0.94, 1.18), (0, -0.86, 0.87), 0.12, 0.018, "f0d7a2", 9)
    else:
        for x, y, z, r in [
            (-0.22, -0.61, 1.52, 0.17),
            (0.02, -0.64, 1.57, 0.22),
            (0.23, -0.60, 1.51, 0.16),
            (0, -0.81, 1.49, 0.14),
        ]:
            detail.egg((x, y, z), (r, r * 0.91, r * 0.9), "f8edd4", 10, 5)
    scarf = "3a7774" if goat else "b95848"
    detail.egg((0, -0.555, 1.08 if goat else 1.02), (0.345, 0.248, 0.14), scarf, 12, 4)
    detail.limb((0.13, -0.749, 1.05), (0.19, -0.81, 0.81), 0.106, 0.02, scarf, 5)
    detail.egg((0, -0.773, 0.98), (0.086, 0.069, 0.10), "e9af4c", 8, 4)
    for p in (body, head, detail):
        p.finish()
    return group


garden = collection("Obstwiese")
ground = Part(garden, "Wiesensockel")
ground.board((0, 0, -0.57), (21.6, 13.2, 0.92), "936943", 0.64)
ground.board((0, 0, -0.25), (21.68, 13.27, 0.47), "c39361", 0.57)
ground.board((0, 0, -0.11), (21.78, 13.35, 0.265), "93b872", 0.58)
ground.finish()
fence = Part(garden, "Lärchenzaun und Trockenmauer")
for start, end in [
    ((-10.1, 5.95), (9.95, 5.95)),
    ((-10.15, -3.6), (-10.15, 5.95)),
    ((10.1, -3.6), (10.1, 5.95)),
    ((-10.0, -5.95), (-6.48, -5.95)),
    ((6.65, -5.95), (10, -5.95)),
]:
    a, b = Vector(start), Vector(end)
    spans = round((b - a).length / 1.55)
    for i in range(spans + 1):
        x, y = a.lerp(b, i / spans)
        h = 0.84 + rng.uniform(-0.06, 0.08)
        fence.board((x, y, h / 2), (0.17, 0.17, h), "b98859")
        fence.limb((x, y, h - 0.05), (x, y, h + 0.12), 0.123, 0.028, "d3ab7b", 4)
        if i < spans:
            nx, ny = a.lerp(b, (i + 1) / spans)
            for rail_h in (0.30, 0.60):
                fence.limb((x, y, rail_h), (nx, ny, rail_h + 0.015), 0.066, 0.062, "d6b58a", 4)
for side in (-1, 1):
    for row in range(2):
        for j in range(6):
            y = side * (1.68 + j * 0.70 + 0.19 * row)
            fence.egg(
                (rng.uniform(-0.07, 0.07), y, 0.195 + row * 0.315),
                (0.42 - row * 0.045, 0.45, 0.26 - row * 0.033),
                rng.choice(["88958a", "aab0a0", "9fa696", "747f78"]),
                8,
                4,
                j,
            )
fence.finish()


def orchard_tree(x, y, scale):
    p = Part(garden, "Apfelbaum")

    def at(a, b, c):
        return (x + a * scale, y + b * scale, c * scale)

    p.egg(at(0, 0, 0.03), (1.15 * scale, 0.86 * scale, 0.046), "759957", 14, 3)
    p.limb(at(0, 0, 0), at(-0.11, 0.03, 1.8), 0.24 * scale, 0.15 * scale, "80573d", 9)
    for a, b, h, r, c in [
        (-0.68, 0.02, 2.03, 0.78, "65946a"),
        (0.62, 0.10, 2.18, 0.79, "7da26b"),
        (0, 0.39, 2.68, 0.88, "8caf71"),
        (-0.32, -0.33, 2.50, 0.80, "91ae71"),
        (0.34, -0.32, 2.70, 0.67, "a6bc75"),
    ]:
        p.limb(at(-0.06, 0, 1.0), at(a, b, h), 0.12 * scale, 0.073 * scale, "946849", 8)
        p.egg(at(a, b, h), (r * scale, r * 0.92 * scale, r * 0.86 * scale), c, 10, 5, a)
    for a, b, h in [
        (-0.78, -0.52, 1.96),
        (0.65, -0.59, 2.1),
        (0.31, -0.82, 2.6),
        (-0.39, -0.89, 2.38),
        (0.96, -0.24, 2.28),
        (-0.65, 0.42, 2.60),
    ]:
        p.egg(at(a, b, h), (0.122 * scale, 0.113 * scale, 0.127 * scale), "ce654c", 9, 5)
    p.finish()


orchard_tree(-8.57, 4.63, 0.93)
orchard_tree(7.51, 4.26, 1.12)
orchard_tree(9.00, 2.92, 0.80)
props = Part(garden, "Picknickdecke, Apfelkiste und Gartengeräte")
props.board((8.1, -4.55, 0.035), (2.35, 1.36, 0.06), "cd7968")
for x in (-0.83, -0.27, 0.29, 0.85):
    props.board((8.1 + x, -4.55, 0.071), (0.10, 1.30, 0.014), "efd2a6", 0.008)
for y in (-0.37, 0.37):
    props.board((8.1, -4.55 + y, 0.079), (2.28, 0.095, 0.014), "efd2a6", 0.008)
props.board((8.47, -4.32, 0.22), (0.65, 0.48, 0.28), "b68750")
for x in (8.29, 8.52, 8.68):
    props.egg((x, -4.31, 0.37), (0.105, 0.102, 0.107), rng.choice(["b74d3e", "df7860"]), 8, 4)
for y in (3.20, 3.83):
    props.limb((-9.3, y, 0.2), (-7.93, y, 0.2), 0.11, 0.09, "896342", 8)
props.board((-8.59, 3.52, 0.44), (1.4, 0.69, 0.15), "cfab74")
# Enamel watering can and its raised spout.
props.limb((-9.1, 2.90, 0.03), (-9.1, 2.90, 0.39), 0.21, 0.19, "518d8b", 12)
props.limb((-9.0, 2.75, 0.12), (-8.71, 2.44, 0.44), 0.085, 0.06, "5d9290", 8)
props.egg((-8.70, 2.43, 0.44), (0.10, 0.09, 0.055), "87b3a5")
props.finish()
flowers = Part(garden, "Blüteninseln und Gartenbogen")
for x in (2.12, 3.72):
    flowers.board((x, 4.85, 0.99), (0.17, 0.20, 1.98), "c99b66")
flowers.limb((1.91, 4.85, 1.97), (3.93, 4.85, 1.97), 0.099, 0.095, "d4ab78", 6)
for i in range(10):
    x = 2.06 + i * 0.191
    flowers.egg((x, 4.81, 1.99 + 0.12 * math.sin(i * 0.48)), (0.145, 0.125, 0.11), "557c53", 8, 4)
    if i % 2 == 0:
        flowers.egg((x, 4.70, 2.04), (0.065, 0.065, 0.065), "dc9178", 8, 4)
for cx, cy, radius in [
    (-9.05, -4.5, 0.57),
    (5.5, 1.55, 0.66),
    (1.57, -4.8, 0.51),
    (-1.7, 4.67, 0.43),
]:
    flowers.egg((cx, cy, 0.038), (radius * 1.07, radius * 0.80, 0.045), "73964f", 13, 3)
    for j in range(13):
        a = rng.uniform(0, TAU)
        r = radius * math.sqrt(rng.random())
        x, y = cx + r * math.cos(a), cy + r * 0.75 * math.sin(a)
        h = rng.uniform(0.16, 0.33)
        flowers.limb((x + 0.03, y, 0), (x, y, h), 0.018, 0.012, "577c50", 5)
        for k in range(5):
            a = TAU * k / 5
            flowers.egg(
                (x + 0.052 * math.cos(a), y + 0.052 * math.sin(a), h),
                (0.055, 0.045, 0.02),
                "fff0c8",
                7,
                3,
            )
        flowers.egg((x, y, h + 0.015), (0.036, 0.036, 0.023), "e6ae4b", 7, 3)
flowers.finish()

bramble = collection("Brombeere")
p = Part(bramble, "Brombeerranken mit Früchten")
for i in range(13):
    a = TAU * i / 13
    end = (0.48 * math.cos(a), 0.48 * math.sin(a), 0.35 + 0.24 * (i % 3))
    p.limb((0, 0, 0.015), end, 0.067, 0.028, "785544", 7)
    p.egg(end, (0.25, 0.25, 0.19), ["50794f", "658658", "7e9d62"][i % 3], 8, 4, a)
    if i % 2 == 0:
        x, y, z = end
        for ox, oy, oz in [(0, 0, 0), (0.07, 0.01, 0.025), (0.035, -0.03, 0.08)]:
            p.egg((x + ox, y - 0.08 + oy, z + 0.13 + oz), (0.068, 0.063, 0.071), "62405e", 8, 4)
p.finish()

tuft = collection("Gras")
p = Part(tuft, "Wiesengras")
p.vertices.extend(
    [(-0.435, -0.435, 0.016), (0.435, -0.435, 0.016), (0.435, 0.435, 0.016), (-0.435, 0.435, 0.016)]
)
p.face((0, 1, 2, 3), "86a65c")
for j in range(7):
    x, y = rng.uniform(-0.31, 0.31), rng.uniform(-0.31, 0.31)
    for k in range(3):
        a = TAU * k / 3 + rng.uniform(-0.6, 0.6)
        dx, dy = math.cos(a), math.sin(a)
        w = rng.uniform(0.064, 0.094)
        h = rng.uniform(0.26, 0.46)
        bend = rng.uniform(0.15, 0.26)
        i = len(p.vertices)
        p.vertices.extend(
            [
                (x - dy * w, y + dx * w, 0.025),
                (x + dy * w, y - dx * w, 0.025),
                (x + dx * 0.045 - dy * w * 0.72, y + dy * 0.045 + dx * w * 0.72, h * 0.54),
                (x + dx * 0.045 + dy * w * 0.72, y + dy * 0.045 - dx * w * 0.72, h * 0.54),
                (x + dx * 0.017, y + dy * 0.017, h * 0.58),
                (x + dx * bend, y + dy * bend, h),
            ]
        )
        dark, light = rng.choice([("71984f", "a4bd67"), ("85a954", "bdd077"), ("799e54", "abc269")])
        p.face((i, i + 2, i + 4), light)
        p.face((i, i + 4, i + 1), dark)
        p.face((i + 1, i + 4, i + 3), dark)
        p.face((i + 2, i + 5, i + 4), light)
        p.face((i + 4, i + 5, i + 3), dark)
p.finish()

sheep = animal(False)
goat = animal(True)
for group, filename in [
    (garden, "orchard"),
    (bramble, "bramble"),
    (tuft, "grass"),
    (sheep, "sheep"),
    (goat, "goat"),
]:
    # Export a single draw mesh. The named pieces stay editable in the .blend file.
    bpy.ops.object.select_all(action="DESELECT")
    copies = []
    for original in group.objects:
        copy = original.copy()
        copy.data = original.data.copy()
        scene.collection.objects.link(copy)
        copy.select_set(True)
        copies.append(copy)
    bpy.context.view_layer.objects.active = copies[0]
    bpy.ops.object.join()
    merged = bpy.context.view_layer.objects.active
    merged.name = filename
    bpy.ops.export_scene.gltf(
        filepath=str(OUT / (filename + ".glb")),
        export_format="GLB",
        use_selection=True,
        export_yup=True,
        export_cameras=False,
        export_lights=False,
    )
    bpy.data.objects.remove(merged, do_unlink=True)
for group in (bramble, tuft, sheep, goat):
    scene.collection.children.unlink(group)
display = collection("Aufstellung")


def instance(group, x, y, angle=0):
    obj = bpy.data.objects.new(group.name, None)
    display.objects.link(obj)
    obj.instance_type = "COLLECTION"
    obj.instance_collection = group
    obj.location = (x, y, 0.025)
    obj.rotation_euler.z = angle


instance(sheep, -5.8, -1.5, -0.35)
instance(goat, -2.05, 0.5, 0.5)
for y in (-0.92, 0, 0.92):
    instance(bramble, 0, y, y)
instance(tuft, -4.1, -1.6)
for screen in bpy.data.screens:
    for area in screen.areas:
        if area.type == "VIEW_3D":
            space = area.spaces.active
            space.shading.color_type = "VERTEX"
            space.overlay.show_overlays = False
            space.region_3d.view_distance = 23
            space.region_3d.view_rotation = Vector((0, 0.67, -0.75)).to_track_quat("-Z", "Y")
            space.region_3d.view_perspective = "ORTHO"
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(ROOT / "art" / "Obstwiese.blend"), compress=True)
