"""Village carpentry, wind-cut ice and snow-laden firs for the five winter pastures."""

import math
import random

from alm_landscape import poly
from alm_props import blade, empty
from mesh_parts import Part, TAU, prepare_model
from orchard_foliage import conifer_tip

GARDENS = {
    "winterweide": "Die Winterweide",
    "dorfteich": "Der Dorfteich",
    "tannenhof": "Der Tannenhof",
    "rodelhang": "Der Rodelhang",
    "winterhof": "Der Winterhof",
}
SKY = "dce6ec"
POWDER, BLUE, NEEDLE, BARK = "f1f3ed", "c6d9df", "416b62", "82634f"


def fir(p, x, y, s, rng, base=0, *, distant=False):
    """Whorls of drooping branch tips, with snow lying only on the upper shelves."""
    p.limb((x, y, base), (x, y, base + 3.1 * s), 0.19 * s, 0.045 * s, BARK, 8)
    for k in range(5):
        h = 0.60 + 0.49 * k
        radius = (1.05 - 0.17 * k) * s
        a = rng.random() * TAU
        rays = 9
        ring, middle, high, snow_edge = [], [], [], []
        for j in range(2 * rays):
            t = a + j * math.pi / rays
            reach = (rng.uniform(0.88, 1.09) if j % 2 == 0 else 0.60) * radius
            dx, dy = math.cos(t) * reach, math.sin(t) * reach
            z = base + (h + (0.16 if j % 2 else rng.uniform(-0.17, 0.03))) * s
            ring.append((x + dx, y + dy, z))
            middle.append((x + dx * 0.53, y + dy * 0.53, z + 0.47 * s))
            high.append((x + dx * 0.13, y + dy * 0.13, z + 0.82 * s))
            snow_edge.append((x + dx * 0.83, y + dy * 0.83, z + 0.18 * s))
        for j in range(2 * rays):
            n = (j + 1) % (2 * rays)
            tips = (k in (1, 3) and j in (0, 8)) if distant else (j % 4 == 0 and k < 4)
            if tips:
                conifer_tip(p, ring[j], a + j*math.pi/rays, s*(.32-.044*k), snowy=True)
            poly(p, [(x, y, base + h * s + 0.2 * s), ring[n], ring[j]], "344f50")
            poly(p, [ring[j], ring[n], snow_edge[n], snow_edge[j]], ["47685c", "55776a", "41655d"][j % 3])
            poly(p, [snow_edge[j], snow_edge[n], middle[n], middle[j]], [BLUE, "dbe5e5", "e5edeb"][j % 3])
            poly(p, [middle[j], middle[n], high[n], high[j]], POWDER)
            poly(p, [high[j], high[n], (x, y, base + (h + 0.9) * s)], "e7eee9")


def orchard_tree(p, x, y, s, rng, base=-0.54):
    p.limb((x, y, base), (x + 0.09 * s, y, base + 1.50 * s), 0.22 * s, 0.15 * s, "6f6259")
    for j in range(6):
        a = j * TAU / 6 + rng.uniform(-0.23, 0.23)

        def at(r, h, t=a):
            return (x + s * r * math.cos(t), y + s * r * math.sin(t), base + h * s)

        knee, elbow = at(0.50, 1.72), at(0.95, 2.18)
        p.limb(at(0.06, 1.18), knee, 0.125 * s, 0.092 * s, BARK)
        p.limb(knee, elbow, 0.092 * s, 0.057 * s, "796858")
        for dt in [-0.29, 0.21]:
            tip = at(1.37, 2.59 + rng.random() * 0.42, a + dt)
            p.limb(elbow, tip, 0.05 * s, 0.016 * s, "796b64", 5)
            p.limb(at(0.64, 1.86), at(0.98, 2.50, a + dt * 0.62), 0.041 * s, 0.008 * s, "857168", 5)
        p.limb(at(0.53, 1.79), at(0.91, 2.18), 0.052 * s, 0.03 * s, "d6dedc", 6)


def rail(p, x, y, u, v, rng):
    n = max(1, round(math.hypot(u - x, v - y) / 2.12))

    def at(j, h):
        return (x + (u - x) * j / n, y + (v - y) * j / n, h)

    for i in range(n + 1):
        a, b, h = at(i, rng.uniform(0.65, 0.80))
        p.board((a, b, h / 2), (0.14, 0.16, h), "91705b", 0.025)
        p.egg((a, b, h + 0.012), (0.105, 0.11, 0.050), POWDER, 8, 3)
    for i in range(n):
        for h in (0.28, 0.55):
            p.limb(at(i, h), at(i + 1, h + 0.012), 0.054, 0.052, "a28468", 6)
        p.limb(at(i + 0.02, 0.595), at(i + 0.98, 0.605), 0.042, 0.034, "dde6e3", 6)


