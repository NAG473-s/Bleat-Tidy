"""The May orchards and lakeside estate, built on the shipped gameplay markers."""

import math
import random

from mathutils import Vector
from alm_props import blade, daisy, empty, vessel
from mesh_parts import Part, TAU, prepare_model, water_patch
from season_plants import point

SPRING = ("loewenzahnwiese", "laemmerweide", "aprilgarten", "laemmerpferch", "maiwiese")
SUMMER = ("kirschgarten", "rosengarten", "heckenzimmer", "spielplatz", "seegut")
LEAVES = ("579062", "74a66c", "94b778", "67975b")
BLOSSOMS = ("f5d6cd", "eab8b7", "fae6d3")


def tree(p, x, y, s, blossoms=True, seed=3):
    rng = random.Random(seed)

    def world(v):
        return (x + v[0] * s, y + v[1] * s, v[2] * s)

    def branch(a, b, r, thin):
        p.limb(world(a), world(b), r * s, thin * s, "775d49", 7)

    foot = (0, 0, 0)
    fork = (0.09, -0.04, 1.14)
    branch(foot, fork, 0.22, 0.15)
    for k in range(5):
        a = k * TAU / 5 + rng.uniform(-0.24, 0.24)
        knee = point(fork, a, 0.51, 0.49)
        tip = point(knee, a + 0.2, 0.37, 0.49 + rng.random() * 0.25)
        branch(fork, knee, 0.126, 0.082)
        branch(knee, tip, 0.084, 0.031)
        branch(knee, point(knee, a - 1, 0.32, 0.38), 0.052, 0.017)
        p.egg(world(tip), (0.83 * s, 0.70 * s, 0.45 * s), LEAVES[k % 4], 9, 4, a)
        for j in range(6):
            b = j * 2.4 + a
            clump = point(tip, b, 0.59 if j else 0.23, rng.uniform(0.0, 0.34))
            tint = BLOSSOMS[(k + j) % 3] if blossoms else LEAVES[(k + j + 1) % 4]
            p.egg(world(clump), (0.28 * s, 0.26 * s, 0.20 * s), tint, 7, 3, b)
            if blossoms and j % 2 == 0:
                pos = world(point(clump, b, 0.15, 0.12))
                daisy(p, pos, s * 0.12, "fff0de", "e6b16e", 5)
    p.egg(
        world((0, 0, 2.56)),
        (0.83 * s, 0.82 * s, 0.51 * s),
        BLOSSOMS[1] if blossoms else LEAVES[2],
        9,
        4,
    )


def rails(p, a, b, height=0.69, white=False):
    a, b = Vector(a), Vector(b)
    length = (b - a).length
    if length < 0.03:
        return
    n = max(1, math.ceil(length / 1.49))
    shades = ("e5d6ad", "d7c59f") if white else ("967452", "b99469")
    for j in range(n + 1):
        x, y = a.lerp(b, j / n)
        p.board(
            (x, y, height * 0.52), (0.105, 0.105, height * 1.04), shades[j % 2], 0.018
        )
        vessel(p, (x, y, height * 1.04), [(0, 0.078), (0.075, 0.016)], shades[1], 4)
    for h in (0.35, 0.76):
        p.limb((*a, height * h), (*b, height * h + 0.012), 0.039, 0.039, shades[1], 5)


def hedge_tile(p, x, y, length, width, height, vertical=False, index=0):
    def at(u, v, z):
        return (x + (v if vertical else u), y + (u if vertical else v), z)

    w, l = width, length

    # Sloped shoulders break up the clipped top; dense, darker growth stays at the base.
    def ring(sl, sw, h):
        return [
            at(u * l * sl / 2, v * w * sw / 2, h)
            for u, v in [
                (-0.92, -1),
                (0.92, -1),
                (1, -0.77),
                (1, 0.77),
                (0.92, 1),
                (-0.92, 1),
                (-1, 0.77),
                (-1, -0.77),
            ][:: (-1 if vertical else 1)]
        ]

    p.loops(
        [
            ring(0.96, 0.73, 0.04),
            ring(1, 1, height * 0.30),
            ring(1, 1, height * 0.77),
            ring(0.96, 0.80, height),
        ],
        ("537b51", "597e50", "608656")[index % 3],
    )
    for k in range(5):
        u = ((k + 0.5) / 5 - 0.5) * length
        v = math.sin(3.2 * k + index) * width * 0.23
        p.egg(
            at(u, v, height * 0.96),
            (min(0.26, length * 0.21), min(0.24, width * 0.41), 0.10),
            ("80a169", "71945e", "93aa6c")[(index + k) % 3],
            6,
            3,
        )


