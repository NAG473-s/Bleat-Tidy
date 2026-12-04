"""Sand, grazing marshes and the buildings and timberwork of the Wadden Sea."""

import json
import math
import random
from itertools import pairwise
from pathlib import Path

from alm_landscape import poly
from alm_props import blade, empty, vessel
from mesh_parts import TAU, Part, prepare_model, water_patch

SKY = "c1dce0"
MODELS = {
    "strand": "Der Strand",
    "salzwiese": "Die Salzwiese",
    "seedeich": "Der Seedeich",
    "koog": "Der Koog",
    "hallig": "Die Hallig",
}
QUAY = (14.2, 12.6)
MEADOW = {
    "strand": ("a3ac79", "b1b384", "bcc08a"),
    "salzwiese": ("8fa781", "9aae86", "91a68a"),
    "seedeich": ("8aa372", "96ad76", "a5b784"),
    "koog": ("8fa771", "99af79", "9eb681"),
    "hallig": ("96a67d", "a1b284", "99ac83"),
}


def shell(p, x, y, h, angle, r):
    rim = []
    for i in range(7):
        a = angle - 0.98 + i * 0.326
        rim.append((x + r * math.cos(a), y + r * math.sin(a), h + 0.013))
    for i, (a, b) in enumerate(pairwise(rim)):
        poly(p, [(x, y, h), a, b], "e7d6b3" if i % 2 else "cdbba1")


def dune(p, x, y, rx, ry, height, rng, base=-0.59):
    n = 14
    contour = [rng.uniform(0.88, 1.10) for _ in range(n)]
    rings = []
    for scale, level in [(1.0, 0), (0.80, 0.44), (0.48, 0.82), (0.11, 1.0)]:
        rings.append(
            [
                (
                    x + rx * scale * math.cos(TAU * i / n) * contour[i],
                    y + ry * scale * math.sin(TAU * i / n) * contour[i],
                    base + height * level + 0.018 * math.sin(i * 1.6) * scale,
                )
                for i in range(n)
            ]
        )
    for k, (a, b) in enumerate(pairwise(rings)):
        for i in range(n):
            j = (i + 1) % n
            col = rng.choice(
                [("c7bb98", "d5c7a2"), ("d7caa8", "e4d8b7"), ("c2bd92", "d3c99e")][k]
            )
            poly(p, [a[i], a[j], b[j], b[i]], col)
    poly(p, rings[-1], "bab98c")
    for j in range(10):
        a = j * 2.39
        f = 0.07 if j < 4 else 0.48
        cx = x + f * rx * math.cos(a)
        cy = y + f * ry * math.sin(a)
        z = base + height * (0.99 if j < 4 else 0.83) - 0.02
        for k in range(6):
            b = a + k * 1.14
            length = rng.uniform(0.21, 0.48)
            blade(
                p,
                (cx, cy, z),
                (
                    cx + length * 0.62 * math.cos(b),
                    cy + length * 0.62 * math.sin(b),
                    z + length,
                ),
                0.029,
                "879776",
                "c0bf90",
            )


def fence(p, a, b, rails=False, base=0):
    x, y = a
    xx, yy = b
    steps = max(1, round(math.hypot(xx - x, yy - y) / 2.05))
    points = [
        (x + (xx - x) * i / steps, y + (yy - y) * i / steps) for i in range(steps + 1)
    ]
    for i, (px, py) in enumerate(points):
        h = base + 0.78 + 0.055 * math.sin(px + py)
        p.limb(
            (px, py, base - 0.05),
            (px + 0.018 * math.sin(i * 4), py, h),
            0.070,
            0.055,
            "968670",
            6,
        )
        p.limb((px, py, h - 0.115), (px, py, h), 0.059, 0.054, "c0ad89", 6)
    for (x, y), (xx, yy) in pairwise(points):
        for h in (base + 0.32, base + 0.57):
            if rails:
                p.limb((x, y, h), (xx, yy, h + 0.016), 0.055, 0.058, "aa9474", 5)
            else:
                mid = ((x + xx) / 2, (y + yy) / 2, h - 0.085)
                p.limb((x, y, h), mid, 0.018, 0.018, "a09a79", 4)
                p.limb(mid, (xx, yy, h), 0.018, 0.018, "a09a79", 4)


