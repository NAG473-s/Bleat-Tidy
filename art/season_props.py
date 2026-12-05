"""Orchard fruit, roses and the moving joinery at the summer estate."""

import math

from alm_props import blade, vessel
from mesh_parts import Part, TAU
from season_landscape import hedge_tile
from season_plants import point


def cherries(p, origin, scale):
    x, y, z = origin
    for side in (-1, 1):
        cx = x + side * 0.014 * scale
        p.egg(
            (cx, y, z + 0.016 * scale),
            (0.016 * scale, 0.016 * scale, 0.016 * scale),
            "b64750" if side < 0 else "ce5858",
            9,
            4,
        )
        p.egg(
            (cx - 0.006 * scale, y - 0.010 * scale, z + 0.023 * scale),
            (0.004 * scale, 0.003 * scale, 0.004 * scale),
            "f5a492",
            6,
            3,
        )
        p.limb(
            (cx, y, z + 0.029 * scale),
            (x, y + 0.006 * scale, z + 0.060 * scale),
            0.0020 * scale,
            0.0013 * scale,
            "6c7849",
            5,
        )
    blade(
        p,
        (x, y + 0.005 * scale, z + 0.057 * scale),
        (x + 0.025 * scale, y + 0.012 * scale, z + 0.065 * scale),
        0.007 * scale,
        "709a63",
    )


def cherry_tree(group):
    group["game_parts"] = True
    p = Part(group, "01 Cherry boughs")
    p.limb((0, 0, 0.03), (0.12, -0.08, 2.08), 0.45, 0.26, "755544", 9)
    for k in range(5):
        a = k * TAU / 5 + 0.31
        p.limb(
            (0.06, -0.03, 0.57),
            point((0, 0, 0), a, 0.89, 0.04),
            0.17,
            0.044,
            "856650",
            7,
        )
    fruit = Part(group, "02 Pairs of ripe cherries")
    for k in range(7):
        a = k * TAU / 7 + 0.28
        fork = (0.12, -0.08, 1.70 + 0.17 * (k % 3))
        elbow = point(fork, a, 0.76, 0.66)
        centre = point(elbow, a + 0.17, 0.67, 0.83 + 0.31 * (k % 2))
        p.limb(fork, elbow, 0.20, 0.14, "765846", 8)
        p.limb(elbow, centre, 0.145, 0.067, "94725a", 7)
        p.egg(
            centre, (1.01, 0.90, 0.60), ("688e56", "78a163", "638a5d")[k % 3], 10, 5, a
        )
        for j in range(4):
            direction = a + (j - 1.5) * 0.81
            spray = point(centre, direction, 0.75, 0.17 + 0.14 * math.sin(j + k))
            p.egg(
                spray, (0.48, 0.43, 0.29), ("89a868", "81a16b", "72955d")[j % 3], 8, 4
            )
            # Fruit grows at the tips of visible leaf sprays, some above and some below the silhouette.
            hook = point(spray, direction, 0.38, 0.16 if j % 2 else -0.08)
            p.limb(point(spray, direction, 0.12, 0.08), hook, 0.028, 0.016, "82664d", 5)
            cherries(fruit, (hook[0], hook[1] - 0.038, hook[2] - 0.26), 5.3)
            for side in (-1, 1):
                blade(
                    p,
                    hook,
                    point(hook, direction + side * 0.8, 0.26, 0.07),
                    0.071,
                    "789b61",
                    "a1b677",
                )
    p.egg((0, 0, 4.12), (1.00, 0.97, 0.62), "85a768", 9, 5)
    obj = p.finish()
    fruit.finish()
    obj.shape_key_add(name="Basis")
    shake = obj.shape_key_add(name="Schuetteln")
    for v in shake.data:
        gain = max(0, (v.co.z - 1.10) / 3)
        v.co.x += 0.31 * gain * gain
        v.co.y += 0.10 * gain * math.sin(v.co.x * 2)


def rose(p, x, y, z, size, colors):
    # Three overlapping spirals of broad, rolled petals surround the darker centre.
    for layer, count in enumerate((7, 5, 3)):
        for i in range(count):
            angle = i * TAU / count + layer * 0.73
            r = size * (1.0 - layer * 0.28)
            base = (x, y, z + layer * size * 0.14)
            start = len(p.vertices)
            p.vertices.extend(
                [
                    point(base, angle - 0.58, r * 0.33, 0),
                    point(base, angle - 0.65, r * 0.88, r * 0.38),
                    point(base, angle - 0.28, r * 1.03, r * 0.57),
                    point(base, angle + 0.28, r, r * 0.60),
                    point(base, angle + 0.62, r * 0.81, r * 0.46),
                    point(base, angle + 0.48, r * 0.32, r * 0.08),
                    point(base, angle, r * 0.71, r * 0.34),
                ]
            )
            for idx in range(6):
                tri = (start + idx, start + (idx + 1) % 6, start + 6)
                p.sheet(tri, colors[layer], colors[max(0, layer - 1)])
    p.egg(
        (x, y, z + size * 0.44),
        (size * 0.15, size * 0.16, size * 0.13),
        colors[1],
        7,
        3,
    )