def gap_runs(lo, hi, gaps):
    last = lo
    for a, b in sorted(gaps):
        if b <= last or a >= hi:
            continue
        if a > last:
            yield last, a
        last = max(last, b)
    if last < hi:
        yield last, hi


def hedge_line(p, marker, bounds, height, gaps):
    x, y = marker.location[:2]
    dx, dy = marker.scale[:2]
    vertical = dy > dx
    pos, extent, limit = (y, dy, bounds[1]) if vertical else (x, dx, bounds[0])
    cuts = [
        (
            g.location[vertical] - g.scale[vertical],
            g.location[vertical] + g.scale[vertical],
        )
        for g in gaps
        if abs(x - g.location.x) <= dx + g.scale.x
        and abs(y - g.location.y) <= dy + g.scale.y
    ]
    for a, b in gap_runs(
        max(pos - extent, -limit - 0.28), min(pos + extent, limit + 0.28), cuts
    ):
        n = max(1, math.ceil(b - a))
        for k in range(n):
            mid = a + (k + 0.5) * (b - a) / n
            hedge_tile(
                p,
                x if vertical else mid,
                mid if vertical else y,
                (b - a) / n,
                min(dx, dy) * 2,
                height,
                vertical,
                k,
            )


def pen(p, marker, creep):
    x, y = marker.location[:2]
    dx, dy = marker.scale[:2]
    edges = [
        ((x - dx, y - dy), (x + dx, y - dy)),
        ((x - dx, y + dy), (x + dx, y + dy)),
        ((x - dx, y - dy), (x - dx, y + dy)),
        ((x + dx, y - dy), (x + dx, y + dy)),
    ]
    point2 = Vector(creep.location[:2])

    def projection(edge):
        a, b = map(Vector, edge)
        t = min(1, max(0, (point2 - a).dot(b - a) / (b - a).length_squared))
        return a.lerp(b, t)

    open_side = min(
        range(4), key=lambda i: (projection(edges[i]) - point2).length_squared
    )
    for i, edge in enumerate(edges):
        a, b = map(Vector, edge)
        if i != open_side:
            rails(p, a, b, 0.89, True)
            continue
        c = projection(edge)
        unit = (b - a).normalized()
        l, r = c - unit * 0.40, c + unit * 0.40
        rails(p, a, l, 0.89, True)
        rails(p, r, b, 0.89, True)
        for pos in (l, r):
            p.board((*pos, 0.36), (0.12, 0.12, 0.72), "957454")
        p.limb((*l, 0.65), (*r, 0.65), 0.075, 0.075, "eac7a0", 6)
        for side in (-1, 1):
            e = c + unit * side * 0.48
            p.limb((*e, 0.81), (*c, 1.03), 0.045, 0.045, "b77362", 5)


def flagged(p, a, b, colors):
    a, b = Vector(a), Vector(b)
    last = a
    for i in range(11):
        t = (i + 1) / 11
        v = a.lerp(b, t)
        v.z -= 0.34 * math.sin(t * math.pi)
        p.limb(last, v, 0.018, 0.018, "9a876a", 5)
        if i % 2:
            mid = (last + v) / 2
            n = len(p.vertices)
            p.vertices.extend((last, v, (mid.x, mid.y, mid.z - 0.29)))
            p.sheet((n, n + 1, n + 2), colors[i % len(colors)])
        last = v