def house(p, x, y, w, d, h, thatched=False, base=0):
    """Frisian brick work, limewashed windows, a steep ridge and a chimney."""
    p.board((x, y, base + h / 2), (2 * w, 2 * d, h), "a26c57", 0.035)
    for j in range(5):
        for k in range(max(2, round(w * 5))):
            bx = x - w + 0.20 + k * 0.35 + (j % 2) * 0.13
            if bx < x + w - 0.13:
                p.board(
                    (bx, y - d - 0.007, base + 0.13 + j * 0.18),
                    (0.22, 0.015, 0.054),
                    "bc846c" if (k + j) % 3 else "916857",
                    0.006,
                )
    r = h * 0.62
    for side in (-1, 1):
        cy = y + side * d
        poly(
            p,
            [(x - w, cy, base + h), (x + w, cy, base + h), (x, cy, base + h + r)],
            "b17860",
        )
        face = [
            (x, y - d - 0.13, base + h + r + 0.035),
            (x, y + d + 0.13, base + h + r + 0.035),
            (x + side * (w + 0.16), y + d + 0.13, base + h - 0.045),
            (x + side * (w + 0.16), y - d - 0.13, base + h - 0.045),
        ]
        poly(p, face, "8e8262" if thatched else "875c53")
        for j in range(6):
            t = (j + 1) / 6
            sx = x + side * (w + 0.16) * t
            z = base + h + r + 0.065 - (r + 0.08) * t
            p.limb(
                (sx, y - d - 0.13, z),
                (sx, y + d + 0.13, z),
                0.027,
                0.027,
                "b39a6f" if thatched else ("ab7360" if j % 2 else "9b6758"),
                6,
            )
        for row in range(5):
            step = 0.24 if thatched else 0.31
            cols = math.floor(2 * d / step)
            for k in range(cols):
                yy = y - d + 0.11 + (k + 0.46 * (row % 2)) * step
                if yy > y + d - 0.02:
                    continue
                t = (row + 0.08) / 5
                t2 = (row + 0.89) / 5

                def tile(t, dy, side=side):
                    return (
                        x + side * (w + 0.16) * t,
                        y + dy,
                        base + h + r + 0.074 - (r + 0.08) * t,
                    )

                a = tile(t, yy - y)
                b = tile(t2, yy - y + 0.008)
                if thatched:
                    p.limb(
                        a, b, 0.012, 0.014, "b4a078" if (k + row) % 3 else "968561", 5
                    )
                else:
                    poly(
                        p,
                        [
                            a,
                            b,
                            tile(t2, yy - y + step * 0.83),
                            tile(t, yy - y + step * 0.85),
                        ],
                        ["aa705c", "ae7963", "966757"][(row + k) % 3],
                    )
        p.limb(
            (x, y - d - 0.15, base + h + r + 0.045),
            (x + side * (w + 0.18), y - d - 0.15, base + h - 0.018),
            0.053,
            0.048,
            "e4dbbd",
            6,
        )
    for s in (-1, 1):
        cx = x + s * w * 0.60
        p.board(
            (cx, y - d - 0.035, base + h * 0.56),
            (w * 0.39, 0.067, h * 0.39),
            "e7e1c7",
            0.018,
        )
        p.board(
            (cx, y - d - 0.078, base + h * 0.56),
            (w * 0.30, 0.026, h * 0.3),
            "668789",
            0.006,
        )
        p.board(
            (cx, y - d - 0.097, base + h * 0.56), (0.024, 0.012, h * 0.32), "e7e1c7"
        )
        p.board(
            (cx, y - d - 0.097, base + h * 0.56), (w * 0.32, 0.012, 0.027), "e7e1c7"
        )
    p.board(
        (x, y - d - 0.033, base + h * 0.37),
        (w * 0.39, 0.077, h * 0.74),
        "e3d6b6",
        0.015,
    )
    p.board(
        (x, y - d - 0.078, base + h * 0.35),
        (w * 0.30, 0.036, h * 0.68),
        "547566",
        0.012,
    )
    p.board(
        (x + w * 0.30, y + d * 0.38, base + h + r * 0.82),
        (0.24, 0.29, 0.53),
        "ad735d",
        0.009,
    )
    p.board(
        (x + w * 0.30, y + d * 0.38, base + h + r * 0.82 + 0.28),
        (0.31, 0.35, 0.08),
        "d0ad87",
        0.008,
    )


