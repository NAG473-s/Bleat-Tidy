"""Meshes at lawn-cell scale: frost-tipped grass, winter flowers and wind-packed snow."""

import math
import random

from alm_landscape import poly
from alm_props import blade, stem, vessel
from mesh_parts import Part, TAU

IVORY = "f1f3ea"


def grass(group, kind, variant=0):
    rng = random.Random(4061 + variant + 13 * len(kind))
    p = Part(group, f"{variant + 1:02} Frosted {kind}")
    tall = kind == "tall grass"
    stubble = kind == "stubble"
    for j in range(13 if stubble else 27):
        a = rng.uniform(0, TAU)
        r = math.sqrt(rng.random()) * 0.34
        x, y = r * math.cos(a), r * math.sin(a)
        lean = rng.uniform(0.09, 0.21)
        h = rng.uniform(0.17, 0.35) * (1.70 if tall else 1.0)
        width = rng.uniform(0.017, 0.032)
        if stubble:
            h, lean, a = h * 0.20, lean * 0.71, math.pi / 2 + rng.uniform(-0.67, 0.67)
        tip = (x + math.cos(a) * lean, y + math.sin(a) * lean, h)
        mid = (x + math.cos(a) * lean * 0.32, y + math.sin(a) * lean * 0.32, h * 0.65)
        base = (x, y, 0.004)
        blade(p, base, mid, width, rng.choice(["737d57", "80855c", "919164", "879571"]))
        blade(p, mid, tip, width * 0.60, rng.choice(["b5b39a", "bac4a7", "c7cab1", "aeb49a"]))
        if tall and j % 5 == 1:
            stem(p, [base, mid, tip], [0.012, 0.009, 0.006], "bba47a", 5)
            for k in range(3):
                tx, ty, tz = tip
                p.egg((tx + 0.013 * k, ty, tz + 0.035 * k), (0.018, 0.021, 0.047), "ccb58a", 6, 3)
    if kind == "grass":
        for j in range(5):
            a = TAU * j / 5 + rng.uniform(-0.27, 0.27)
            x, y = 0.16 * math.cos(a), 0.16 * math.sin(a)
            if variant == 0:
                # Broad blue sedge blades below the dry fescue, turned to catch the frost.
                blade(
                    p,
                    (x * 0.35, y * 0.35, 0.006),
                    (x + math.cos(a) * 0.16, y + math.sin(a) * 0.16, 0.19),
                    0.047,
                    "809c86",
                    "6e8d76",
                )
            elif variant == 1 and j < 3:
                tip = (x + 0.038, y, 0.32 + 0.024 * j)
                p.limb((x * 0.55, y * 0.55, 0), tip, 0.009, 0.005, "ab9969", 5)
                for k in range(3):
                    p.egg(
                        (tip[0] + 0.012 * k, tip[1], tip[2] + 0.025 * k),
                        (0.014, 0.019, 0.030),
                        "ccb785",
                        6,
                        3,
                    )
            elif variant == 2:
                for k in range(2):
                    xx, yy = x + 0.087 * k * math.cos(a), y + 0.087 * k * math.sin(a)
                    blade(
                        p, (x * 0.5, y * 0.5, 0.009), (xx, yy, 0.17 + 0.023 * k), 0.030, "88a08a", "73937e"
                    )
                    blade(
                        p,
                        (xx, yy, 0.166 + 0.023 * k),
                        (xx + 0.033 * math.cos(a), yy + 0.033 * math.sin(a), 0.21 + 0.023 * k),
                        0.012,
                        "d2dad0",
                    )
    p.finish()