def maypole(p):
    p.limb((0, 0, 0), (0, 0, 3.83), 0.105, 0.075, "e4cc9b", 8)
    for k in range(16):
        z = 0.18 + k * 0.215
        p.limb(
            (0, 0, z),
            (0, 0, z + 0.086),
            0.106 - 0.0018 * k,
            0.106 - 0.0018 * k,
            "b35c68",
            8,
        )
    for k in range(16):
        a = k * TAU / 16
        b = a + TAU / 16
        start, end = point((0, 0, 3.18), a, 0.67, 0), point((0, 0, 3.18), b, 0.67, 0)
        p.limb(start, end, 0.094, 0.084, ("53865c", "80a266")[k % 2], 7)
        if k % 2 == 0:
            daisy(
                p,
                point(start, a, 0.035, 0.077),
                0.108,
                ("e7a4a2", "f6e5bb")[k % 4 == 0],
                petals=5,
            )
            p.limb((0, 0, 3.62), start, 0.015, 0.015, "e8d8ae", 4)
    vessel(p, (0, 0, 3.84), [(0, 0.11), (0.16, 0.055), (0.25, 0.002)], "e5b55f", 8)


def bench(p, x, y):
    for dx in (-0.6, 0.6):
        for dy in (-0.17, 0.16):
            p.board((x + dx, y + dy, 0.25), (0.12, 0.12, 0.49), "796953")
        p.board((x + dx, y + 0.16, 0.56), (0.11, 0.11, 0.73), "796953")
    for dy in (-0.16, 0.02, 0.18):
        p.board((x, y + dy, 0.46), (1.6, 0.15, 0.09), "c8a479")
    for z in (0.72, 0.91):
        p.board((x, y + 0.2, z), (1.6, 0.085, 0.14), "c3966c")


def pier(p, x, y, length):
    for i in range(16):
        cy = y + length * (i + 0.5) / 16
        p.board(
            (x, cy, 0.16),
            (2.18, length / 16 - 0.013, 0.15),
            ("bc986a", "cfaa7b", "ac895e")[i % 3],
            0.02,
        )
    for dx in (-1.09, 1.09):
        for t in (0, 0.5, 1.0):
            p.limb(
                (x + dx, y + t * length, -0.22),
                (x + dx, y + t * length, 0.45),
                0.085,
                0.073,
                "886c4d",
                7,
            )