def wicker_chair(p, x, y):
    for side in (-1, 1):
        p.board((x + side * 0.53, y, 0.52), (0.11, 0.90, 0.90), "ba995f", 0.048)
        for j in range(9):
            zz = 0.20 + j * 0.08
            p.limb(
                (x + side * 0.587, y - 0.40, zz),
                (x + side * 0.587, y + 0.39, zz + 0.075),
                0.012,
                0.012,
                "d9bb81",
                5,
            )
        p.board((x + side * 0.285, y - 0.50, 0.18), (0.39, 0.42, 0.12), "ccb184")
    p.board((x, y + 0.34, 0.81), (1.04, 0.15, 1.25), "b39363", 0.05)
    for i in range(9):
        xx = x - 0.50 + i / 9
        col = "d2936b" if i % 2 else "ede1bd"
        p.board((xx + 0.054, y - 0.055, 0.51), (0.115, 0.72, 0.095), col, 0.014)
        p.board((xx + 0.054, y + 0.247, 0.87), (0.115, 0.058, 0.68), col, 0.012)
        for (dy, z), (ey, ez) in pairwise(
            [(0.40, 1.15), (0.26, 1.51), (-0.02, 1.62), (-0.39, 1.50), (-0.50, 1.29)]
        ):
            poly(
                p,
                [
                    (xx, y + dy, z),
                    (xx + 0.113, y + dy, z),
                    (xx + 0.113, y + ey, ez),
                    (xx, y + ey, ez),
                ],
                col,
            )
    for side in (-1, 1):
        p.limb(
            (x + side * 0.54, y + 0.33, 1.18),
            (x + side * 0.54, y - 0.40, 1.45),
            0.035,
            0.032,
            "ae8d64",
            6,
        )


def sluice_frame(p, x, y):
    for side in (-1, 1):
        p.board((x + side * 0.66, y, 0.46), (0.25, 0.78, 0.92), "a77863", 0.035)
        p.board((x + side * 0.66, y, 0.95), (0.30, 0.84, 0.105), "c1bc9e")
        p.board((x + side * 0.57, y, 1.34), (0.11, 0.14, 0.98), "66756c")
    p.board((x, y, 1.84), (1.36, 0.17, 0.16), "657268", 0.032)
    for i in range(12):
        a = TAU * i / 12
        b = TAU * (i + 1) / 12
        p.limb(
            (x + 0.203 * math.cos(a), y - 0.135, 1.79 + 0.203 * math.sin(a)),
            (x + 0.203 * math.cos(b), y - 0.135, 1.79 + 0.203 * math.sin(b)),
            0.024,
            0.024,
            "505e5b",
            6,
        )
        if i % 3 == 0:
            p.limb(
                (x, y - 0.135, 1.79),
                (x + 0.19 * math.cos(a), y - 0.135, 1.79 + 0.19 * math.sin(a)),
                0.012,
                0.02,
                "a38c64",
                6,
            )


