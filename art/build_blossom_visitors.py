"""Model the flowerbed visitors. Blender -Y is forward, and one unit is one game metre."""

import math
import sys
from pathlib import Path

import bpy
from mathutils import Vector

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
from flower_cuttings import make_cuttings
from mesh_parts import TAU, Part, export_model, linear

# Outlines in a wing's own plane, from the hinge around its outside and back.
FORE = [
    (0.01, -0.02),
    (0.32, -0.38),
    (0.76, -0.57),
    (0.96, -0.59),
    (1.0, -0.48),
    (0.94, -0.25),
    (0.82, -0.05),
    (0.65, 0.13),
    (0.35, 0.15),
]
HIND = [
    (0.03, -0.01),
    (0.44, -0.11),
    (0.72, 0.07),
    (0.78, 0.28),
    (0.69, 0.47),
    (0.52, 0.56),
    (0.34, 0.55),
    (0.16, 0.46),
    (0.04, 0.28),
]
# Top, the colour near the body, fringe, then the underside.
SCALES = {
    "peacock": ("bd512f", "8f3530", "46332e", "59423c"),
    "apollo": ("eee8cb", "c4c6b5", "657075", "c2c2a8"),
    "blue": ("679eda", "477cbd", "ede6d5", "b49a7d"),
}


def face(part, points, colour, reverse=False):
    first = len(part.vertices)
    part.vertices.extend(points)
    ids = list(range(first, first + len(points)))
    part.face(tuple(reversed(ids)) if reverse else tuple(ids), colour)


def oval(x, y, rx, ry, count=12):
    return [(x + rx * math.cos(a * TAU / count), y + ry * math.sin(a * TAU / count)) for a in range(count)]


def wing(p, species, sign, front, span):
    outline = list(FORE if front else HIND)
    if front and species != "peacock":
        # The apollo and common blue have rounder tips than the peacock.
        outline[2:5] = [(0.69, -0.54), (0.88, -0.51), (0.97, -0.39)]
    base, _, rim, underside = SCALES[species]
    cx, cy = (0.53, -0.19) if front else (0.40, 0.24)

    def point(x, y, z):
        return (sign * (0.011 + span * x), span * y, 0.036 + x * 0.032 + (0.010 if front else 0) + z)

    def patch(points, colour, z, bottom=False):
        face(p, [point(x, y, z) for x, y in points], colour, (sign < 0) != bottom)

    def spot(x, y, rx, ry, colour, z, bottom=False):
        patch(oval(x, y, rx, ry), colour, z, bottom)

    border = {"peacock": 0.84, "apollo": 0.90, "blue": 0.91}[species]
    inner = [(cx + (x - cx) * border, cy + (y - cy) * border) for x, y in outline]
    # The border is a ring of scales. Shared-plane wedges colour the upper surface without decals.
    for j, a in enumerate(outline):
        k = (j + 1) % len(outline)
        b, c, d = outline[k], inner[k], inner[j]
        patch([a, b, c, d], rim, 0)
        patch([d, c, (cx, cy)], base, 0)
        face(p, [point(*a, -0.004), point(*b, -0.004), point(*b, 0), point(*a, 0)], rim, sign < 0)
    patch(outline, underside, -0.004, True)

    # The discal cell divides into fine veins which taper before the fringe.
    hub = (0.46, -0.18) if front else (0.34, 0.19)
    vein = {"peacock": "924832", "apollo": "b9bbac", "blue": "5487b9"}[species]
    for end in [hub] + inner[2:7]:
        start = (0.06, 0.0) if end == hub else hub
        dx, dy = end[0] - start[0], end[1] - start[1]
        w = 0.009 / math.hypot(dx, dy)
        patch(
            [(start[0] - dy * w, start[1] + dx * w), (start[0] + dy * w, start[1] - dx * w), end],
            vein,
            0.0007,
        )
    if species == "peacock":
        x, y = (0.76, -0.37) if front else (0.53, 0.345)
        for rx, ry, colour, z in [
            (0.151, 0.144, "eed18a", 0.001),
            (0.117, 0.111, "382f36", 0.002),
            (0.076, 0.079, "647ba6", 0.003),
            (0.037, 0.044, "c4dfdf", 0.004),
        ]:
            spot(x, y, rx, ry, colour, z)
        if not front:
            for x, y in [(0.23, 0.42), (0.38, 0.48), (0.61, 0.42)]:
                spot(x, y, 0.025, 0.018, "e3af67", 0.0015)
        if front:
            for x, y in [(0.38, -0.34), (0.51, -0.405)]:
                spot(x + 0.065, y - 0.041, 0.038, 0.017, "e9c182", 0.0015)
                patch([(x - 0.049, y), (x + 0.032, y - 0.038), (x + 0.106, y + 0.052)], "382f32", 0.002)
        patch([(0.12, 0.015), (0.51, cy), (0.59, cy - 0.012), (0.23, -0.012)], "87563c", -0.005, True)
    elif species == "apollo":
        if front:
            for x, y, rx, ry in [
                (0.40, -0.22, 0.09, 0.085),
                (0.65, -0.34, 0.074, 0.067),
                (0.81, -0.14, 0.056, 0.047),
            ]:
                spot(x, y, rx, ry, "363d3e", 0.002)
        else:
            for x, y in [(0.57, 0.32), (0.32, 0.42)]:
                for bottom in (False, True):
                    for i, (r, colour) in enumerate(
                        [(0.104, "393b3b"), (0.079, "c84c43"), (0.030, "f1dec0")]
                    ):
                        z = 0.001 * (i + 1)
                        spot(x, y, r, r * 0.91, colour, -0.004 - z if bottom else z, bottom)
    else:
        for i in range(2, 6):
            a, b = inner[i], inner[i + 1]
            inside = [(cx + (x - cx) * 0.93, cy + (y - cy) * 0.93) for x, y in [b, a]]
            patch([a, b, *inside], "475877", 0.0012)
        for x, y in (
            [(0.39, -0.21), (0.64, -0.31), (0.77, -0.12)]
            if front
            else [(0.26, 0.27), (0.50, 0.20), (0.59, 0.32)]
        ):
            spot(x, y, 0.056, 0.046, "f4e3bf", -0.005, True)
            spot(x, y, 0.025, 0.025, "49423d", -0.006, True)
        if not front:
            for x, y in [(0.63, 0.39), (0.48, 0.47), (0.32, 0.46)]:
                spot(x, y, 0.048, 0.031, "dd8d46", -0.005, True)