def garden(group, key):
    summer = key in SUMMER
    prepare_model(group, key, key)
    markers = {}
    for o in group.objects:
        markers.setdefault(o.name.split(".")[0], []).append(o)
    dx, dy = markers["Weide"][0].scale[:2]
    p = Part(group, "Living soil and stitched turf")
    p.board((0, 0, -0.37), (dx * 2 + 0.81, dy * 2 + 0.81, 0.70), "9f7858", 0.32)
    p.board(
        (0, 0, -0.09),
        (dx * 2 + 0.73, dy * 2 + 0.73, 0.17),
        "a0b877" if summer else "8eb677",
        0.24,
    )
    for hollow, o in enumerate(markers.get("Wuchs", [])):
        x, y = o.location[:2]
        w, h = o.scale[:2]
        p.board((x, y, -0.014), (2 * w, 2 * h, 0.044), "81ab78", 0.42)
        p.egg((x, y, -0.007), (w, h, 0.019), "78a779", 18, 3)
        for k in range(3):
            a = k * 2.39
            v = point((x, y, 0.043), a, min(w, h) * 0.47, 0)
            radius = 0.72 + 0.18 * k
            p.egg(v, (radius, 0.36, 0.009), "89b8bd", 11, 2)
            water_patch(
                group,
                f"Wasserkreis.{hollow:02}.{k:02}",
                (v[0], v[1], 0.057),
                (radius * 0.72, 0.30),
            )
            p.board((v[0] + 0.1, v[1], 0.054), (0.49, 0.036, 0.009), "c9ded0", 0.013)
    for o in markers.get("Blumen", []):
        x, y = o.location[:2]
        r = o.scale.x
        p.egg((x, y, -0.006), (r, r, 0.032), "a39c69" if summer else "94a56d", 17, 3)
    p.finish()
    p = Part(group, "Fences, fruit trees and landmarks")
    x, y = dx + 0.25, dy + 0.25
    rails(p, (-x, -y), (x, -y), 0.48, summer)
    rails(p, (-x, -y), (-x, y), 0.61, summer)
    rails(p, (x, -y), (x, y), 0.61, summer)
    if key == "seegut":
        rails(p, (-x, y), (-1.18, y), 0.64, True)
        rails(p, (1.18, y), (x, y), 0.64, True)
    else:
        rails(p, (-x, y), (x, y), 0.67, summer)
    for o in markers.get("Mauer", []):
        hedge_line(p, o, (dx, dy), 0.57, markers.get("Luecke", []))
    for o in markers.get("Block", []):
        hedge_line(p, o, (dx, dy), 1.80 if summer else 0.87, [])
    for i, o in enumerate(markers.get("Baum", [])):
        x, y = o.location[:2]
        if key == "maiwiese" and abs(x) + abs(y) < 0.1:
            maypole(p)
            empty(group, "Maifest").location = (x, y, 0)
        else:
            tree(p, x, y, o.scale.x * 1.68, True, 17 + i * 7)
    for a, b in zip(markers.get("Pferch", []), markers.get("Schlupf", [])):
        pen(p, a, b)
    for o in markers.get("Floss", []):
        pier(p, *o.location[:2], 3.75)
    if key == "spielplatz":
        # Play furniture sits in its own strip outside the playable lawn.
        y = dy + 1.15
        p.board((-1, y, 0.15), (2.5, 1.44, 0.28), "b68758", 0.11)
        p.board((-1, y, 0.30), (2.29, 1.24, 0.035), "e5cb8b", 0.07)
        vessel(p, (-0.8, y, 0.32), [(0, 0.12), (0.18, 0.16)], "cb7660", 8)
        bench(p, 1.9, y)
    p.finish()


def house(p, x, y, s, estate=False):
    w, d, h = (3.1, 1.28, 1.78) if estate else (1.35, 1.0, 1.43)

    def board(a, b, c, ww, dd, hh, tint):
        p.board((x + a * s, y + b * s, c * s), (ww * s, dd * s, hh * s), tint, 0.04 * s)

    board(0, 0, h / 2, w * 2, d * 2, h, "efdcb9" if estate else "e5d5b6")
    # Roof ridge travels east-west with a gable on either end.
    n = len(p.vertices)
    p.vertices.extend(
        [
            (x + u * s, y + v * s, z * s)
            for u, v, z in [
                (-w - 0.2, -d - 0.17, h),
                (w + 0.2, -d - 0.17, h),
                (w + 0.2, 0, h + 0.89),
                (-w - 0.2, 0, h + 0.89),
                (-w - 0.2, d + 0.17, h),
                (w + 0.2, d + 0.17, h),
            ]
        ]
    )
    for f, col in [
        ((0, 1, 2, 3), "a06d60" if estate else "b78067"),
        ((3, 2, 5, 4), "8f6c62"),
        ((0, 3, 4), "ebceaa"),
        ((5, 2, 1), "ebceaa"),
    ]:
        p.face(tuple(n + i for i in f), col)
    for a in range(-2, 3):
        at = a * w * 0.37
        if a == 0:
            board(at, -d - 0.025, 0.47, 0.42, 0.09, 0.91, "7b6658")
        else:
            board(at, -d - 0.025, 0.86, 0.37, 0.075, 0.46, "647f80")
            board(at, -d - 0.065, 0.86, 0.044, 0.035, 0.47, "e8c99d")
        if not estate:
            board(at + 0.27, -d - 0.027, h * 0.5, 0.06, 0.065, h, "8a6c58")
    board(0, -d - 0.03, 1.26, 2 * w, 0.07, 0.07, "aa8f75")
    board(w * 0.6, d * 0.30, h + 0.56, 0.30, 0.32, 0.94, "af8971")
    if estate:
        board(0, -d - 0.72, 0.11, 2 * w + 1.0, 1.48, 0.22, "d2b992")
        for a in (-2.4, -1.2, 0, 1.2, 2.4):
            board(a, -d - 1.25, 0.36, 0.15, 0.15, 0.52, "ecd9b0")
        board(0, -d - 1.25, 0.61, 5.1, 0.10, 0.10, "d1b78e")