def bank(p, w, d, colors, rng, garden):
    cols = math.ceil(2 * w / 1.35)
    rows = math.ceil(2 * d / 1.35)
    grid = []
    for j in range(rows + 1):
        line = []
        for i in range(cols + 1):
            x = (
                -w
                + i * (2 * w / cols)
                + (rng.uniform(-0.24, 0.24) if 0 < i < cols else 0)
            )
            y = (
                -d
                + j * (2 * d / rows)
                + (rng.uniform(-0.24, 0.24) if 0 < j < rows else 0)
            )
            line.append((x, y, 0.005 + rng.uniform(-0.004, 0.004)))
        grid.append(line)
    for j in range(rows):
        for i in range(cols):
            a, b = grid[j][i : i + 2]
            c, e = grid[j + 1][i : i + 2]
            k = 1 + round(
                0.70 * math.sin(i * 0.62 + j * 0.33) + 0.29 * math.sin(j * 0.73)
            )
            poly(p, [a, b, e, c], colors[k])
    outline = (
        grid[0]
        + [r[-1] for r in grid[1:]]
        + list(reversed(grid[-1][:-1]))
        + [r[0] for r in reversed(grid[1:-1])]
    )
    waterline = []
    for i, a in enumerate(outline):
        x, y, _ = a
        skew = math.sin(i * 0.56)
        xx = x * (1 + (0.76 + 0.18 * skew) / w)
        yy = y * (1 + (0.76 + 0.18 * skew) / d)
        waterline.append((xx, yy, -0.56))
    for i, a in enumerate(outline):
        j = (i + 1) % len(outline)
        b = outline[j]
        aa = waterline[i]
        bb = waterline[j]
        turf = (a[0] + (aa[0] - a[0]) * 0.37, a[1] + (aa[1] - a[1]) * 0.37, -0.13)
        end = (b[0] + (bb[0] - b[0]) * 0.37, b[1] + (bb[1] - b[1]) * 0.37, -0.13)
        poly(p, [a, turf, end, b], "9eab80")
        poly(p, [turf, aa, bb, end], "c9bb95" if garden == "strand" else "aaa990")
    outer = [(x * (1 + 5 / w), y * (1 + 5 / d), -0.89) for x, y, _ in waterline]
    for i, a in enumerate(waterline):
        j = (i + 1) % len(outline)
        poly(
            p,
            [a, outer[i], outer[j], waterline[j]],
            "d5c7a5" if garden == "strand" else "b3b39a",
        )


def tidal_bed(p, channels, rng):
    """Paint the union of the dry channel footprints once, including their junctions."""
    if not channels:
        return
    boxes = [(x - rx, x + rx, y - ry, y + ry) for x, y, rx, ry in channels]

    def cuts(bounds, limit):
        coarse = sorted(set(bounds))
        out = [coarse[0]]
        for a, b in pairwise(coarse):
            n = max(1, math.ceil((b - a) / limit))
            out.extend(a + (b - a) * i / n for i in range(1, n + 1))
        return out

    xs = cuts([v for a, b, _, _ in boxes for v in (a, b)], 0.40)
    ys = cuts([v for _, _, a, b in boxes for v in (a, b)], 0.40)

    def inside(x, y):
        return any(l <= x <= r and lo <= y <= hi for l, r, lo, hi in boxes)

    # Vertices share their tint. Wet silt lies darker through the middle of the channel.
    for a, b in pairwise(xs):
        for c, d in pairwise(ys):
            x = (a + b) * 0.5
            y = (c + d) * 0.5
            if not inside(x, y):
                continue
            bank = any(
                not inside(x + dx, y + dy)
                for dx, dy in ((0.22, 0), (-0.22, 0), (0, 0.22), (0, -0.22))
            )
            col = rng.choice(
                ("b4ac90", "b7ae93", "aba78c")
                if bank
                else ("979b90", "9b9f93", "9da397")
            )
            poly(p, [(a, c, 0.020), (b, c, 0.020), (b, d, 0.020), (a, d, 0.020)], col)
    for x, y, rx, ry in channels:
        along_y = ry > rx
        length = 2 * max(rx, ry) - 0.2
        n = math.ceil(length / 0.24)
        prev = None
        for i in range(n + 1):
            t = i / n
            off = 0.15 * math.sin(7 * t + 2 * x) + 0.07 * math.sin(18 * t)
            along = (t - 0.5) * length
            cx = x + (off if along_y else along)
            cy = y + (along if along_y else off)
            width = 0.07 + 0.085 * math.sin(t * 7 + 0.9) ** 2
            left = (cx - width if along_y else cx, cy if along_y else cy - width, 0.034)
            right = (
                cx + width if along_y else cx,
                cy if along_y else cy + width,
                0.034,
            )
            if prev:
                poly(
                    p,
                    [prev[0], prev[1], right, left]
                    if along_y
                    else [prev[0], left, right, prev[1]],
                    "8f9f99",
                )
            prev = (left, right)
            if i % 3 == 0:
                shell(p, cx + 0.27, cy + 0.09, 0.047, rng.random() * TAU, 0.074)
        for side in (-1, 1):
            for _ in range(round(length * 0.9)):
                along = rng.uniform(-length / 2, length / 2)
                offset = side * rng.uniform(0.39, 0.55)
                sx = x + (offset if along_y else along)
                sy = y + (along if along_y else offset)
                r = rng.uniform(0.04, 0.11)
                p.egg((sx, sy, 0.025), (r, r * 0.68, 0.025), "a6a18b", 7, 3)