def roses(group):
    group["game_parts"] = True
    for r, colors in enumerate(
        [
            ("b75c6b", "d98489", "efa5a1"),
            ("ca8c5b", "e9ae77", "fad099"),
            ("ac718a", "d69bb0", "efd1ce"),
        ]
    ):
        p = Part(group, f"{r + 1:02} Garden rose")
        for i in range(12):
            a = i * 2.4
            outer = 0.72 if i < 8 else 0.29
            end = point(
                (0, 0, 0), a, outer, 0.50 + 0.13 * (i % 3) + (0.23 if i >= 8 else 0)
            )
            p.limb((0, 0, 0.03), end, 0.055, 0.025, "6d7150", 6)
            p.egg(
                end, (0.31, 0.27, 0.25), ("628860", "799960", "547e5d")[i % 3], 7, 4, a
            )
            for k in (0, 1):
                bud = point(end, a + k * 2.7, 0.11 + 0.059 * k, 0.23 + 0.041 * k)
                rose(p, *bud, 0.27 if k == 0 else 0.17, colors)
        p.finish()


def post(p, x=0):
    p.board((x, 0, 0.133), (0.30, 0.30, 0.266), "c1a982")
    p.board((x, 0, 0.71), (0.19, 0.20, 1.18), "7b8b73")
    p.board((x, 0, 1.29), (0.26, 0.26, 0.09), "e4d6ad")
    vessel(p, (x, 0, 1.335), [(0, 0.138), (0.087, 0.091), (0.12, 0.018)], "c8ab76", 8)


def gate(group):
    p = Part(group, "Larch gate with forged straps")
    for i in range(6):
        x = 0.17 + i * 0.245
        h = 1.09 - 0.13 * math.sin(i * math.pi / 5)
        p.board(
            (x, 0, 0.17 + h / 2),
            (0.155, 0.105, h),
            "a3b19a" if i % 2 else "b6be9d",
            0.025,
        )
        vessel(p, (x, 0, h + 0.17), [(0, 0.084), (0.082, 0.010)], "ddd3ac", 4)
    for z in (0.38, 0.91):
        p.board((0.80, -0.055, z), (1.6, 0.096, 0.105), "789079", 0.02)
        p.board((0.18, -0.116, z), (0.34, 0.034, 0.054), "58675f")
        p.limb((0, -0.045, z - 0.072), (0, -0.045, z + 0.072), 0.049, 0.049, "59655c")
    p.limb((0.08, 0.06, 0.27), (1.52, 0.06, 0.98), 0.067, 0.067, "9cac8d", 5)
    p.board((1.49, -0.105, 0.78), (0.22, 0.064, 0.045), "d4ad65")
    p.finish()


def pressure_plate(group):
    group["game_parts"] = True
    p = Part(group, "01 Stone treadle")
    vessel(p, (0, 0, 0), [(0, 0.53), (0.045, 0.59), (0.075, 0.57)], "b39c79", 12)
    start = len(p.vertices)
    vessel(p, (0, 0, 0), [(0.066, 0.48), (0.136, 0.48), (0.155, 0.43)], "a3ada0", 12)
    for side in (-1, 1):
        p.egg((0.115 * side, 0.02, 0.157), (0.079, 0.126, 0.012), "d5b86f", 8, 3)
    obj = p.finish()
    obj.shape_key_add(name="Basis")
    shape = obj.shape_key_add(name="Gedrueckt")
    for i in range(start, len(shape.data)):
        shape.data[i].co.z -= 0.066
    p = Part(group, "02 Forged chain")
    for i in range(8):
        x = i * 0.14 + 0.055
        last = None
        for k in range(9):
            a = k * TAU / 8
            loc = (
                x + 0.088 * math.cos(a),
                0.045 * math.sin(a) * (0.45 if i % 2 else 1),
                0.073 + 0.038 * math.sin(a) * (1 if i % 2 else 0.25),
            )
            if last:
                p.limb(last, loc, 0.012, 0.012, "827553" if i % 2 else "b19668", 5)
            last = loc
    p.finish()


def seesaw(group):
    group["game_parts"] = True
    p = Part(group, "01 Pivot stand")
    for y in (-0.24, 0.24):
        for x in (-0.42, 0.42):
            p.limb((x, y, 0.04), (0, y, 0.79), 0.106, 0.084, "779382", 6)
        p.board((0, y, 0.20), (0.88, 0.16, 0.13), "c6a579")
    p.limb((0, -0.37, 0.79), (0, 0.37, 0.79), 0.098, 0.098, "b49465", 8)
    p.finish()
    p = Part(group, "02 Rocking plank")
    for i in (-1, 0, 1):
        p.board(
            (0, i * 0.16, 0),
            (3.60, 0.15, 0.13),
            ("c7a375", "ddbb83", "cfa676")[i + 1],
            0.027,
        )
    for side, col in [(-1, "d58c78"), (1, "71a3a0")]:
        p.board((side * 1.50, 0, 0.08), (0.44, 0.51, 0.045), col, 0.04)
        for y in (-0.16, 0.16):
            p.limb(
                (side * 1.15, y, 0.06), (side * 1.15, y, 0.30), 0.032, 0.032, "728472"
            )
        p.limb(
            (side * 1.15, -0.16, 0.30),
            (side * 1.15, 0.16, 0.30),
            0.042,
            0.042,
            "d4ad71",
        )
    p.finish()


def props(make):
    cherry_tree(make("cherry_tree"))
    p = Part(make("cherry"), "Twin cherries and stalk")
    cherries(p, (0, 0, 0), 1.0)
    p.finish()
    roses(make("rose_bush"))
    gate(make("swing_gate"))
    p = Part(make("gate_post"), "Gatepost with stone foot and cap")
    post(p)
    p.finish()
    pressure_plate(make("pressure_plate"))
    seesaw(make("seesaw"))
    p = Part(make("hedge"), "Clipped hornbeam")
    hedge_tile(p, 0, 0, 1.0, 0.50, 1.80)
    p.finish()
