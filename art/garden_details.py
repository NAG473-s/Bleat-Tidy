"""Paint the turf and dress the five garden boundaries for the gameplay camera."""

import math
import random
from itertools import pairwise

from mesh_parts import Part, linear

TURF = {
    "orchard": ("86a569", "b6c97b"),
    "vicarage": ("789e72", "b3c58a"),
    "allotment": ("829e63", "b5bd77"),
    "palace_park": ("6e9a72", "a3bb7e"),
    "front_garden": ("80a470", "bac784"),
}


def lawn(group, name):
    orchard = name == "orchard"
    w, d, h = (10.72, 6.50, 0.025) if orchard else (10.01, 5.80, 0.003)
    rng = random.Random(307)
    p = Part(group, "Watercolour meadow washes")
    nx, ny = 16, 10
    for j in range(ny + 1):
        for i in range(nx + 1):
            x, y = w * (2 * i / nx - 1), d * (2 * j / ny - 1)
            if 0 < i < nx:
                x += rng.uniform(-0.33, 0.33)
            if 0 < j < ny:
                y += rng.uniform(-0.26, 0.26)
            if i in (0, nx) and j in (0, ny):
                x *= 0.985
                y *= 0.985
            p.vertices.append((x, y, h))
            if i > 0 and j > 0:
                a = j * (nx + 1) + i
                p.face((a - nx - 2, a - nx - 1, a, a - 1), "ffffff")
    obj = p.finish()
    layer = obj.data.color_attributes["Paint"]
    shade, light = (linear(c) for c in TURF[name])
    for loop in obj.data.loops:
        x, y, _ = p.vertices[loop.vertex_index]
        v = (
            0.48
            + 0.20 * math.sin(x * 0.48 + y * 0.31)
            + 0.17 * math.sin(y * 0.95 - x * 0.21)
            + 0.10 * math.cos(x * 1.2 + y * 0.64)
        )
        layer.data[loop.index].color = tuple(a + (b - a) * v for a, b in zip(shade, light))
    p = Part(group, "Exposed stone and roots")
    for i in range(45):
        x = rng.uniform(-w + 0.4, w - 0.4)
        z = rng.uniform(-0.73, -0.22)
        p.egg(
            (x, -d - 0.083, z),
            (rng.uniform(0.06, 0.19), 0.064, rng.uniform(0.028, 0.075)),
            rng.choice(["b28867", "d2aa78", "8e715a"]),
            7,
            3,
        )
    p.finish()


def rosettes(p, x, y, z, colour):
    for i in range(6):
        a = i * 2.39996
        p.egg(
            (x + 0.076 * math.cos(a), y + 0.076 * math.sin(a), z + 0.025 * (i % 2)),
            (0.085, 0.075, 0.065),
            colour,
            7,
            3,
        )
    p.egg((x, y - 0.035, z + 0.04), (0.056, 0.05, 0.056), "edb960", 7, 3)