def tide_gauge(p, x, y):
    p.limb((x, y, -0.55), (x, y, 1.18), 0.067, 0.056, "897a64", 7)
    for i in range(8):
        p.board(
            (x, y - 0.061, 0.16 + 0.13 * i),
            (0.11, 0.032, 0.13),
            "ece2c4" if i % 2 else "ac6e57",
            0.005,
        )
    p.board((x, y, 1.21), (0.18, 0.15, 0.075), "78867a", 0.012)


def dyke_crest(p, w, d):
    rows = []
    for j in range(21):
        x = -w - 1.0 + j * (2 * w + 2) / 20
        rows.append(
            [
                (x, d + s, h)
                for s, h in (
                    (0.25, -0.19),
                    (0.95, 0.12),
                    (2.3, 0.73),
                    (2.9, 0.77),
                    (3.48, 0.67),
                    (4.18, -0.12),
                    (5.15, -0.85),
                )
            ]
        )
    for a, b in pairwise(rows):
        for i, col in enumerate(
            ("91a57c", "a0ac7c", "c7bc94", "aeb484", "96a882", "8ba188")
        ):
            poly(p, [a[i], b[i], b[i + 1], a[i + 1]], col)
    for i in range(7):
        p.board(
            (w * 0.43, d + 0.46 + i * 0.34, -0.045 + i * 0.13),
            (1.18, 0.34, 0.087),
            "ac9980",
            0.018,
        )
    fence(p, (-w * 0.86, d + 2.94), (w * 0.18, d + 2.94), base=0.76)