def backdrop(group, summer):
    p = Part(group, "The country beyond the garden fence")
    rng = random.Random(606 if summer else 505)
    # Four strips leave the entire playable 40 by 24 metre centre open.
    for x, y, w, d in [
        (0, 23, 76, 21.5),
        (0, -22.5, 76, 20.5),
        (-29, 0, 17.5, 24.5),
        (29, 0, 17.5, 24.5),
    ]:
        lake = summer and y > 0
        p.board(
            (x, y, -0.44),
            (w, d, 0.46),
            "77aaa7" if lake else ("aeb47a" if summer else "a4bb87"),
            0.13,
        )
    for k in range(120):
        x, y = rng.uniform(-35, 35), rng.uniform(12.5, 31)
        if summer:
            p.egg(
                (x, y, -0.197),
                (rng.uniform(0.24, 1.28), rng.uniform(0.027, 0.11), 0.014),
                ("a1c8b7", "8db9ad", "c5d5b8")[k % 3],
                7,
                2,
            )
        elif k % 4 == 0:
            p.egg((x, y, -0.24), (1.7, 0.73, 0.11), "95af79", 9, 3)
    if summer:
        for x, y in [(-17, 13.4), (-10, 14.4), (4, 13.3), (14, 13.7), (20, 13.4)]:
            for j in range(22):
                xx = x + rng.uniform(-1.25, 1.25)
                yy = y + rng.uniform(-0.36, 0.62)
                h = rng.uniform(0.34, 0.79)
                blade(
                    p,
                    (xx, yy, -0.20),
                    (xx + 0.12, yy + 0.06, h),
                    0.043,
                    "81945e",
                    "a6b27a",
                )
                if j % 4 == 0:
                    p.limb(
                        (xx, yy, h * 0.42),
                        (xx + 0.06, yy, h + 0.09),
                        0.026,
                        0.018,
                        "897354",
                        5,
                    )
        house(p, 15, 28, 1.34, True)
        for x, y in [
            (23, -5),
            (24, 1),
            (24, 7),
            (-24, 10),
            (-23, 4),
            (-24, -3),
            (-21, 24),
            (5, 26),
        ]:
            p.limb((x, y, -0.2), (x, y, 2.9), 0.17, 0.09, "87765b", 7)
            for i in range(3):
                p.egg(
                    (
                        x + 0.16 * math.cos(i * 2.4),
                        y + 0.18 * math.sin(i * 2.4),
                        2.6 + i * 0.6,
                    ),
                    (0.88 - i * 0.12, 0.85 - i * 0.13, 1.45 - i * 0.13),
                    LEAVES[i],
                    8,
                    5,
                )
        for side in (-1, 1):
            for j in range(10):
                p.board(
                    (side * (24 + j * 0.75), -8, -0.165),
                    (0.48, 9, 0.10),
                    ("cab575", "ddc585")[j % 2],
                )
    else:
        for x, y, s in [
            (-12, 18, 1.23),
            (-7, 20, 0.96),
            (3, 21, 1.13),
            (12, 19, 1),
            (16, 21, 1.12),
        ]:
            house(p, x, y, s)
        for k, (x, y) in enumerate(
            [
                (-17, 15),
                (-4, 16),
                (8, 16),
                (18, 15),
                (-23, 5),
                (-23, -2),
                (24, 7),
                (23, -3),
            ]
        ):
            tree(p, x, y, 0.81 + 0.20 * (k % 2), True, k + 51)
    p.finish()