def roof(p, x, y, w, d, eave, rise, base=0):
    """Two faced pitches with deep blue eaves and a scalloped lip of snow."""
    for side in (-1, 1):
        edge = y + side * d * 0.5
        ridge = base + eave + rise
        low = base + eave
        points = [
            (x - w / 2, y, ridge),
            (x + w / 2, y, ridge),
            (x + w / 2, edge, low),
            (x - w / 2, edge, low),
        ]
        if side < 0:
            points.reverse()
        poly(p, points, "705854")
        poly(p, [(a, b, c + 0.115) for a, b, c in points], "f4f1e7" if side < 0 else "d4e0e1")
        p.board((x, edge, low + 0.02), (w, 0.132, 0.18), "776761")
        p.board((x, edge, low + 0.132), (w + 0.025, 0.15, 0.11), BLUE)
        for j in range(int(w * 2)):
            f = (j + 0.5) / (int(w * 2))
            p.egg(
                (x - w / 2 + f * w, edge, low + 0.14),
                (0.22, 0.11, 0.077 + 0.030 * math.sin(j * 2.7)),
                POWDER,
                7,
                3,
            )
        for end in (-1, 1):
            p.limb(
                (x + end * w / 2, y, ridge + 0.05),
                (x + end * w / 2, edge, low + 0.05),
                0.09,
                0.07,
                "ab927d",
                6,
            )


def wreath(p, x, y, h, s):
    for j in range(15):
        a = j * TAU / 15
        px, pz = x + 0.29 * s * math.cos(a), h + 0.29 * s * math.sin(a)
        p.egg((px, y, pz), (0.094 * s, 0.072 * s, 0.072 * s), ["436e57", "567e60"][j % 2], 7, 4, a)
        if j % 3 == 0:
            p.egg((px, y - 0.06 * s, pz), (0.041 * s, 0.033 * s, 0.040 * s), "b5524b", 7, 4)
    for side in [-1, 1]:
        poly(
            p,
            [
                (x, y - 0.08 * s, h + 0.26 * s),
                (x + side * 0.17 * s, y - 0.08 * s, h + 0.37 * s),
                (x + side * 0.14 * s, y - 0.08 * s, h + 0.20 * s),
            ],
            "bb574a",
        )