def butterfly(group, name, species, span):
    p = Part(group, name)
    p.egg((0, 0.025, 0.030), (0.015, 0.069, 0.015), "57443b", 9, 5)
    p.egg((0, -0.023, 0.036), (0.022, 0.043, 0.025), "504036", 10, 5)
    p.egg((0, -0.061, 0.040), (0.019, 0.021, 0.019), "342e2a", 9, 5)
    wings = []
    for side in (-1, 1):
        for y in [-0.038, -0.012, 0.015]:
            p.limb((0, y, 0.023), (side * 0.027, y - 0.016, 0), 0.003, 0.001, "594b43", 5)
        end = (side * 0.043, -0.119, 0.077)
        p.limb((side * 0.010, -0.066, 0.045), end, 0.003, 0.002, "41352e", 5)
        p.egg(end, (0.005, 0.008, 0.005), "e1b378", 7, 3)
        start = len(p.vertices)
        for front in (False, True):
            wing(p, species, side, front, span)
        wings.append((side, range(start, len(p.vertices))))
    obj = p.finish()
    # Scales deepen gradually towards the wing hinge. The borders, eyespots and veins stay crisp.
    top, shadow = map(linear, SCALES[species][:2])
    paint = obj.data.color_attributes["Paint"]
    for polygon, colour in zip(obj.data.polygons, p.colours):
        if colour != SCALES[species][0]:
            continue
        for loop in polygon.loop_indices:
            x = abs(obj.data.vertices[obj.data.loops[loop].vertex_index].co.x)
            t = min(1.0, x / (0.76 * span))
            paint.data[loop].color = tuple(a + (b - a) * t for a, b in zip(shadow, top))
    obj.shape_key_add(name="Basis")
    for title, angle in [("Upstroke", 69), ("Downstroke", -24)]:
        key = obj.shape_key_add(name=title)
        a = math.radians(angle)
        for side, indices in wings:
            for i in indices:
                x, y, z = p.vertices[i]
                reach, rise = side * x - 0.011, z - 0.036
                key.data[i].co = (
                    side * (0.011 + reach * math.cos(a) - rise * math.sin(a)),
                    y,
                    0.036 + reach * math.sin(a) + rise * math.cos(a),
                )
    return obj


def feather(p, a, end, width, colour, quill):
    start, tip = Vector(a), Vector(end)
    run = tip - start
    across = Vector((-run.y, run.x, 0)).normalized() * width
    mid = start + 0.49 * run
    ridge = mid + Vector((0, 0, 0.008))
    left, right = mid + across, mid - across
    for polygon, paint in [
        ([start, right, ridge], colour),
        ([right, tip, ridge], colour),
        ([start, ridge, left], quill),
        ([ridge, tip, left], quill),
    ]:
        if (polygon[1] - polygon[0]).cross(polygon[2] - polygon[0]).z < 0:
            polygon.reverse()
        face(p, polygon, paint)
        face(p, [pt - Vector((0, 0, 0.003)) for pt in polygon], colour, True)