def garden(group, key, number):
    src = Path(__file__).resolve().parents[1] / "assets" / "gardens" / (key + ".gltf")
    nodes = json.loads(src.read_text())["nodes"]
    prepare_model(group, key, key)
    w, _, d = nodes[0]["scale"]
    rng = random.Random(3107 + number)
    p = Part(group, "Coastal pasture, turf edge and foreshore")
    bank(p, w, d, MEADOW[key], rng, key)
    for side in (-1, 1):
        if key == "hallig" and side < 0:
            fence(p, (-w, -d), (QUAY[0] - 2.75, -d))
            fence(p, (QUAY[0] + 0.32, -d), (w, -d))
        else:
            fence(p, (-w, side * d), (w, side * d), key == "seedeich")
        fence(p, (side * w, -d), (side * w, d))
        for i in range(6):
            x = (-0.83 + i * 0.33) * w
            if key == "hallig" and side < 0 and abs(x - QUAY[0]) < 4:
                continue
            if key == "strand" or (side > 0 and i % 2 == 0):
                dune(
                    p,
                    x,
                    side * (d + rng.uniform(1.7, 3)),
                    rng.uniform(1.25, 2.1),
                    rng.uniform(0.83, 1.42),
                    rng.uniform(0.65, 1.12),
                    rng,
                )
            elif i % 2 == 0:
                for j in range(5):
                    shell(
                        p,
                        x + j * 0.25,
                        side * (d + 1.3) + 0.25 * math.sin(j),
                        -0.55,
                        rng.random() * TAU,
                        0.12,
                    )
    p.finish()
    scenery = Part(group, "Fences, buildings, creeks and shore furniture")
    for node in nodes:
        kind = node["name"].split(".")[0]
        x, _, z = node.get("translation", [0, 0, 0])
        y = -z
        rx, _, ry = node.get("scale", [1, 1, 1])
        if kind == "Block" and key == "strand":
            if rx < 1 and ry < 1:
                wicker_chair(scenery, x, y)
            else:
                dx, dy = (rx * 0.94, ry * 0.16) if rx > ry else (rx * 0.2, ry * 0.94)
                base = (x - dx, y - dy, 0.12)
                tip = (x + dx, y + dy, 0.21)
                scenery.limb(base, tip, 0.16, 0.105, "ac9e83", 9)
                scenery.limb(
                    (x + dx * 0.13, y + dy * 0.13, 0.17),
                    (x + dx * 0.55 + 0.21, y + dy * 0.55 + 0.19, 0.46),
                    0.065,
                    0.024,
                    "bfb094",
                    6,
                )
                scenery.limb(
                    (x - dx * 0.81, y - dy * 0.81, 0.242),
                    (x + dx * 0.72, y + dy * 0.72, 0.275),
                    0.021,
                    0.009,
                    "d2c2a2",
                    4,
                )
        elif kind == "Block" and key == "seedeich":
            fence(
                scenery,
                (x - rx if rx > ry else x, y - ry if ry > rx else y),
                (x + rx if rx > ry else x, y + ry if ry > rx else y),
                True,
            )
        elif kind == "Block":
            if key == "hallig":
                scenery.egg((x, y, -0.04), (rx, ry, 0.61), "a6ad82", 18, 6)
                house(scenery, x, y, 1.51, 1.15, 1.35, True, 0.44)
            else:
                house(scenery, x, y, rx * 0.83, ry * 0.83, 1.19)
        elif kind == "Siel":
            sluice_frame(scenery, x, y)
        elif kind == "Kies":
            scenery.board((x, y, 0.018), (2 * rx, 2 * ry, 0.025), "c9bd97", 0.09)
            for _ in range(90):
                shell(
                    scenery,
                    x + rng.uniform(-rx, rx),
                    y + rng.uniform(-ry, ry),
                    0.036,
                    rng.random() * TAU,
                    0.06,
                )
        elif kind == "Koog":
            for j in range(3):
                px = x - rx + j * 0.37
                scenery.limb(
                    (px, y + ry + 0.19, -0.01),
                    (px, y + ry + 0.19, 0.43),
                    0.034,
                    0.029,
                    "998e73",
                    6,
                )
    channels = [
        (n["translation"][0], -n["translation"][2], n["scale"][0], n["scale"][2])
        for n in nodes
        if n["name"].startswith("Priel.")
    ]
    tidal_bed(scenery, channels, rng)
    if channels:
        cx, _, rx, _ = channels[0]
        tide_gauge(scenery, cx - rx - 0.08, d + 0.20)
    if key == "seedeich":
        dyke_crest(scenery, w, d)
    if key == "hallig":
        x, z = QUAY
        y = -z
        rows = []
        for i in range(30):
            offshore = i * 0.86
            left = x - 3.7 - offshore * 0.61 + 0.17 * math.sin(i)
            right = x + 3.1 + offshore * 1.1
            # The harbour gradually meets the open sea beyond the boat's route.
            depth = -0.39 - 0.018 * offshore - 0.041 * max(0, offshore - 10)
            rows.append(
                [
                    (left + (right - left) * k, -d - offshore, depth)
                    for k in (0, 0.16, 0.47, 0.81, 1)
                ]
            )
        for i, (a, b) in enumerate(pairwise(rows)):
            for j, col in enumerate(("9cbaaa", "86afa5", "80aaa3", "a2bdac")):
                poly(scenery, [a[j], b[j], b[j + 1], a[j + 1]], col)
            if i % 2 == 1 and i < 21:
                px, py, h = a[2]
                water_patch(
                    group, f"Stroemung.Hafen.{i:02}", (px, py, h + 0.018), (2.15, 0.42)
                )
        for j, row in enumerate(rows[:12]):
            for side, point in enumerate((row[0], row[-1])):
                px, py, h = point
                sign = 1 if side == 0 else -1
                for m in range(3):
                    sx = px + sign * (0.09 + 0.13 * m)
                    sy = py - 0.20 * m
                    poly(
                        scenery,
                        [
                            (sx - 0.09, sy, h + 0.037),
                            (sx + 0.13, sy - 0.018, h + 0.037),
                            (sx + 0.07, sy - 0.05, h + 0.037),
                            (sx - 0.14, sy - 0.036, h + 0.037),
                        ],
                        "c9d1b6",
                    )
                if j % 2 == 0:
                    scenery.egg(
                        (px + sign * 0.22, py - 0.15, h + 0.01),
                        (0.17, 0.13, 0.057),
                        "a3ad9c",
                        8,
                        4,
                    )
        for j in range(12):
            scenery.board(
                (x - 2.5 + j * 0.23, y, 0.025),
                (0.22, 1.26, 0.14),
                "a68d6e" if j % 2 else "b19676",
                0.013,
            )
        for dx in (-2.52, 0.1):
            for dy in (-0.6, 0.6):
                scenery.limb(
                    (x + dx, y + dy, -1.05),
                    (x + dx, y + dy, 0.38),
                    0.093,
                    0.078,
                    "877762",
                    8,
                )
        quay = empty(group, "Kai.001.hallig")
        quay.location = (x, y, 0)
    scenery.finish()