def flowers(group, key):
    p = Part(group, key)
    rng = random.Random(384 + len(key))
    if key == "winter_heath":
        for j in range(8):
            a = j * 2.3999
            dx, dy = 0.135 * math.cos(a), 0.135 * math.sin(a)
            h = rng.uniform(0.24, 0.38)
            stem(
                p,
                [(0, 0, 0.005), (dx * 0.46, dy * 0.46, 0.14), (dx, dy, h)],
                [0.014, 0.009, 0.004],
                "886f62",
            )
            for k in range(9):
                f = 0.18 + 0.085 * k
                px, py, pz = dx * f, dy * f, h * f
                b = a + k * 2.41
                blade(
                    p,
                    (px, py, pz),
                    (px + 0.055 * math.cos(b), py + 0.055 * math.sin(b), pz + 0.048),
                    0.011,
                    "647b62",
                )
                if k >= 4:
                    xx, yy = px + 0.030 * math.cos(b), py + 0.030 * math.sin(b)
                    vessel(
                        p,
                        (xx, yy, pz),
                        [(-0.030, 0.015), (-0.012, 0.024), (0.011, 0.026), (0.029, 0.012)],
                        ["c382a1", "ae7297", "ce94ab"][j % 3],
                        7,
                    )
                    p.egg((xx, yy, pz - 0.032), (0.010, 0.010, 0.008), "ead3be", 6, 3)
    elif key == "snowdrop":
        for j in range(9):
            a = j * 2.3999
            blade(
                p,
                (0, 0, 0.008),
                (0.15 * math.cos(a), 0.15 * math.sin(a), rng.uniform(0.17, 0.29)),
                0.018,
                "76978a",
                "627f71",
            )
        for j in range(3):
            a = j * 2.3999
            x, y = 0.073 * math.cos(a), 0.073 * math.sin(a)
            h = 0.28 + 0.035 * j
            stem(
                p,
                [
                    (0, 0, 0.01),
                    (x * 0.56, y * 0.56, h * 0.7),
                    (x, y, h),
                    (x + 0.042, y, h + 0.018),
                    (x + 0.067, y, h - 0.018),
                ],
                [0.008, 0.008, 0.006, 0.005, 0.006],
                "718c76",
                6,
            )
            x += 0.067
            p.egg((x, y, h - 0.026), (0.021, 0.020, 0.025), "8d9f71", 8, 4)
            for k in range(3):
                b = a + k * TAU / 3
                dx, dy = math.cos(b), math.sin(b)
                blade(
                    p,
                    (x, y, h - 0.032),
                    (x + 0.060 * dx, y + 0.060 * dy, h - 0.124),
                    0.028,
                    IVORY,
                    "d2e0d7",
                )
                blade(p, (x, y, h - 0.047), (x + 0.032 * dx, y + 0.032 * dy, h - 0.095), 0.017, "faf6e9")
                blade(
                    p,
                    (x + 0.017 * dx, y + 0.017 * dy, h - 0.071),
                    (x + 0.032 * dx, y + 0.032 * dy, h - 0.09),
                    0.009,
                    "87a37c",
                )
    else:
        for i in range(5):
            a = i * 2.3999
            x, y = 0.073 * math.cos(a), 0.073 * math.sin(a)
            p.limb((0, 0, 0.008), (x, y, 0.09), 0.010, 0.007, "687e68", 5)
            for k in [-2, -1, 0, 1, 2]:
                b = a + k * 0.37
                blade(
                    p,
                    (x, y, 0.09),
                    (x + 0.100 * math.cos(b), y + 0.10 * math.sin(b), 0.10 + 0.028 * (2 - abs(k))),
                    0.025,
                    "486b5e",
                    "587a67",
                )
        for i in range(3):
            a = i * 2.3999
            x, y = 0.10 * math.cos(a), 0.10 * math.sin(a)
            z = 0.24 + i * 0.047
            p.limb((0, 0, 0.03), (x, y, z), 0.012, 0.008, "74906f", 6)
            for k in range(5):
                b = a + k * TAU / 5
                dx, dy = math.cos(b), math.sin(b)

                def petal(r, t, h):
                    return (x + dx * r - dy * t, y + dy * r + dx * t, z + h + 0.17 * dy * r)

                for side in (-1, 1):
                    poly(
                        p,
                        [
                            petal(0.01, 0, 0),
                            petal(0.052, side * 0.039, 0.009),
                            petal(0.089, side * 0.035, 0.033),
                            petal(0.102, 0, 0.040),
                            petal(0.060, 0, 0.012),
                        ],
                        "e5dfcd" if side < 0 else "f1e9d7",
                    )
            p.egg((x, y, z + 0.016), (0.025, 0.025, 0.02), "cea64f", 9, 4)
            for k in range(7):
                b = k * TAU / 7
                p.egg(
                    (x + 0.022 * math.cos(b), y + 0.022 * math.sin(b), z + 0.033),
                    (0.007, 0.007, 0.011),
                    "ebc268",
                    6,
                    3,
                )
    p.finish()


