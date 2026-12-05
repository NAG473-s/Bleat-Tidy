"""Architecture, terrain and layout empties for five alpine pastures."""

import math
import random
from collections import Counter
from itertools import pairwise

from alm_props import blade, brass_bell, daisy, empty
from mesh_parts import TAU, Part, water_patch
from orchard_foliage import conifer_tip

SKY = "bbd9e0"
ROCK = ["839290", "909b97", "899593", "a2aba0", "a9ada2", "778686"]
TIMBER = ["a57b55", "b58c61", "98714e", "c19b6b"]


def poly(p, verts, colour):
    start = len(p.vertices)
    p.vertices.extend(verts)
    p.face(tuple(range(start, start + len(verts))), colour)


def outcrop(p, x, y, rx, ry, h, rng, base=0):
    n = 8
    angle = rng.random() * TAU
    rings = []
    contour = [rng.uniform(0.86, 1.05) for _ in range(n)]
    for scale, z, drift in [
        (1, -0.04, 0),
        (0.93, h * 0.42, 0.015),
        (0.64, h * 0.82, 0.08),
        (0.30, h, 0.13),
    ]:
        rings.append(
            [
                (
                    x + rx * (scale * contour[i] * math.cos(angle + i * TAU / n) + drift),
                    y + ry * scale * contour[i] * math.sin(angle + i * TAU / n),
                    base + z + (rng.uniform(-0.06, 0.06) * h if z > 0 else 0),
                )
                for i in range(n)
            ]
        )
    for k in range(3):
        for i in range(n):
            j = (i + 1) % n
            col = ROCK[(i + k * 2) % len(ROCK)]
            poly(p, [rings[k][i], rings[k][j], rings[k + 1][j]], col)
            poly(
                p, [rings[k][i], rings[k + 1][j], rings[k + 1][i]], rng.choice(ROCK) if k < 2 else "b1b8a6"
            )
    poly(p, rings[-1], "afb8a6")



def larch(p, x, y, s, rng, base=0, distant=False):
    p.limb((x, y, base), (x + 0.033 * s, y, base + 3.46 * s), 0.16 * s, 0.028 * s, "8d6950")
    layers = 4 if distant else 6
    for k in range(layers):
        t = k / (layers - 1)
        z = base + s * (0.64 + t * 2.15)
        r = s * (0.87 - 0.54 * t)
        length = s * (1.12 - 0.47 * t)
        n = 8 if distant else 10
        angle = (k % 2) * 0.39
        dx = 0.048 * s * math.sin(1.7 * k)
        light = ["59805f", "628866", "739775", "86a47a", "98ad7e", "a0b982"]
        dark = ["45715d", "4c7760", "547f63", "628968", "739875", "82a079"]
        for i in range(n):
            a = angle + TAU * i / n
            b = a + TAU / n
            mid = (a + b) / 2
            v0 = (x + dx + r * 0.75 * math.cos(a), y + r * 0.75 * math.sin(a), z + s * 0.08)
            v1 = (x + dx + r * math.cos(mid), y + r * math.sin(mid), z + s * rng.uniform(-0.10, 0.01))
            v2 = (x + dx + r * 0.75 * math.cos(b), y + r * 0.75 * math.sin(b), z + s * 0.08)
            peak = (x + dx, y, z + length)
            poly(p, [v0, v1, peak], dark[round(t * 5)])
            poly(p, [v1, v2, peak], light[round(t * 5)])
            poly(p, [v2, v1, v0, (x + dx, y, z + 0.13 * s)], dark[round(t * 5)])
            if not distant and i % 2 == k % 2:
                conifer_tip(p, v1, mid, s*(.34-.031*k))
            if not distant and k < 3 and i % 3 == 0:
                p.limb((x, y, z + 0.3 * s), v1, 0.045 * s, 0.016 * s, "846a4f")


def fence(p, x1, z1, x2, z2, rng):
    dx = x2 - x1
    dy = z1 - z2
    length = math.hypot(dx, dy)
    count = max(1, round(length / 2.36))

    def at(t, h):
        return (x1 + dx * t, -z1 + dy * t, h)

    for k in range(count + 1):
        x, y, _ = at(k / count, 0)
        h = rng.uniform(0.66, 0.80)
        p.limb((x, y, -0.035), (x + 0.026, y + 0.013, h), 0.095, 0.079, "9a7958", 6)
        p.limb(
            (x + 0.026, y + 0.013, h - 0.035), (x + 0.03, y + 0.016, h + 0.052), 0.081, 0.048, "c5a27a", 6
        )
    for k in range(count):
        a = (k + 0.025) / count
        b = (k + 0.975) / count
        p.limb(at(a, 0.17), at(b, 0.59), 0.051, 0.045, rng.choice(TIMBER), 5)
        p.limb(at(a, 0.59), at(b, 0.17), 0.047, 0.048, rng.choice(TIMBER), 5)
        # Dark nail heads articulate the crossings in the closer camera.
        x, y, z = at((k + 0.5) / count, 0.38)
        p.egg((x, y - 0.034, z), (0.041, 0.045, 0.042), "756444", 6, 3)