def robin(group):
    p = Part(group, "04 European robin")
    p.egg((0, 0.016, 0.160), (0.092, 0.124, 0.095), "8d8771", 14, 8)
    p.egg((0, -0.039, 0.147), (0.084, 0.082, 0.075), "d9c9ad", 14, 7)
    p.egg((0, -0.065, 0.224), (0.079, 0.082, 0.081), "736f58", 14, 8)
    p.egg((0, -0.099, 0.199), (0.073, 0.065, 0.073), "d17b43", 14, 8)
    p.egg((0, -0.093, 0.168), (0.068, 0.054, 0.052), "c87240", 12, 7)
    p.limb((0, -0.141, 0.218), (0, -0.198, 0.214), 0.017, 0.002, "433d37")
    wings = []
    for side in (-1, 1):
        p.egg((side * 0.066, -0.107, 0.243), (0.012, 0.013, 0.012), "292a28")
        p.egg((side * 0.075, -0.111, 0.247), (0.003, 0.004, 0.003), "f3e7d2", 7, 4)
        foot = (side * 0.044, -0.010, 0.012)
        p.limb((side * 0.040, 0.011, 0.103), foot, 0.006, 0.004, "6c5545")
        for spread in [-0.015, 0.015]:
            p.limb(foot, (foot[0] + spread, -0.046, 0.004), 0.004, 0.002, "755d4a", 5)
        for k in range(2):
            feather(
                p,
                (side * 0.012, 0.086, 0.153),
                (side * (0.017 + k * 0.024), 0.245 - 0.015 * k, 0.148),
                0.020,
                "605d53",
                "77725f",
            )
        start = len(p.vertices)
        for k in range(6):
            feather(
                p,
                (side * (0.048 + k * 0.006), -0.028 + 0.003 * k, 0.215 - k * 0.0023),
                (side * (0.037 + k * 0.011), 0.186 - k * 0.015, 0.152 - k * 0.0065),
                0.026,
                "635e52" if k % 2 else "6f6656",
                "98866a",
            )
        for k in range(4):
            feather(
                p,
                (side * (0.043 + 0.010 * k), -0.057 + k * 0.004, 0.222 - k * 0.004),
                (side * (0.05 + k * 0.014), 0.096 - k * 0.013, 0.185 - k * 0.008),
                0.024,
                "847963",
                "a48e6d",
            )
        wings.append((side, range(start, len(p.vertices))))
    obj = p.finish()
    obj.shape_key_add(name="Basis")
    for title, lift in [("Upstroke", 0.80), ("Downstroke", -0.32)]:
        key = obj.shape_key_add(name=title)
        for side, indices in wings:
            for i in indices:
                x, y, z = p.vertices[i]
                reach = y + 0.050
                key.data[i].co = (
                    side * (0.055 + 0.92 * reach),
                    -0.050 + 0.24 * reach - (side * x - 0.052),
                    z + lift * reach,
                )
    return obj


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    gallery = bpy.context.scene
    gallery.name = "Die Blütenbesucher"
    group = bpy.data.collections.new("Blütenbesucher")
    bpy.context.scene.collection.children.link(group)
    group["game_parts"] = True
    group["game_model"] = "blossom_visitors"
    models = [
        butterfly(group, "01 European peacock", "peacock", 0.258),
        butterfly(group, "02 Mountain apollo", "apollo", 0.285),
        butterfly(group, "03 Common blue", "blue", 0.237),
        robin(group),
    ]
    for obj, (x, y) in zip(models, [(-0.41, 0.32), (0.41, 0.32), (-0.41, -0.32), (0.41, -0.32)]):
        obj.location = (x, y, 0)
    export_model(group, ART.parent / "assets/models/blossom_visitors.glb")
    make_cuttings(ART.parent / "assets/models")
    bpy.context.window.scene = gallery
    for area in bpy.context.screen.areas:
        if area.type == "VIEW_3D":
            space = area.spaces.active
            space.overlay.show_overlays = False
            space.shading.color_type = "VERTEX"
            space.region_3d.view_distance = 1.65
            space.region_3d.view_rotation = Vector((0.2, -0.70, 1.0)).to_track_quat("Z", "Y")
            space.region_3d.view_perspective = "ORTHO"
    bpy.context.preferences.filepaths.save_version = 0
    bpy.ops.wm.save_as_mainfile(filepath=str(ART / "Blumenbeete.blend"), compress=True)


if __name__ == "__main__":
    main()