def cap(group, variant):
    """The same parametrised boundary on opposite sides lets all three crowns meet exactly."""
    p = Part(group, f"{variant + 1:02} Packed powder")
    half = 0.435
    rings = []
    for factor, z in [(0.96, 0.006), (1, 0.083), (1, 0.175), (0.71, 0.175), (0.32, 0.175)]:
        row = []
        for side in range(4):
            for j in range(6):
                t = j / 6
                x, y = [(-1 + 2 * t, -1), (1, -1 + 2 * t), (1 - 2 * t, 1), (-1, 1 - 2 * t)][side]
                dx = 0.013 * math.sin(math.pi * y) * (1 - abs(x))
                dy = 0.013 * math.sin(math.pi * x) * (1 - abs(y))
                row.append(((half * x + dx) * factor, (half * y + dy) * factor, z))
        rings.append(row)
    for k, (a, b) in enumerate(zip(rings, rings[1:])):
        for j in range(len(a)):
            n = (j + 1) % len(a)
            poly(p, [a[j], a[n], b[n], b[j]], ["afc4ce", "ccdae1", "dce6ea", "dce6ea"][k])
    for j, v in enumerate(rings[-1]):
        poly(p, [v, rings[-1][(j + 1) % 24], (0, 0, 0.175)], "dce6ea")
    obj = p.finish()
    basis = obj.shape_key_add(name="Continuous snowfield")
    # Local Blender -Y is game south. Only exposed borders roll down into the pasture.
    for name, dx, dy in [("East", 1, 0), ("West", -1, 0), ("South", 0, -1), ("North", 0, 1)]:
        rim = obj.shape_key_add(name=name)
        for ref, point in zip(basis.data, rim.data):
            x, y, z = ref.co
            distance = (x * dx + y * dy) / half
            if distance < 0.37:
                continue
            along = (y if dx else x) / half
            blend = min(1, (distance - 0.37) / 0.63)
            dip = blend**1.65 * (0.72 + 0.10 * math.cos(along * 4.8 + variant * 0.79))
            # Shared corners can receive two targets. Divide their displacement between them.
            corner = 1 - 0.46 * max(0, (abs(along) - 0.65) / 0.35)
            point.co.z -= max(0, z - 0.012) * dip * corner
            point.co.x -= dx * blend**3 * (0.052 + 0.035 * math.cos(along * 5 + variant))
            point.co.y -= dy * blend**3 * (0.052 + 0.035 * math.cos(along * 5 + variant))
    obj["rim_order"] = "East, West, South, North"


def snowball(group):
    p = Part(group, "Rolled snow | compact core, spiral tracks and straw")
    p.egg((0, 0, 0), (0.542, 0.544, 0.54), "e0e8e8", 22, 13, 0.18)
    for i in range(99):
        t = i / 99
        a = t * TAU * 3.1
        b = -1.24 + 2.48 * t

        def at(a, b, r):
            return (r * math.sin(b), r * math.cos(b) * math.cos(a), r * math.cos(b) * math.sin(a))

        p.limb(
            at(a, b, 0.537),
            at(a + TAU * 3.1 / 99, b + 2.48 / 99, 0.537),
            0.013,
            0.014,
            ["ccdbe1", "c5d5dc", "d4e0e3"][i // 8 % 3],
            5,
        )
        if i % 7 == 2:
            p.limb(
                at(a + 0.13, b - 0.042, 0.541), at(a + 0.22, b + 0.015, 0.544), 0.010, 0.003, "b99e72", 5
            )
    p.finish()


def hoof_marks(group):
    """Two cloven impressions with torn blades and a powder ridge at the end of the scrape."""
    p = Part(group, "Cloven hoof | two rakes through the powder")
    for toe in [-1, 1]:
        a = toe * 0.028
        ring = [
            (a + toe * x, y, 0.003)
            for x, y in [
                (-0.019, -0.094),
                (0.009, -0.092),
                (0.026, -0.074),
                (0.031, -0.018),
                (0.021, 0.055),
                (-0.003, 0.094),
                (-0.019, 0.044),
                (-0.021, -0.021),
            ]
        ]
        poly(p, ring if toe == 1 else ring[::-1], "776d5c")
        blade(p, (a + toe * 0.018, -0.073, 0.008), (a + toe * 0.013, 0.023, 0.008), 0.013, "938971")
    for j in range(6):
        x = -0.066 + 0.026 * j
        p.egg(
            (x, 0.081 + 0.027 * math.sin(j * 0.68), 0.009),
            (0.022, 0.025, 0.014 + 0.005 * math.sin(j)),
            "c1d0c6",
            7,
            3,
        )
    p.finish()