def gate(p, x, z, festive=False):
    y = -z
    if not festive:
        # An open field gate meets the festival arch without sharing its faces.
        for side in (-1, 1):
            sx = x + side * 1.04
            p.board((sx, y + 0.13, 0.45), (0.16, 0.18, 0.90), "a6825d")
            p.board((sx, y + 0.13, 0.89), (0.20, 0.22, 0.07), "d1af82")
            p.limb((sx, y + 0.14, 0.70), (sx + side * 0.92, y + 0.24, 0.70), 0.046, 0.043, "ba956d", 6)
        return
    for side in (-1, 1):
        sx = x + side * 1.17
        p.board((sx, y, 0.70), (0.21, 0.25, 1.40), "9c7352")
        p.board((sx, y, 1.40), (0.29, 0.30, 0.095), "d1a878")
        p.limb((sx, y, 0.93), (x + side * 0.77, y, 1.55), 0.072, 0.075, "b28b63", 6)
    p.limb((x - 1.42, y, 1.51), (x + 1.42, y, 1.55), 0.116, 0.098, "aa8058", 7)
    if festive:
        for i in range(24):
            dx = -1.24 + i * 0.108
            h = 1.48 - 0.19 * math.cos(math.pi * dx / 2.48)
            p.limb(
                (x + dx, y - 0.076, h),
                (x + dx + 0.10, y - 0.083, h + 0.010 * dx),
                0.031,
                0.031,
                "4c744c",
                6,
            )
            blade(p, (x + dx, y - 0.08, h), (x + dx + 0.08, y - 0.11, h + 0.10), 0.026, "618a59")
            if i % 3 == 0:
                daisy(
                    p,
                    (x + dx, y - 0.116, h + 0.019),
                    0.073,
                    ["e2af55", "ca6764", "ece2bc", "8d8ebc"][i // 3 % 4],
                )
        for dx in (-1.18, 1.18):
            for i, c in enumerate(("b75255", "e3b857", "83a59c")):
                p.limb(
                    (x + dx + i * 0.033, y - 0.085, 1.43),
                    (x + dx - 0.09 + i * 0.07, y - 0.12, 1.04 + 0.06 * i),
                    0.024,
                    0.016,
                    c,
                    4,
                )


def ground(p, m, rng):
    w, d = m.half
    for z, h, edge, col in [
        (-0.56, 0.54, 0.07, "8f7560"),
        (-0.28, 0.24, 0.14, "b49b77"),
        (-0.135, 0.24, 0.20, "78906c"),
    ]:
        p.board((0, 0, z), (2 * w + edge, 2 * d + edge, h), col, 0.25)
    # Broad, low-contrast facets keep the grass blades and the mown stripes legible.
    nx, nz = round(w / 2), round(d / 1.7)
    points = []
    for j in range(nz + 1):
        row = []
        for i in range(nx + 1):
            x = -w + i * 2 * w / nx
            y = -d + j * 2 * d / nz
            if 0 < i < nx and 0 < j < nz:
                x += rng.uniform(-0.75, 0.75)
                y += rng.uniform(-0.6, 0.6)
            row.append((x, y, 0))
        points.append(row)
    greens = ["80a575", "85a978", "80a274", "85a979", "83a577", "87aa78", "7fa476"]
    for j in range(nz):
        for i in range(nx):
            a, b, c, e = points[j][i], points[j][i + 1], points[j + 1][i + 1], points[j + 1][i]
            for tri in ((a, b, c), (a, c, e)):
                poly(p, tri, rng.choice(greens))


def pasture_edges(group, m, seed):
    """The unfenced slope below each pasture, with low scree on the camera side."""
    w, d = m.half
    rng = random.Random(seed)
    p = Part(group, "Scree, turf ledges and larches beyond the fence")
    rim = []
    corners = [(-w, -d), (w, -d), (w, d), (-w, d), (-w, -d)]
    for (x, y), (xx, yy) in pairwise(corners):
        count = math.ceil(math.hypot(xx - x, yy - y) / 1.30)
        for i in range(count):
            rim.append((x + (xx - x) * i / count, y + (yy - y) * i / count))
    strips = [(-0.03, -0.20), (0.36, -0.31), (1.02, -0.48), (2.15, -0.59), (3.8, -0.81), (6, -1.15)]
    colours = [
        ("8b9977", "94a27a", "a3a686"),
        ("9cab86", "92a383", "9ea885"),
        ("9dac88", "a3af8f", "a4b292"),
        ("a2b292", "a4b495", "9eae8f"),
        ("9caf92", "9caf92", "9caf92"),
    ]
    rings = []
    for band, (inset, h) in enumerate(strips):
        ring = []
        for x, y in rim:
            wave = math.sin(x * 0.72 + y * 0.4 + seed) * 0.10 + math.cos(y * 1.6 - x * 0.39) * 0.07
            warp = wave * min(inset, 1) if inset > 0 else 0
            ring.append(
                (
                    x * (1 + (inset + warp) / w),
                    y * (1 + (inset + warp) / d),
                    h + wave * (0.45 if band else 0.15),
                )
            )
        rings.append(ring)
    sedges = random.Random(seed + 1)
    for k, (inner, outer) in enumerate(pairwise(rings)):
        for i, a in enumerate(inner):
            j = (i + 1) % len(rim)
            poly(p, [a, outer[i], outer[j]], rng.choice(colours[k]))
            poly(p, [a, outer[j], inner[j]], rng.choice(colours[k]))
            if k not in (1, 2, 3) or sedges.random() > 0.42:
                continue
            # Anchor wiry tufts in a face of the scree, below the mowable band of grass.
            b, c = outer[i], outer[j]
            x, y, h = (0.32 * u + 0.38 * v + 0.30 * t for u, v, t in zip(a, b, c))
            if m.river and abs(y) > d and abs(x - m.river[0 if y > 0 else -1][2]) < 2.4:
                continue
            for _ in range(6):
                turn = sedges.random() * TAU
                size = sedges.uniform(0.13, 0.29)
                tip = (x + size * math.cos(turn), y + size * math.sin(turn), h + size * 0.94)
                blade(p, (x, y, h - 0.012), tip, size * 0.13, "8e9b71", "acaf7e")

    # Cast rock spurs into the slope. Keep the parade gate and both stream mouths open.
    for side in (-1, 1):
        for i in range(7):
            y = (i - 3) * d / 3.3 + rng.uniform(-0.45, 0.45)
            x = side * (w + rng.uniform(0.85, 2.4))
            r = rng.uniform(0.28, 0.65)
            outcrop(p, x, y, r * 1.18, r * 0.82, r * 0.61, rng, base=-0.47)
            if i % 2 == 0:
                larch(
                    p,
                    x + side * rng.uniform(0.74, 1.22),
                    y + 0.38,
                    rng.uniform(0.46, 0.69),
                    rng,
                    -0.66,
                    True,
                )
        for i in range(10):
            x = (i - 4.5) * (2 * w / 10) + rng.uniform(-0.47, 0.47)
            if m.river and abs(x - m.river[0 if side > 0 else -1][2]) < 2.6:
                continue
            if m.exit_gate and side < 0 and abs(x - m.exit_gate[0]) < 2.5:
                continue
            y = side * (d + rng.uniform(1.05, 2.9))
            r = rng.uniform(0.23, 0.58)
            outcrop(p, x, y, r * 1.4, r, r * 0.75, rng, base=-0.57)
            if side > 0 and i % 3 != 1:
                larch(p, x + 0.51, y + 1.12, rng.uniform(0.46, 0.73), rng, -0.70, True)
                larch(p, x - 0.62, y + 1.65, rng.uniform(0.30, 0.46), rng, -0.77, True)
    p.finish()


def stream_outlet(p, group, m, side):
    # The channel continues over the edge of the diorama and descends onto the scree.
    _, _, cx, r, _ = m.river[0 if side == 1 else -1]
    d = m.half[1]
    sections = [
        (0, 0.014),
        (0.14, 0.014),
        (0.22, -0.07),
        (0.48, -0.17),
        (0.97, -0.26),
        (1.7, -0.36),
        (2.7, -0.45),
        (3.9, -0.60),
        (5.4, -0.78),
        (6.9, -1.08),
    ]
    rows = []
    for dist, ground_h in sections:
        # A spring feeds the back of the pasture. At the front the water falls with the terrain.
        h = 0.014 + dist * 0.075 if side > 0 else ground_h
        x = cx + 0.10 * dist + 0.31 * math.sin(dist * 0.69)
        y = side * (d + dist)
        width = r * (1 + 0.11 * math.sin(dist * 1.23))
        rows.append(
            [
                (x + k * width, y, h + lift)
                for k, lift in [
                    (-1.35 - max(0, h - ground_h) * 0.65, ground_h - h - 0.18),
                    (-1.07, 0.008),
                    (-0.86, 0),
                    (-0.34, 0),
                    (0.46, 0),
                    (0.86, 0),
                    (1.07, 0.008),
                    (1.35 + max(0, h - ground_h) * 0.65, ground_h - h - 0.18),
                ]
            ]
        )
    for i, (a, b) in enumerate(pairwise(rows)):
        for k, col in enumerate(("9aa689", "a6b6a0", "7daea6", "5b979b", "6da6a5", "a3b8a5", "99a786")):
            quad = (a[k], a[k + 1], b[k + 1], b[k])
            poly(p, quad if side > 0 else quad[::-1], col)
        if 2 <= i <= 7:
            x, y, h = a[3]
            xx, yy, hh = b[3]
            centre = ((x + xx) / 2 + 0.32 * r, (y + yy) / 2, (h + hh) / 2 + 0.012)
            water_patch(
                group,
                f"Stroemung.Ufer.{side}.{i}.{m.file}",
                centre,
                (0.65 * r, 0.49 * math.hypot(yy - y, hh - h)),
                math.atan((hh - h) / (yy - y)),
            )
        if i in (0, 2, 4, 6):
            # A pale line of foam breaks at each lip.
            point = a[3]
            x, y, h = point
            foam = [
                (x, y, h + 0.01),
                (x + 0.27 * r, y + side * 0.028, h + 0.01),
                (x + 0.56 * r, y, h + 0.01),
                (x + 0.20 * r, y - side * 0.04, h + 0.01),
            ]
            poly(p, foam if side < 0 else foam[::-1], "c6d9c7")
    if side > 0:
        # The creek emerges between two boulders above the far bank.
        x, y, _ = rows[-1][3]
        stone = random.Random(427 + int(d))
        outcrop(p, x + 0.67 * r, y + 0.34, 1.18 * r, 1.05, 2.18, stone, base=-1.24)
        outcrop(p, x - 0.74 * r, y + 0.08, 0.83 * r, 0.86, 1.92, stone, base=-1.18)


def chalet(p, x, z, barn=False):
    y = -z
    w, d, eaves, rise = (3.96, 2.88, 1.89, 1.18) if barn else (2.91, 2.08, 1.33, 0.87)
    p.board((x, y, 0.17), (w + 0.16, d + 0.13, 0.34), "9ba598", 0.13)
    p.board((x, y, eaves / 2 + 0.1), (w, d, eaves - 0.15), "a9825a", 0.084)
    for j in range(5):
        h = 0.36 + (eaves - 0.39) * j / 5
        for side in (-1, 1):
            p.board((x, y + side * d * 0.5, h), (w + 0.10, 0.12, 0.143), TIMBER[j % 4])
            p.board((x + side * w * 0.5, y, h + 0.068), (0.123, d + 0.12, 0.14), TIMBER[(j + 1) % 4])
    for yfront in (y - d / 2, y + d / 2):
        poly(
            p,
            [
                (x - w / 2, yfront, eaves - 0.09),
                (x + w / 2, yfront, eaves - 0.09),
                (x, yfront, eaves + rise - 0.02),
            ],
            "9a7557",
        )
    first_roof_vertex = len(p.vertices)
    rw, rd = w * 0.5 + 0.29, d * 0.5 + 0.29
    for side in (-1, 1):
        # Overlapping, staggered cedar shingles with a sun-bleached lower lip.
        def roofpt(t, cy, lift=0, side=side):
            return (x + side * rw * t, cy, eaves + rise - (rise + 0.12) * t + lift)

        poly(p, [roofpt(0, y - rd), roofpt(0, y + rd), roofpt(1, y + rd), roofpt(1, y - rd)], "726855")
        for row in range(5):
            ta = row / 5
            tb = (row + 1) / 5
            width = 0.37
            start = y - rd - (row % 2) * width * 0.5
            col = 0
            while start < y + rd:
                lo = max(y - rd, start + 0.008)
                hi = min(y + rd, start + width - 0.008)
                if hi > lo:
                    shade = ["887764", "a18a70", "97836d", "8b7b68", "a79279", "958572"][
                        (row * 7 + col * 3 + side) % 6
                    ]
                    poly(
                        p,
                        [
                            roofpt(ta, lo, 0.019),
                            roofpt(ta, hi, 0.019),
                            roofpt(tb, hi, 0.031),
                            roofpt(tb, lo, 0.031),
                        ],
                        shade,
                    )
                start += width
                col += 1
        p.limb(roofpt(1, y - rd), roofpt(1, y + rd), 0.076, 0.072, "b39a79", 6)
        p.limb(roofpt(0, y - rd), roofpt(1, y - rd), 0.065, 0.070, "d0b38b", 6)
    p.limb((x, y - rd, eaves + rise + 0.04), (x, y + rd, eaves + rise + 0.04), 0.064, 0.061, "aa967a", 8)
    # Include the projecting rafters and eave logs in the collision footprint.
    roof = p.vertices[first_roof_vertex:]
    roof_half = tuple(
        math.ceil(100 * max(abs(v[axis] - centre) for v in roof)) / 100 for axis, centre in ((0, x), (1, y))
    )
    front = y - d / 2 - 0.078
    if barn:
        p.board((x, front, 0.81), (1.72, 0.10, 1.63), "554e43")
        for s in (-1, 1):
            p.board((x + s * 0.94, front - 0.05, 0.87), (0.15, 0.16, 1.74), "c2a079")
            p.board((x + s * 1.30, front - 0.08, 0.79), (0.62, 0.10, 1.45), "ae845c")
            p.limb(
                (x + s * 1.02, front - 0.16, 0.19),
                (x + s * 1.55, front - 0.16, 1.41),
                0.043,
                0.042,
                "d2b18a",
                5,
            )
        p.board((x, front - 0.04, 1.70), (2.02, 0.16, 0.13), "c8a47a")
        p.board((x, front + 0.011, 2.04), (0.44, 0.07, 0.35), "695c4a")
    else:
        p.board((x - 0.27, front, 0.49), (0.61, 0.10, 0.95), "635444")
        p.board((x - 0.27, front - 0.08, 0.47), (0.47, 0.1, 0.88), "966344")
        p.egg((x - 0.12, front - 0.145, 0.48), (0.026, 0.026, 0.032), "e7c179", 7, 3)
        for side in (-1, 1):
            sx = x + (-0.99 if side < 0 else 0.79)
            p.board((sx, front, 0.87), (0.48, 0.11, 0.45), "e3c991")
            p.board((sx, front - 0.063, 0.87), (0.34, 0.04, 0.32), "6d8d8c")
            p.board((sx, front - 0.09, 0.87), (0.034, 0.04, 0.34), "d4ba91")
            p.board((sx, front - 0.09, 0.87), (0.36, 0.04, 0.035), "d4ba91")
            for a in (-1, 1):
                p.board((sx + a * 0.31, front - 0.031, 0.88), (0.12, 0.07, 0.42), "977058")
            p.board((sx, front - 0.07, 0.60), (0.58, 0.26, 0.12), "996c53")
            for i in range(6):
                fx = sx - 0.225 + 0.09 * i
                blade(p, (fx, front - 0.13, 0.65), (fx + 0.032, front - 0.17, 0.74), 0.023, "627c4c")
                daisy(p, (fx, front - 0.17, 0.72), 0.044, "c7665b" if i % 2 else "e6ae76")
        p.board((x - 0.26, front - 0.29, 0.074), (0.82, 0.52, 0.148), "b1b5a1", 0.085)
        p.board((x + 0.64, y + 0.35, eaves + rise - 0.03), (0.31, 0.38, 0.83), "a4aa9d")
        p.board((x + 0.64, y + 0.35, eaves + rise + 0.36), (0.41, 0.44, 0.10), "787b73")
    return roof_half


def ford_stone(p, x, y, rx, ry, height, turn, rng):
    # A low piece of split gneiss: pale walking face, dark wet foot and a quartz vein.
    profile = [
        (-0.91, -0.44),
        (-0.42, -0.95),
        (0.40, -0.84),
        (0.96, -0.36),
        (0.89, 0.36),
        (0.33, 0.90),
        (-0.51, 0.85),
        (-0.99, 0.29),
    ]

    def point(u, v, h):
        u, v = u * rx, v * ry
        return (x + u * math.cos(turn) - v * math.sin(turn), y + u * math.sin(turn) + v * math.cos(turn), h)

    rings = [
        [point(u * scale, v * scale, h) for u, v in profile]
        for scale, h in ((0.87, 0.008), (1, height * 0.53), (0.91, height * 0.83), (0.78, height))
    ]
    for a, b, colours in zip(
        rings, rings[1:], [("637f7b", "76908a"), ("9fa795", "abb09b"), ("c2c3ab", "ced0b8")]
    ):
        for k in range(len(profile)):
            j = (k + 1) % len(profile)
            poly(p, [a[k], a[j], b[j], b[k]], colours[k % 2])
    poly(p, rings[-1], rng.choice(["d3d5c2", "daddc9", "d7d9c3"]))
    for u, v, du, dv in [(-0.39, -0.31, 0.45, 0.12), (0.04, -0.20, 0.31, 0.16)]:
        poly(
            p,
            [
                point(u, v, height + 0.001),
                point(u + du, v + dv, height + 0.001),
                point(u + du - 0.02, v + dv + 0.041, height + 0.001),
                point(u + 0.01, v + 0.027, height + 0.001),
            ],
            "e9e9d8",
        )


def ford(group, cx, back, front, half_width, rng):
    mid = (front + back) / 2
    p = Part(group, f"Goat ford at {mid:g} | take-off ledges and water stones")
    for side in (-1, 1):
        x = cx + side * (half_width + 0.18)
        y = -mid + side * 0.065
        ford_stone(p, x, y, 0.47, 0.54, 0.17 + rng.uniform(-0.015, 0.015), side * 0.16, rng)
    for dx, dz, r in [(-0.11, -0.23, 0.13), (0.14, 0.20, 0.16)]:
        ford_stone(p, cx + dx, -mid + dz, r, r * 0.79, 0.083, rng.uniform(-0.52, 0.52), rng)
    p.finish()


def stream(p, m, rng):
    # At narrow crossings the water keeps the marker width. On the other reaches
    # the bank tapers into each ford. Ripples and gravel follow the same contour.
    def join(a, b):
        if a[4]:
            return a[2], a[3]
        if b[4]:
            return b[2], b[3]
        return (a[2] + b[2]) / 2, (a[3] + b[3]) / 2

    rows = []
    for i, chunk in enumerate(m.river):
        back, front, cx, r, narrow = chunk
        enter = join(m.river[max(i - 1, 0)], chunk)
        leave = join(chunk, m.river[min(i + 1, len(m.river) - 1)])
        steps = math.ceil((front - back) / 0.31)
        for k in range(steps + 1):
            if i and k == 0:
                continue
            z = back + (front - back) * k / steps
            distance = min(z - back, front - z)
            t = min(1, distance / 0.68)
            t = t * t * (3 - 2 * t)
            bx, br = enter if z - back < front - z else leave
            mid = bx * (1 - t) + cx * t + 0.043 * math.sin(1.8 * z)
            radius = br * (1 - t) + r * t + (0.012 if narrow else 0.057) * math.sin(2.4 * z + 0.5)
            bank = 0.11 + 0.06 * (1 + math.sin(3.2 * z + 0.1))
            left, right = mid - radius, mid + radius
            rows.append(
                (
                    z,
                    [
                        left - bank,
                        left - 0.018,
                        left + 0.13 * radius,
                        mid - 0.37 * radius,
                        mid + 0.48 * radius,
                        right - 0.12 * radius,
                        right + 0.018,
                        right + bank,
                    ],
                )
            )
    for (za, a), (zb, b) in pairwise(rows):
        for k, c in enumerate(("9caa85", "a4b8a1", "78aca7", "5b979b", "69a2a3", "9ab9a8", "a8ad8f")):
            poly(
                p,
                [(a[k], -za, 0.014), (b[k], -zb, 0.014), (b[k + 1], -zb, 0.014), (a[k + 1], -za, 0.014)],
                c,
            )
        for edge in (0, -1):
            if rng.random() < 0.66:
                x = a[edge] + rng.uniform(-0.06, 0.06)
                z = -za
                r = rng.uniform(0.047, 0.128)
                p.egg((x, z, 0.035), (r, r * 0.83, r * 0.48), rng.choice(ROCK), 7, 3)
                if rng.random() < 0.30:
                    for h in range(3):
                        blade(
                            p,
                            (x, z, 0.024),
                            (x + 0.07 * math.sin(2 * h), z + 0.083 * math.cos(2 * h), 0.10 + 0.034 * h),
                            0.012,
                            "6e9478",
                        )
        if rng.random() < 0.90:
            x = rng.uniform(a[2], a[-3])
            z = -za
            length = rng.uniform(0.079, 0.22)
            poly(
                p,
                [
                    (x - 0.065, z, 0.025),
                    (x - 0.025, z + length * 0.48, 0.025),
                    (x + 0.088, z + length, 0.025),
                    (x + 0.109, z + length * 0.99, 0.025),
                    (x - 0.016, z + length * 0.38, 0.025),
                ],
                rng.choice(["95c3ba", "a6cfc2", "80b6ad"]),
            )
    cz = m.bridge_z
    _, _, cx, r, _ = next(segment for segment in m.river if segment[0] <= cz < segment[1])
    y = -cz
    half = r + 0.34
    for side in (-1, 1):
        p.limb(
            (cx - half, y + side * 0.61, 0.13), (cx + half, y + side * 0.61, 0.13), 0.093, 0.10, "8b7056", 7
        )
    for i in range(12):
        t = (i + 0.5) / 12
        x = cx + half * (2 * t - 1)
        p.board(
            (x, y, 0.165 + 0.026 * math.sin(math.pi * t)),
            (half / 6 - 0.012, 1.58, 0.105),
            TIMBER[(i * 3 + i // 3) % 4],
            0.03,
        )
    for side in (-1, 1):
        for dx in (-half + 0.06, half - 0.06):
            p.limb(
                (cx + dx, y + side * 0.76, 0.13),
                (cx + dx, y + side * 0.76, 0.67),
                0.062,
                0.056,
                "9b7955",
                6,
            )
        p.limb(
            (cx - half + 0.06, y + side * 0.76, 0.61),
            (cx + half - 0.06, y + side * 0.76, 0.61),
            0.043,
            0.043,
            "b49970",
            6,
        )
    return cx, half


def trough(p, x, z):
    y = -z
    p.board((x, y, 0.20), (1.60, 0.78, 0.34), "85918b", 0.15)
    p.board((x, y, 0.357), (1.40, 0.58, 0.048), "79a6a4", 0.09)
    for s in (-1, 1):
        p.board((x, y + s * 0.356, 0.385), (1.54, 0.12, 0.11), "a1a99a")
        p.board((x + s * 0.746, y, 0.384), (0.12, 0.72, 0.11), "a1a99a")
    p.limb((x + 0.65, y + 0.32, 0.1), (x + 0.65, y + 0.32, 0.91), 0.082, 0.071, "937554", 6)
    p.limb((x + 0.65, y + 0.32, 0.84), (x + 0.48, y + 0.08, 0.79), 0.048, 0.034, "ae906a", 6)
    p.limb((x + 0.48, y + 0.08, 0.78), (x + 0.48, y + 0.08, 0.39), 0.015, 0.021, "abcec2", 6)


def wind_flag(p, x, z, base):
    y = -z
    p.limb((x, y, base), (x, y, base + 1.56), 0.061, 0.049, "a48a65", 7)
    for i, col in enumerate(("d7aa69", "efe0af", "c58155", "ebd7a4")):
        a = i * 0.20
        b = (i + 1) * 0.20
        poly(
            p,
            [
                (x + a, y - a * 0.47, base + 1.5 - a * 0.1),
                (x + b, y - b * 0.47, base + 1.5 - b * 0.1),
                (x + b, y - b * 0.47, base + 1.27 + b * 0.16),
                (x + a, y - a * 0.47, base + 1.27 + a * 0.16),
            ],
            col,
        )


def garden(group, m, seed):
    rng = random.Random(seed)
    ids = Counter()

    def marker(kind, x, z, scale=(1, 1), extra=None, angle=0, parent=None, index=None):
        ids[kind] += 1
        obj = empty(group, f"{kind}.{index or ids[kind]:03d}.{m.file}")
        obj.parent = parent
        obj.location = (x, -z, 0)
        obj.scale = (scale[0], scale[1], 1)
        obj.rotation_euler.z = angle
        obj.empty_display_size = 1.0
        obj.empty_display_type = (
            "CUBE"
            if kind in {"Weide", "Block", "Bach", "Steg", "HohesGras"}
            else "ARROWS"
            if kind in {"Schaf", "Ziege", "Wind"}
            else "CIRCLE"
        )
        if extra:
            for k, v in extra.items():
                obj[k] = v
        return obj

    p = Part(group, "Pasture and soil profile")
    ground(p, m, rng)
    p.finish()
    pasture_edges(group, m, seed + 410)
    w, d = m.half
    marker("Weide", 0, 0, m.half)
    marker("Schaf", *m.sheep, angle=0.62)
    marker("Ziege", *m.goat, angle=1.08)
    rails = Part(group, "Larchwood cross fences and gates")
    for edge in [(-w, -d, w, -d), (-w, -d, -w, d), (w, -d, w, d)]:
        fence(rails, *edge, rng)
    if m.exit_gate:
        x, z = m.exit_gate
        fence(rails, -w, d, x - 1.17, d, rng)
        fence(rails, x + 1.17, d, w, d, rng)
        gate(rails, x, z)
        marker("Tor", x, z)
    else:
        fence(rails, -w, d, w, d, rng)
    for x1, z1, x2, z2 in m.fences:
        fence(rails, x1, z1, x2, z2, rng)
        marker(
            "Block",
            (x1 + x2) / 2,
            (z1 + z2) / 2,
            (max(0.095, abs(x2 - x1) / 2), max(0.095, abs(z2 - z1) / 2)),
        )
    rails.finish()
    wood = Part(group, "Shingled dairy hut, stonework and fixtures")
    hut_half = chalet(wood, *m.hut)
    marker("Block", *m.hut, hut_half, {"dach": True})
    if m.barn:
        x, z = m.barn
        chalet(wood, x, z, True)
        marker("Block", x, z, (2.03, 1.48))
        marker("Stall", x, z + 1.86)
    if m.bell:
        x, z = m.bell
        y = -z
        wood.limb((x, y, 0), (x, y, 1.46), 0.10, 0.088, "9a7756", 7)
        wood.limb((x - 0.08, y, 1.39), (x + 0.5, y, 1.39), 0.085, 0.068, "ac8a65", 7)
        wood.limb((x, y, 0.96), (x + 0.37, y, 1.36), 0.048, 0.042, "b69468", 6)
        brass_bell(wood, x + 0.40, y, 1.31, 0.31)
        wood.limb((x + 0.40, y, 0.98), (x + 0.43, y - 0.03, 0.57), 0.014, 0.016, "aa8e65", 5)
        marker("Glocke", x, z)
    if m.trough:
        trough(wood, *m.trough)
        tx, tz = m.trough
        water_patch(group, f"Wasserkreis.Traenke.{m.file}", (tx + 0.48, -tz + 0.08, 0.387), (0.196, 0.174))
        marker("Block", *m.trough, (0.80, 0.39))
    if m.wind:
        sx, sz, _, _ = min(m.shelter, key=lambda s: abs(s[0]) + abs(s[1]))
        wind_flag(wood, sx + 0.05, sz + 0.03, 1.38)
        marker("Wind", 0, 0, extra={"takt": 8.0, "dauer": 2.0, "staerke": 2.5}, angle=1.13)
    wood.finish()
    nature = Part(group, "Larches, granite and alpine stone gardens")
    for x, z, s in m.trees:
        larch(nature, x, -z, s, rng)
        marker("Baum", x, z, (0.29 * s, 0.29 * s))
    for x, z, r in m.rocks:
        outcrop(nature, x, -z, r, r * 0.86, r * 0.89, rng)
        marker("Baum", x, z, (r, r))
    for x, z, rx, rz in m.shelter:
        outcrop(nature, x, -z, rx, rz, 1.51, rng)
        outcrop(nature, x - rx * 0.63, -z + 0.17, rx * 0.43, rz * 0.6, 0.72, rng)
        marker("Block", x, z, (rx, rz))
    for x, z, r in m.beds:
        marker("Blumen", x, z, (r, r))
        for i in range(13):
            a = i * TAU / 13
            rx = rng.uniform(0.055, 0.105)
            nature.egg(
                (x + r * math.cos(a), -z + r * math.sin(a), 0.023),
                (rx, rx * 0.85, rx * 0.44),
                "a6b297",
                7,
                3,
            )
    nature.finish()
    if m.river:
        p = Part(group, "Spring creek and pedestrian bridge")
        cx, half = stream(p, m, rng)
        for side in (-1, 1):
            stream_outlet(p, group, m, side)
        p.finish()
        for reach, (back, front, x, r, jump) in enumerate(m.river):
            count = max(1, round((front - back) / 1.65))
            length = (front - back) / count
            for i in range(count):
                z = back + (i + 0.5) * length
                water_patch(
                    group,
                    f"Stroemung.{reach:02d}.{i:02d}.{m.file}",
                    (x, -z, 0.030),
                    (r * 0.68, length * 0.50),
                )
            if jump:
                ford(group, x, back, front, r, rng)
            marker("Bach", x, (back + front) / 2, (r, (front - back) / 2), {"springbar": jump})
        marker("Steg", cx, m.bridge_z, (half, 0.78))
        for x in (cx - half * 0.76, cx + half * 0.76):
            marker("Latsche", x, m.bridge_z, (0.56, 0.56), {"reichweite": 1.26, "kauzeit": 0.94})
    for x, z, rx, rz in m.tall:
        marker("HohesGras", x, z, (rx, rz))
    for x, z, r in m.thistles:
        marker("Distel", x, z, (r, r), {"reichweite": r + 0.4, "kauzeit": 1.1})
    for x, z in m.bales:
        marker("Heuballen", x, z, (0.55, 0.55))
    for (x, z), route in m.cows:
        parent = marker("Kuh", x, z, angle=math.pi / 2 if not route and m.trough else 0)
        for i, (px, pz) in enumerate(route, 1):
            marker("Kuhweg", px - x, pz - z, parent=parent, index=i)
    if m.picnic:
        marker("Picknick", *m.picnic)


def backdrop(group):
    mountain = Part(group, "Cirque | stepped pastures, limestone faces and glacial ridges")
    rng = random.Random(3845)
    count = 128

    def position(rx, ry, a, h):
        x, y = math.cos(a), math.sin(a)
        reach = (abs(x) ** 3.6 + abs(y) ** 3.6) ** (-1 / 3.6)
        return (rx * x * reach, ry * y * reach, h)

    def ridges(seed):
        ridge_rng = random.Random(seed)
        a = 0.03
        peaks = []
        while a < TAU:
            peaks.append(
                (a, ridge_rng.uniform(0.13, 0.34), ridge_rng.uniform(0.16, 0.33), ridge_rng.uniform(5, 15))
            )
            a += ridge_rng.uniform(0.14, 0.29)
        return peaks

    peaks, far = ridges(419), ridges(655)

    def relief(a, peaks):
        value = 0
        for summit, left, right, h in peaks:
            dist = (a - summit + math.pi) % TAU - math.pi
            value = max(value, h * (1 - abs(dist) / (left if dist < 0 else right)))
        return value

    # Each belt shares vertices with its neighbours. Snow and bare rock split a face
    # along its snow line, so they cannot flicker or float above the rock in Bevy.
    bands = [
        (23.9, 15.2),
        (27.5, 19),
        (31.6, 22.5),
        (35.5, 26.8),
        (39.2, 30.6),
        (43.5, 34.8),
        (48, 39),
        (53, 44),
        (58, 48),
        (64, 54),
        (71, 61),
        (77, 67),
    ]
    paint = [
        ("93ac8a", "97b08c", "a1b894"),
        ("94ac89", "92aa8a", "9eb593"),
        ("8fa890", "89a28d", "98ac91"),
        ("80978b", "8ba18e", "93a798"),
        ("849b9d", "91a3a4", "9badac"),
        ("879ca2", "9badb4", "92a5aa"),
        ("9cabb5", "a5b6c0", "adbdc4"),
        ("94aab3", "a4b7c0", "9bafb9"),
        ("9db1be", "adc0c7", "a9bac5"),
        ("a6b8c5", "aebdc9", "b5c3cc"),
        ("b3c1cd", "bcc9d0", "bcc7cf"),
    ]
    belts = []
    for k, (rx, ry) in enumerate(bands):
        line = []
        for i in range(count):
            a = i * TAU / count
            aspect = 0.32 + 0.68 * max(0, (math.sin(a) + 0.38) / 1.38)
            primary = relief(a, peaks)
            remote = relief(a + 0.045, far)
            foothill = 0.75 * math.sin(5 * a + 0.41) + 0.31 * math.sin(13 * a)
            seam = math.sin(19 * a + 0.8) + 0.53 * math.sin(35 * a - 0.3)
            h = [
                -0.98,
                -0.54,
                -0.22 + (0.36 + 0.24 * foothill) * aspect,
                (1.6 + 0.95 * foothill) * aspect,
                (2.9 + 0.20 * primary + 1.1 * foothill + 0.53 * seam) * aspect,
                (4.4 + 0.49 * primary + seam) * aspect,
                (4.8 + primary + 0.43 * seam) * aspect,
                (2.5 + 0.30 * primary) * aspect,
                (3.4 + 0.28 * remote) * aspect,
                (6.4 + 0.56 * remote + seam * 0.62) * aspect,
                (8.3 + 1.05 * remote + seam * 0.36) * aspect,
                (4 + 0.28 * remote) * aspect,
            ][k]
            # Oblique gullies break the horizontal rows along both ridges.
            offset = (0.11 if k < 3 else 1.15) * math.sin(7 * a + 0.45 * k) + (
                0.07 if k < 3 else 0.65
            ) * math.sin(16 * a - 0.24 * k)
            point = position(rx + offset, ry + offset, a, h)
            line.append(
                (
                    point,
                    h
                    - (8.4 if k < 8 else 10.1) * aspect
                    - (0.73 * math.sin(7 * a) + 1.55 * math.sin(23 * a + 0.68 * k)) * (aspect**0.7),
                )
            )
        belts.append(line)
    for k, (inner, outer) in enumerate(pairwise(belts)):
        for i in range(count):
            j = (i + 1) % count
            a, b, c, d = inner[i], outer[i], outer[j], inner[j]
            for tri in ((a, b, d), (b, c, d)) if (i + k) % 2 else ((a, b, c), (a, c, d)):
                colour = rng.choice(paint[k])
                snow = rng.choice(("d6e4e6", "e7efec", "dce8e7"))
                for sign, shade in ((-1, colour), (1, snow)):
                    face = []
                    for n, (p, v) in enumerate(tri):
                        q, w = tri[(n + 1) % 3]
                        if sign * v >= 0:
                            face.append(p)
                        if v * w < 0:
                            face.append(tuple(x + (y - x) * v / (v - w) for x, y in zip(p, q)))
                    if len(face) >= 3:
                        poly(mountain, face, shade)
    poly(mountain, [p for p, _ in belts[0]], "9caf92")
    mountain.finish()
    stand = Part(group, "Subalpine woodland belts")
    woods = random.Random(4485)
    for grove in range(32):
        a = (grove + woods.random() * 0.6) * TAU / 32
        r = woods.uniform(0.10, 0.86)
        for _ in range(woods.randrange(4, 9)):
            along = a + woods.uniform(-0.07, 0.07)
            depth = min(1, max(0, r + woods.uniform(-0.29, 0.29)))
            x, y, _ = position(24.8 + 5 * depth, 15.9 + 5 * depth, along, 0)
            larch(stand, x, y, woods.uniform(0.33, 0.74), woods, -0.94 + 0.54 * depth, True)
    stand.finish()