def dress(group, name):
    lawn(group, name)
    p = Part(group, "Seasonal garden details")
    if name == "orchard":
        # Harvest ladder, resting on the rear apple tree.
        for x in (6.84, 7.36):
            p.limb((x, 3.54, 0.02), (x, 4.23, 2.50), 0.06, 0.046, "ab7246", 7)
        for j in range(7):
            t = (j + 1) / 8
            p.limb(
                (6.82, 3.54 + 0.69 * t, 2.5 * t),
                (7.38, 3.54 + 0.69 * t, 2.5 * t),
                0.046,
                0.048,
                "e4bd7b",
                6,
            )
        for j in range(6):
            x, y = 8.15 + 0.82 * (j % 3) / 2, -4.75 + 0.22 * (j // 3)
            p.egg((x, y, 0.17), (0.11, 0.105, 0.105), "dc7353" if j % 2 else "b54d42", 8, 4)
    elif name == "vicarage":
        # A woven rose arch frames the gravel entrance.
        for side in (-1, 1):
            pts = [
                (-0.2 + side * r, -5.51, z)
                for r, z in [(0.79, 0), (0.79, 1.28), (0.67, 1.62), (0.38, 1.86), (0, 1.97)]
            ]
            for a, b in pairwise(pts):
                p.limb(a, b, 0.055, 0.05, "946f51", 7)
            for j in range(10):
                a = j * 1.88
                z = 0.17 + j * 0.18
                x = -0.2 + side * (0.78 - max(0, z - 1.23) * 0.68)
                p.egg(
                    (x + 0.09 * math.sin(a), -5.50 + 0.06 * math.cos(a), z),
                    (0.12, 0.078, 0.115),
                    "537f60",
                    8,
                    4,
                )
                if j % 2:
                    rosettes(p, x, -5.6, z + 0.05, "dc8b83" if j % 3 else "edb2a1")
    elif name == "allotment":
        # Cloches are open at the sides so the rows of seedlings remain legible.
        for x, y in [(0.1, 3.7), (6.8, 3.9)]:
            for dx in (-0.68, 0, 0.68):
                arc = [
                    (x + dx, y + 0.52 * math.cos(a * math.pi / 6), 0.17 + 0.77 * math.sin(a * math.pi / 6))
                    for a in range(7)
                ]
                for a, b in pairwise(arc):
                    p.limb(a, b, 0.035, 0.035, "85a6a0", 6)
            p.limb((x - 0.72, y, 0.94), (x + 0.72, y, 0.94), 0.038, 0.038, "e0c799", 6)
            for dx in (-0.47, -0.15, 0.17, 0.49):
                for dy in (-0.19, 0.19):
                    for j in range(3):
                        a = 2.094 * j
                        p.egg(
                            (x + dx + 0.065 * math.cos(a), y + dy + 0.065 * math.sin(a), 0.25),
                            (0.115, 0.087, 0.089),
                            ["477c59", "80aa69", "a1b969"][j],
                            7,
                            4,
                            a,
                        )
    elif name == "palace_park":
        for x in (-8.9, 8.9):
            for y in (-5.08, 5.08):
                for z1, z2, r1, r2 in [
                    (0, 0.13, 0.30, 0.32),
                    (0.13, 0.39, 0.18, 0.15),
                    (0.39, 0.61, 0.18, 0.33),
                    (0.61, 0.68, 0.34, 0.36),
                ]:
                    p.limb((x, y, z1), (x, y, z2), r1, r2, "ddccac", 12)
                p.limb((x, y, 0.66), (x, y, 1.1), 0.072, 0.061, "94734e", 8)
                for z, r, h, c in [
                    (1.08, 0.38, 0.38, "547e5e"),
                    (1.49, 0.28, 0.35, "709165"),
                    (1.82, 0.18, 0.28, "93ab74"),
                ]:
                    p.egg((x, y, z), (r, r, h), c, 10, 5)
    else:
        # Scalloped canvas over the cottage door, plus two planted flower boxes.
        for j in range(9):
            x = (j - 4) * 0.22
            c = "b75d4e" if j % 2 else "f3daaa"
            p.limb((x, 5.0, 1.97), (x, 4.46, 1.75), 0.148, 0.148, c, 4)
            p.egg((x, 4.44, 1.73), (0.112, 0.055, 0.105), c, 8, 4)
        for x in (-2.43, 2.43):
            p.board((x, 4.78, 0.79), (1.4, 0.33, 0.23), "b77752")
            for j in range(5):
                px = x - 0.56 + j * 0.28
                p.egg((px, 4.78, 0.96), (0.18, 0.15, 0.13), "5a8766", 8, 4)
                rosettes(p, px, 4.69, 1.03, "e09284" if j % 2 else "f1b58b")
    p.finish()


def tabletop(group):
    """An oak worktable and a woven, double-striped cloth beneath the village dioramas."""
    rng = random.Random(1603)
    wood = Part(group, "Oak boards and grain")

    def ribbon(part, points, width, colour):
        first = len(part.vertices)
        for i, (x, y, z) in enumerate(points):
            a = points[max(0, i - 1)]
            b = points[min(i + 1, len(points) - 1)]
            dx, dy = b[0] - a[0], b[1] - a[1]
            k = 0.5 * width / math.hypot(dx, dy)
            part.vertices.extend(((x - dy * k, y + dx * k, z), (x + dy * k, y - dx * k, z)))
            if i:
                j = first + i * 2
                part.face((j - 2, j - 1, j + 1, j), colour)

    wood.board((0, 0, -0.15), (250, 250, 0.2), "b09c7f")
    oak = ["c3aa82", "ceb68d", "c6ad85", "d2ba92", "c9ae86"]
    for row in range(-6, 7):
        y = row * 2.45
        wood.board((0, y, -0.035), (64, 2.435, 0.07), oak[row % len(oak)], 0.045)
        for _ in range(10):
            x = rng.uniform(-20, 17)
            cy = y + rng.uniform(-1.05, 1.05)
            length = rng.uniform(2.4, 8)
            phase = rng.random() * math.tau
            points = [
                (x + length * i / 9, cy + 0.046 * math.sin(phase + i * 0.54) + 0.011 * i, 0.002)
                for i in range(10)
            ]
            ribbon(wood, points, rng.uniform(0.014, 0.030), rng.choice(["bea47f", "d9bf96", "c4a982"]))
    wood.finish()

    cloth = Part(group, "Linen with a woven selvedge")
    w, d = 11.84, 7.64

    def outline(inset, h):
        pts = []
        radius = 0.43
        for sx, sy, angle in ((1, 1, 0), (-1, 1, 90), (-1, -1, 180), (1, -1, 270)):
            cx, cy = sx * (w - inset - radius), sy * (d - inset - radius)
            for k in range(7):
                a = math.radians(angle + 15 * k)
                pts.append((cx + radius * math.cos(a), cy + radius * math.sin(a), h))
        return pts

    # Concentric woven bands share their edges so the hem stays crisp as the camera moves.
    bands = [
        (0, 0.045, "aa987f"),
        (0.044, 0.075, "e2d6b6"),
        (0.16, 0.075, "d9caaa"),
        (0.27, 0.075, "bd9279"),
        (0.34, 0.075, "e7d9bb"),
        (0.49, 0.075, "9fa690"),
        (0.535, 0.075, "e7d9bb"),
        (0.590, 0.075, "b1ae94"),
    ]
    last = []
    for inset, height, colour in bands:
        edge = outline(inset, height)
        base = len(cloth.vertices)
        cloth.vertices.extend(edge)
        ring = list(range(base, base + len(edge)))
        if last:
            for i, a in enumerate(last):
                j = (i + 1) % len(ring)
                cloth.face((a, last[j], ring[j], ring[i]), colour)
        last = ring
    cloth.face(tuple(last), "e9dec2")
    for side in (-1, 1):
        for i in range(-29, 30):
            x = i * 0.37
            ribbon(
                cloth,
                [(x - 0.102, side * (d - 0.092), 0.077), (x + 0.102, side * (d - 0.096), 0.077)],
                0.027,
                "f1e4c6",
            )
        for i in range(-18, 19):
            y = i * 0.37
            ribbon(
                cloth,
                [(side * (w - 0.094), y - 0.102, 0.077), (side * (w - 0.09), y + 0.102, 0.077)],
                0.027,
                "f1e4c6",
            )
    # Scattered slubs follow the warp of the fabric. Keep the centre under the board quiet.
    for _ in range(550):
        x, y = rng.uniform(-w + 0.66, w - 0.66), rng.uniform(-d + 0.66, d - 0.66)
        if abs(x) < 9.7 and abs(y) < 5.5:
            continue
        length = rng.uniform(0.09, 0.43)
        ribbon(
            cloth,
            [(x - length / 2, y, 0.077), (x + length / 2, y + 0.006, 0.077)],
            rng.uniform(0.016, 0.029),
            rng.choice(["ded2b5", "ecdfbf", "e0d4b8"]),
        )
    cloth.finish()


def spray(group):
    p = Part(group, "Rotating broken arcs of water")
    for j in range(5):
        a = j * math.tau / 5
        for k in range(9):

            def point(t, bearing=a):
                r = 0.11 + 0.87 * t
                angle = bearing + 0.22 * t * t
                return (r * math.cos(angle), r * math.sin(angle), 0.27 + 1.6 * t * (1 - t) - 0.23 * t)

            t = k / 9
            p.limb(point(t), point(t + 0.075), 0.011 + 0.005 * t, 0.009, "c4e6d9" if k % 3 else "88c0bb", 5)
    p.finish()


def canopy(p, center, size, seed, apples):
    """Groups of folded leaves break up the outer canopy, with fruit on sunlit boughs."""
    rng = random.Random(seed)
    x, y, z = center
    sx, sy, sz = size
    for i in range(17):
        angle = i * 2.39996 + rng.uniform(-0.17, 0.17)
        lift = rng.uniform(-0.32, 0.90)
        r = math.sqrt(1 - lift * lift)
        cx, cy, cz = x + sx * math.cos(angle) * r, y + sy * math.sin(angle) * r, z + sz * lift
        for j in range(2):
            a = angle + j * 0.86
            dx, dy = math.cos(a), math.sin(a)
            scale = sx * rng.uniform(0.25, 0.39)
            start = len(p.vertices)
            for u, v, h in [
                (0, 0, 0),
                (0.46, -0.31, 0.16),
                (1, 0, 0.24),
                (0.52, 0.30, 0.23),
                (0.48, 0, 0.32),
            ]:
                p.vertices.append(
                    (cx + scale * (dx * u - dy * v), cy + scale * (dy * u + dx * v), cz + scale * h)
                )
            shade, light = rng.choice([("71945d", "a4b873"), ("789760", "b2bd76"), ("638b60", "93ac6d")])
            p.face(tuple(start + k for k in (0, 1, 2, 4)), shade)
            p.face(tuple(start + k for k in (0, 4, 2, 3)), light)
        if i % 6 == 1 and lift > 0.02:
            col = rng.choice(["d56b4a", "cf5844", "e68b51"]) if apples else "d4af62"
            p.egg(
                (cx, cy, cz - 0.045 * sz),
                (0.135 * sx, 0.135 * sx, (0.14 if apples else 0.18) * sx),
                col,
                9,
                5,
            )
            p.limb(
                (cx, cy, cz + 0.043 * sx),
                (cx + 0.02 * sx, cy, cz + 0.13 * sx),
                0.012 * sx,
                0.009 * sx,
                "805f43",
                5,
            )