def coast_backdrop(group):
    p = Part(group, "Wadden Sea, tidal flats and dunes")
    rng = random.Random(792)
    corners = [(-20.3, -12.3), (20.3, -12.3), (20.3, 12.3), (-20.3, 12.3)]
    edge = []
    for a, b in pairwise(corners + [corners[0]]):
        for i in range(32):
            t = i / 32
            edge.append((a[0] * (1 - t) + b[0] * t, a[1] * (1 - t) + b[1] * t))
    rings = []
    for offset, h in [
        (0, -0.96),
        (2, -0.95),
        (6, -0.99),
        (10, -1.02),
        (17, -1.04),
        (36, -1.08),
        (135, -1.1),
    ]:
        rings.append(
            [(x * (1 + offset / 20.3), y * (1 + offset / 12.3), h) for x, y in edge]
        )
    palettes = [
        ("abaf99", "b6b49b"),
        ("b4b6a2", "acb4a1"),
        ("a8b9ac", "a1b6ab"),
        ("92b3ad", "98b5ad"),
        ("8db0ad", "91b4b1"),
        ("8aaead", "8db0af"),
    ]
    for k, (inner, outer) in enumerate(pairwise(rings)):
        for i, a in enumerate(inner):
            j = (i + 1) % len(inner)
            poly(p, [a, outer[i], outer[j], inner[j]], rng.choice(palettes[k]))
    # A distant striped light stands on its own tide island behind the largest meadow.
    x, y = -13.6, 20.2
    dune(p, x, y, 5.1, 2.8, 1.42, rng, -0.95)
    base = 0.36
    for j in range(5):
        lo = base + 0.71 * j
        hi = lo + 0.71
        r = 0.51 - 0.051 * j
        vessel(
            p,
            (x, y, 0),
            [(lo, r), (hi, r - 0.047)],
            "b96650" if j % 2 else "e5d9bb",
            14,
        )
    vessel(
        p,
        (x, y, 0),
        [(3.90, 0.43), (4.03, 0.47), (4.06, 0.31), (4.52, 0.31)],
        "4c6866",
        14,
    )
    vessel(p, (x, y, 0), [(4.07, 0.275), (4.44, 0.27)], "ded0a0", 12)
    for k in range(8):
        a = TAU * k / 8
        p.limb(
            (x + 0.29 * math.cos(a), y + 0.29 * math.sin(a), 4.04),
            (x + 0.29 * math.cos(a), y + 0.29 * math.sin(a), 4.49),
            0.021,
            0.018,
            "536e69",
            5,
        )
    vessel(p, (x, y, 0), [(4.49, 0.40), (4.59, 0.41), (4.79, 0.084)], "a56652", 14)
    for side in (-1, 1):
        for j in range(6):
            xx = side * (21.9 + rng.uniform(0.9, 2.8))
            yy = -11 + j * 5.7
            dune(
                p,
                xx,
                yy,
                rng.uniform(2.1, 3.8),
                rng.uniform(1.45, 2.14),
                rng.uniform(0.69, 1.23),
                rng,
                -0.95,
            )
    for _ in range(480):
        x = rng.uniform(-56, 56)
        y = rng.uniform(-42, 52)
        if abs(x) < 21.0 and abs(y) < 13.8:
            continue
        span = rng.uniform(0.28, 1.6)
        poly(
            p,
            [
                (x - span, y, -0.91),
                (x, y + 0.034, -0.91),
                (x + span, y + 0.013, -0.91),
                (x + 0.12, y + 0.084, -0.91),
            ],
            rng.choice(["ccd1b9", "bbcbb9", "a6c4b8"]),
        )
    p.finish()