def house(p, x, y, w, d, h, colour, stable=False, base=0, church=False):
    """Front gable, timber bracing, inset casements and a snow-covered masonry chimney."""
    top = base + h
    front = y - d / 2 - 0.022
    rise = 0.39 * d
    p.board((x, y, base + h * 0.5), (w, d, h), colour, 0.035)
    for side in [-1, 1]:
        xx = x + side * w / 2
        poly(p, [(xx, y - d / 2, top - 0.01), (xx, y + d / 2, top - 0.01), (xx, y, top + rise)], colour)
        p.board((xx, front, base + h * 0.5), (0.13, 0.12, h), "765c4f")
    p.board((x, front, base + 0.14), (w, 0.12, 0.27), "877c70")
    p.board((x, front, top - 0.16), (w, 0.15, 0.15), "705849")
    if stable:
        p.board((x, front - 0.05, base + 1.02), (w * 0.42, 0.10, 2.04), "5a473e")
        for j in range(8):
            xx = x + w * (j - 3.5) * 0.045
            p.board((xx, front - 0.13, base + 0.94), (w * 0.040, 0.085, 1.84), ["997054", "a98060"][j % 2])
        for side in [-1, 1]:
            p.limb(
                (x + side * 0.10, front - 0.20, base + 0.21),
                (x + side * w * 0.17, front - 0.20, base + 1.68),
                0.065,
                0.062,
                "71584d",
            )
        wreath(p, x, front - 0.24, base + 1.76, 1.33)
    for side in [-1, 1]:
        xx = x + side * w * 0.329
        for direction in [-1, 1]:
            p.limb(
                (xx, front, base + 0.28),
                (xx + direction * w * 0.13, front, base + h * 0.95),
                0.067,
                0.07,
                "81624e",
            )
        p.board((xx, front - 0.085, base + h * 0.58), (0.61, 0.14, 0.76), "76594d")
        p.board((xx, front - 0.17, base + h * 0.58), (0.48, 0.06, 0.60), "ffd891")
        p.board((xx, front - 0.207, base + h * 0.58), (0.044, 0.045, 0.62), "91684d")
        p.board((xx, front - 0.207, base + h * 0.58), (0.50, 0.04, 0.055), "91684d")
        p.board((xx, front - 0.16, base + h * 0.58 - 0.39), (0.73, 0.24, 0.085), "e3e5da")
    if stable:
        # A scalloped fir swag over the stall door, with paired red berries and ribbon ends.
        for j in range(29):
            f = j / 28
            xx = x + (f - 0.5) * w * 0.87
            hh = top - 0.12 - 0.25 * math.sin(math.pi * f)
            p.egg(
                (xx, front - 0.16, hh), (0.141, 0.102, 0.107), ["4e7157", "628361", "486d55"][j % 3], 7, 4
            )
            if j % 4 == 0:
                p.egg((xx - 0.036, front - 0.253, hh - 0.026), (0.035, 0.035, 0.040), "c06652", 7, 3)
                p.egg((xx + 0.023, front - 0.243, hh + 0.001), (0.031, 0.029, 0.038), "ae5248", 6, 3)
        for side in (-1, 1):
            xx = x + side * w * 0.43
            poly(
                p,
                [
                    (xx - 0.063, front - 0.26, top - 0.12),
                    (xx + 0.06, front - 0.26, top - 0.12),
                    (xx + side * 0.10, front - 0.26, top - 0.49),
                ],
                "b55d4e",
            )
    if not stable:
        p.board((x, front - 0.07, base + h * 0.34), (w * 0.19, 0.12, h * 0.68), "816750")
    roof(p, x, y, w + 0.54, d + 0.55, h, rise, base)
    if church:
        xx = x + w * 0.32
        p.board((xx, y, top + 1.02), (1.40, 1.45, 3.0), "e1d4b8")
        for side in [-1, 1]:
            p.board((xx + side * 0.29, y - 0.735, top + 1.91), (0.28, 0.07, 0.63), "5c6562")
        p.loops(
            [
                [(xx + dx * r, y + dy * r, top + hh) for dx, dy in [(-1, -1), (1, -1), (1, 1), (-1, 1)]]
                for r, hh in [(0.94, 2.48), (0.71, 2.71), (0.10, 4.52), (0.028, 4.78)]
            ],
            "648081",
        )
        p.limb((xx, y, top + 4.70), (xx, y, top + 5.25), 0.037, 0.03, "b78d58")
        p.limb((xx - 0.17, y, top + 5.07), (xx + 0.17, y, top + 5.07), 0.033, 0.033, "b78d58")
    else:
        xx = x - w * 0.29
        p.board((xx, y + 0.28, top + rise + 0.12), (0.39, 0.45, 0.93), "a78373")
        p.board((xx, y + 0.28, top + rise + 0.59), (0.49, 0.54, 0.11), "e3e7e1")
        if not stable:
            for j in range(5):
                p.egg(
                    (xx + 0.10 * j**1.48, y + 0.28 + 0.06 * j, top + rise + 0.91 + 0.34 * j),
                    (0.15 + 0.065 * j, 0.13 + 0.047 * j, 0.22 + 0.04 * j),
                    ["d2d7d4", "d9deda", "e1e4df"][min(j // 2, 2)],
                    9,
                    4,
                )


def pond(p, x, y, w, d, rng, run=False):
    """Bevel just the corners of the collision rectangle; every part of the ice stays legible."""
    cut = min(w, d) * 0.14
    corners = [
        (-w + cut, -d),
        (w - cut, -d),
        (w, -d + cut),
        (w, d - cut),
        (w - cut, d),
        (-w + cut, d),
        (-w, d - cut),
        (-w, -d + cut),
    ]
    rings = [
        [(x + a * k, y + b * k, h) for a, b in corners]
        for k, h in [(1, 0.031), (0.963, 0.042), (0.84, 0.045)]
    ]
    for outer, inner, c in zip(rings, rings[1:], ["b8d5d8", "80b5c3"]):
        for j in range(8):
            n = (j + 1) % 8
            poly(p, [outer[j], outer[n], inner[n], inner[j]], c)
    # Thin overlapping swathes change from glacier blue to milky turquoise along the shore.
    inner = [(x + (a - x) * 0.59, y + (b - y) * 0.57, h + 0.001) for a, b, h in rings[-1]]
    for j in range(8):
        n = (j + 1) % 8
        poly(
            p,
            [rings[-1][j], rings[-1][n], inner[n], inner[j]],
            ["83b2bf", "86b6c1", "88b6c1", "80b0bd", "87b7c3", "88b8c2", "83b3bc", "80aebb"][j],
        )
        poly(
            p,
            [inner[j], inner[n], (x - 0.11 * w, y + 0.09 * d, 0.047)],
            ["80afbb", "82b1bc", "85b2bd", "80afbb"][j % 4],
        )
    if not run:
        for i in range(9):
            px, py = x + rng.uniform(-0.83, 0.83) * w, y + rng.uniform(-0.78, 0.78) * d
            for k in range(2 + i % 4):
                bx, by = px + rng.uniform(-0.26, 0.26), py + rng.uniform(-0.17, 0.17)
                radius = rng.uniform(0.028, 0.071)
                # A soft blue disc with a sliver of frost on its sunlit lip.
                p.egg((bx, by, 0.048), (radius, radius * 0.73, 0.004), "a6c8ce", 8, 3)
                p.limb(
                    (bx - radius * 0.7, by, 0.054),
                    (bx - radius * 0.42, by + radius * 0.53, 0.054),
                    0.007,
                    0.004,
                    "c7dcdb",
                    5,
                )
    for _ in range(round(w * d * 0.7)):
        px, py = x + rng.uniform(-0.90, 0.90) * w, y + rng.uniform(-0.84, 0.84) * d
        span = rng.uniform(0.18, 0.67)
        blade(
            p,
            (px - span, py, 0.049),
            (px + span, py + 0.065, 0.049),
            0.016,
            rng.choice(["99c2ca", "8ab8c3", "a3c8ce"]),
        )
    # Long tapering fractures in the pond, or two parallel polished runners on the sled track.
    for j in range(2 if run else 5):
        bx = x - w * 0.82 if run else x + rng.uniform(-0.76, 0.14) * w
        by = y + (-0.26 if j == 0 else 0.26) if run else y + rng.uniform(-0.58, 0.58) * d
        for k in range(4):
            ex = bx + (w * 0.41 if run else w * 0.14)
            ey = by + (0 if run else rng.uniform(-0.19, 0.19) * d)
            p.limb(
                (bx, by, 0.054),
                (ex, ey, 0.054),
                0.025 if run else 0.018,
                0.020 if run else 0.010,
                "d7e8e4",
                5,
            )
            if k == 1 and not run:
                p.limb((ex, ey, 0.056), (ex + 0.13 * w, ey + 0.22 * d, 0.055), 0.016, 0.002, "bbd6d8", 5)
            bx, by = ex, ey
    if not run:
        for i in range(5):
            px = x + (i - 2) * w * 0.36
            py = y + d * 0.945
            for _ in range(13):
                bx, by = px + rng.uniform(-0.27, 0.27), py + rng.uniform(-0.13, 0.14)
                high = rng.uniform(0.31, 0.82)
                tip = (bx + 0.09, by + 0.036, high)
                p.limb((bx, by, 0.035), tip, 0.014, 0.009, "a2865e", 5)
                if rng.random() < 0.54:
                    p.limb(tip, (tip[0] + 0.018, tip[1], high + 0.12), 0.030, 0.025, "89684d", 6)
                blade(p, (bx, by, 0.04), (bx - 0.18, by + 0.05, high * 0.59), 0.022, "b49a68")


def hay_rack(p, x, y):
    for side in [-1, 1]:
        for dx in [-0.96, 0.96]:
            p.limb((x + dx, y + side * 0.38, 0), (x + dx, y - side * 0.42, 1.05), 0.075, 0.055, "87634d")
        p.limb((x - 1.10, y + side * 0.39, 0.95), (x + 1.10, y + side * 0.39, 0.95), 0.064, 0.061, "a17c57")
        for j in range(9):
            dx = (j - 4) * 0.24
            p.limb((x + dx, y, 0.33), (x + dx, y + side * 0.385, 0.96), 0.029, 0.025, "bc9467", 6)
    p.egg((x, y, 0.80), (1.04, 0.36, 0.33), "c6a960", 12, 5)
    for j in range(26):
        a = j * 2.3999
        dx = 0.95 * math.sin(j * 7.7)
        blade(
            p,
            (x + dx, y + 0.25 * math.cos(a), 0.78),
            (x + dx + 0.14 * math.cos(a), y + 0.38 * math.sin(a), 1.07 + 0.12 * math.sin(a)),
            0.024,
            "dec787",
        )
    for dx in [-1.04, 1.04]:
        p.limb((x + dx, y, 0.08), (x + dx, y, 1.51), 0.07, 0.05, BARK)
    roof(p, x, y, 2.66, 1.33, 1.35, 0.35)


def sled(p, x, y):
    for side in [-1, 1]:
        xx = x + side * 0.28
        for a, b in [
            ((xx, y - 0.54, 0.08), (xx, y + 0.56, 0.08)),
            ((xx, y - 0.54, 0.08), (xx, y - 0.73, 0.25)),
            ((xx, y - 0.73, 0.25), (xx, y - 0.68, 0.34)),
        ]:
            p.limb(a, b, 0.038, 0.033, "a95046", 6)
        for dy in [-0.39, 0.38]:
            p.limb((xx, y + dy, 0.08), (xx, y + dy, 0.31), 0.034, 0.046, "936f54", 6)
        p.board((x, y + side * 0.36, 0.29), (0.70, 0.10, 0.08), "805d49")
    for j in range(4):
        p.board((x + (j - 1.5) * 0.15, y, 0.35), (0.127, 1.06, 0.070), ["c08162", "b87253"][j % 2])
    for side in [-1, 1]:
        p.limb((x + side * 0.26, y - 0.54, 0.29), (x, y - 0.96, 0.10), 0.011, 0.011, "d2b185", 5)


def garden(group, key, index):
    prepare_model(group, key, key)
    rng = random.Random(3810 + index)
    points = {}
    for o in group.objects:
        points.setdefault(o.name.split(".")[0], []).append((*o.location[:2], *o.scale[:2]))
    _, _, w, d = points["Weide"][0]
    p = Part(group, "Frozen turf | roots, loam and hewn sod edge")
    p.board((0, 0, -0.55), (2 * w + 0.2, 2 * d + 0.20, 1.08), "998b76", 0.17)
    p.board((0, 0, -0.093), (2 * w + 0.18, 2 * d + 0.18, 0.18), "87926f", 0.085)
    # A quiet, mottled sward underneath the living plants. Its highest face is below ground.
    nx, ny = round(w / 1.48), round(d / 1.32)
    rows = []
    for j in range(ny + 1):
        rows.append(
            [
                (
                    -w + 2 * w * i / nx + (rng.uniform(-0.38, 0.38) if 0 < i < nx else 0),
                    -d + 2 * d * j / ny + (rng.uniform(-0.28, 0.28) if 0 < j < ny else 0),
                    -0.002,
                )
                for i in range(nx + 1)
            ]
        )
    for a, b in zip(rows, rows[1:]):
        for i in range(nx):
            poly(
                p,
                [a[i], a[i + 1], b[i + 1], b[i]],
                rng.choice(["88926f", "8a9472", "8c9674", "87916e", "8d9675"]),
            )
    p.finish()
    p = Part(group, "Pasture fence | frosted rails and split gateposts")
    for a, b, c, e in [(-w, -d, w, -d), (-w, d, w, d), (-w, -d, -w, d), (w, -d, w, d)]:
        rail(p, a, b, c, e, rng)
    p.finish()
    for i, (x, y, r, _) in enumerate(points["Baum"]):
        p = Part(group, f"Fir or pond stone {i + 1}")
        if r < 0.5:
            p.egg((x, y, 0.28), (r * 1.12, r * 0.88, 0.44), "76888b", 9, 4, 0.32 * i)
            p.egg((x - 0.04, y + 0.015, 0.55), (r * 0.87, r * 0.68, 0.18), "cbd8d8", 9, 4)
        else:
            p.egg((x, y, 0.006), (0.98, 0.88, 0.015), "7d8065", 12, 3, 0.4 * i)
            fir(p, x, y, rng.uniform(0.91, 1.12), rng)
        p.finish()
    for i, (x, y, wid, deep) in enumerate(points.get("Eis", [])):
        p = Part(group, f"Glacial blue | pond or runners {i + 1}")
        pond(p, x, y, wid, deep, rng, key == "rodelhang")
        if key == "rodelhang":
            # A scarlet sled leans on the west wall, inside the existing blocked strip.
            parked = Part(group, "Sled | curled runners, beech slats and hemp pull rope")
            sled(parked, 0, 0)
            obj = parked.finish()
            obj.location = (-4.03, y, 0.55)
            obj.rotation_euler.y = 1.09
        p.finish()
    for i, (x, y, wid, deep) in enumerate(points.get("Block", [])):
        p = Part(group, f"Winter carpentry and banks {i + 1}")
        if key == "winterweide":
            hay_rack(p, x, y)
        elif key == "winterhof" and deep > 1:
            house(p, x, y, wid * 2, deep * 2, 2.33, "b49877", True)
        elif key == "winterhof":
            rail(p, x - wid, y, x + wid, y, rng)
        else:
            # One gently undulating crest per blocked section; keep the passage edges precise.
            rows = []
            for j in range(math.ceil(2 * deep / 0.62) + 1):
                yy = y - deep + 2 * deep * j / math.ceil(2 * deep / 0.62)
                h = rng.uniform(0.58, 0.78)
                rows.append(
                    [
                        (x + a, yy, b)
                        for a, b in [
                            (-0.30, 0.025),
                            (-0.21, h * 0.53),
                            (-0.10, h),
                            (0.075, h + 0.035),
                            (0.23, h * 0.57),
                            (0.30, 0.025),
                        ]
                    ]
                )
            for a, b in zip(rows, rows[1:]):
                for k, c in enumerate(["b5cbd0", "cfdee0", POWDER, "e2ebe8", "bdced5"]):
                    poly(p, [a[k], a[k + 1], b[k + 1], b[k]], c)
            poly(p, rows[0], "b6cbd3")
            poly(p, rows[-1][::-1], "c7d7da")
        p.finish()
    if key == "winterhof":
        empty(group, "Fest.winterhof").location = (15, -3.35, 0)


def backdrop(group):
    rng = random.Random(38491)
    p = Part(group, "Winter valley | snowfields, lanes and distant ridges")
    p.board((0, 0, -1.30), (152, 135, 1.39), "cbd9dc", 0.25)
    for j in range(3):
        for i in range(8):
            x = -77 + i * 22 + j * 1.8
            y = 34 + j * 8 + rng.uniform(-3, 3)
            p.egg(
                (x, y, -2.8),
                (rng.uniform(14, 22), rng.uniform(7, 11), rng.uniform(4.2, 8.0)),
                ["dbe5e6", "c8d8de", "b4c9d2"][2 - j],
                12,
                5,
                0.3 * i,
            )
    for side in [-1, 1]:
        for j in range(11):
            x = side * rng.uniform(24, 56)
            y = rng.uniform(-27, 32)
            p.egg(
                (x, y, -1.66),
                (rng.uniform(2, 6), rng.uniform(1, 4), rng.uniform(1.04, 1.34)),
                "e0e7e5",
                11,
                4,
            )
    p.finish()
    p = Part(group, "Village | warm windows, church bells and chimney smoke")
    sites = [
        (-18, 17.2, 4.6, 3.2),
        (-10, 22, 4.2, 3.4),
        (-2.8, 19.5, 4.1, 3.3),
        (7.5, 23, 4.3, 3.5),
        (16.7, 18.3, 4.7, 3.5),
        (-25, 7, 3.7, 3.1),
        (26, 4, 4.2, 3.3),
        (26, -8, 3.8, 3.1),
    ]
    for i, (x, y, w, d) in enumerate(sites):
        house(
            p,
            x,
            y,
            w,
            d,
            2.05 + rng.random() * 0.66,
            ["c8b49b", "e0d0b1", "bdaca0"][i % 3],
            base=-0.60,
            church=i == 2,
        )
    p.finish()
    p = Part(group, "Orchards and fir windbreaks")
    for i in range(69):
        if i < 36:
            x, y = rng.uniform(-42, 42), rng.uniform(14.5, 32)
        else:
            x, y = (-1 if i % 2 else 1) * rng.uniform(22.9, 37), rng.uniform(-25, 17)
        if any(abs(x - cx) < w * 0.65 and abs(y - cy) < d * 0.67 for cx, cy, w, d in sites):
            continue
        if i % 4 == 0:
            orchard_tree(p, x, y, rng.uniform(0.82, 1.37), rng)
        else:
            fir(p, x, y, rng.uniform(0.78, 1.56), rng, -0.59, distant=True)
    p.finish()
