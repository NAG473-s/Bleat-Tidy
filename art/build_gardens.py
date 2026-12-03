"""Rebuild the four commissioned gardens and their six interactive meshes in Blender."""

import math
import random
import sys
from itertools import pairwise
from pathlib import Path

import bpy
from mathutils import Vector

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
from mesh_parts import Part, export_model, prepare_model

MODELS = ART.parent / "assets" / "models"
TAU = math.tau
rng = random.Random(2701)


def ring(x, y, z, radius, sides):
    return [
        (x + radius * math.cos(i * TAU / sides), y + radius * math.sin(i * TAU / sides), z)
        for i in range(sides)
    ]


def turned(p, x, y, profile, colour, sides=16):
    p.loops([ring(x, y, height, radius, sides) for height, radius in profile], colour)


def panel(p, x, y, profile, depth, colour):
    """Extrude a front elevation (x, height) back along the Blender Y axis."""
    start = len(p.vertices)
    count = len(profile)
    for offset in (0, depth):
        p.vertices.extend((x + dx, y + offset, h) for dx, h in profile)
    p.face(tuple(start + i for i in range(count)), colour)
    p.face(tuple(start + i + count for i in reversed(range(count))), colour)
    for i in range(count):
        j = (i + 1) % count
        p.face((start + j, start + i, start + i + count, start + j + count), colour)


def roof(p, x, y, w, d, eaves, rise, tile, seam):
    def corners(depth, h):
        return [
            (x - w / 2, y - depth / 2, h),
            (x + w / 2, y - depth / 2, h),
            (x + w / 2, y + depth / 2, h),
            (x - w / 2, y + depth / 2, h),
        ]

    p.loops([corners(d, eaves), corners(d, eaves + 0.09), corners(0.06, eaves + rise)], tile)
    for side in (-1, 1):
        for row in (0.25, 0.53, 0.8):
            ry = y + side * (d / 2 - 0.03) * row
            rh = eaves + rise - row * (rise - 0.09)
            p.limb((x - w / 2, ry, rh), (x + w / 2, ry, rh), 0.026, 0.026, seam, 6)
    p.limb((x - w / 2, y, eaves + rise), (x + w / 2, y, eaves + rise), 0.065, 0.065, seam, 8)


def base(group, rails, posts):
    p = Part(group, "Turf and earth")
    for h, z, inset, colour in [
        (0.56, -0.69, 0.16, "936943"),
        (0.34, -0.36, 0.06, "c39361"),
        (0.22, -0.11, 0, "93b872"),
    ]:
        p.board((0, 0, z), (20.26 - inset, 11.84 - inset, h), colour, 0.32)
    p.finish()
    p = Part(group, "Timber rails, posts and gate")
    fx, fy = 9.91, 5.68
    # Lower rails at the near edge keep the animals visible against the fence.
    for y, h in [(-fy, 0.44), (fy, 0.7)]:
        for i in range(13):
            x = -fx + 2 * fx * i / 12
            p.board((x, y, h / 2), (0.115, 0.14, h), posts, 0.022)
            p.limb((x, y, h - 0.02), (x, y, h + 0.075), 0.088, 0.032, rails, 4)
            if i < 12:
                for z in (h * 0.32, h * 0.74):
                    p.board((x + fx / 12, y, z), (fx / 6, 0.078, 0.083), rails, 0.012)
            if y < 0 and i in (5, 6):
                direction = 1 if i == 5 else -1
                end = x + fx / 6
                low, high = (0.13, 0.34) if direction == 1 else (0.34, 0.13)
                p.limb((x, y - 0.02, low), (end, y - 0.02, high), 0.042, 0.042, posts, 4)
    for x in (-fx, fx):
        for i in range(1, 7):
            y = -fy + 2 * fy * i / 7
            p.board((x, y, 0.29), (0.13, 0.13, 0.58), posts, 0.018)
            p.limb((x, y, 0.56), (x, y, 0.65), 0.09, 0.03, rails, 4)
        for z in (0.18, 0.39):
            p.board((x, 0, z), (0.08, 2 * fy, 0.084), rails, 0.014)
    p.finish()


def tree(group, x, y, scale, cypress=False):
    p = Part(group, "Cypress" if cypress else "Pear tree")

    def at(dx, dy, h):
        return (x + dx * scale, y + dy * scale, h * scale)

    p.limb(at(0, 0, 0), at(-0.04, 0.04, 1.65), 0.21 * scale, 0.105 * scale, "80573d", 8)
    for idx in range(5):
        a = TAU * idx / 5
        p.limb(
            at(0, 0, 0.18),
            at(0.40 * math.cos(a), 0.40 * math.sin(a), 0.03),
            0.115 * scale,
            0.032 * scale,
            "946849",
            6,
        )
    if cypress:
        for h, radius, height, colour in [
            (1.26, 0.65, 0.72, "557c53"),
            (1.85, 0.57, 0.78, "65946a"),
            (2.43, 0.39, 0.68, "7da26b"),
        ]:
            p.egg(at(0, 0, h), (radius * scale, radius * 0.9 * scale, height * scale), colour, 9, 5, h)
    else:
        for i, (dx, dy, h, r, colour) in enumerate(
            [
                (-0.48, 0, 1.73, 0.59, "65946a"),
                (0.38, 0.03, 1.81, 0.65, "7da26b"),
                (0.04, 0.38, 2.19, 0.68, "8caf71"),
                (-0.14, -0.28, 2.30, 0.73, "91ae71"),
            ]
        ):
            p.limb(at(-0.03, 0.03, 0.91), at(dx, dy, h), 0.105 * scale, 0.045 * scale, "946849", 7)
            p.egg(at(dx, dy, h), (r * scale, r * 0.9 * scale, r * 0.92 * scale), colour, 10, 5, i)
        for dx, dy, h in [(-0.75, -0.27, 1.68), (0.66, -0.40, 1.75), (0.08, -0.83, 2.29)]:
            p.egg(at(dx, dy, h), (0.084 * scale, 0.083 * scale, 0.12 * scale), "e9bb80", 7, 4)
    p.finish()


def bed(p, x, y, r):
    # The low lip follows the flower collision circle; the plants themselves are game entities.
    turned(p, x, y, [(0.006, r), (0.059, r), (0.067, r - 0.055)], "b68750", 32)
    turned(p, x, y, [(0.061, r - 0.048), (0.071, r - 0.085)], "785544", 32)
    for i in range(16):
        a = TAU * i / 16
        distance = r * rng.uniform(0.34, 0.90)
        p.egg(
            (x + math.cos(a) * distance, y + math.sin(a) * distance, 0.075),
            (0.053, 0.028, 0.012),
            "896342",
            6,
            3,
            a,
        )


def chapel(group):
    p = Part(group, "Chapel, lancet windows and bell")
    x, y = -5.7, 5.88
    p.board((x, y + 0.25, 0.97), (3.7, 0.54, 1.94), "ebd6b3", 0.05)
    p.board((x, y + 0.02, 0.22), (3.84, 0.20, 0.40), "c3ae87", 0.04)
    roof(p, x, y + 0.25, 3.99, 0.85, 1.87, 0.65, "b95848", "cd7968")
    for dx in (-1.10, 0, 1.10):
        for inset, colour, front in [(0, "c3ae87", -0.073), (0.068, "3a7774", -0.092)]:
            w = 0.28 - inset
            panel(
                p,
                x + dx,
                y + front,
                [
                    (-w, 0.62 + inset),
                    (w, 0.62 + inset),
                    (w, 1.32),
                    (w * 0.68, 1.49 - inset),
                    (0, 1.65 - inset),
                    (-w * 0.68, 1.49 - inset),
                    (-w, 1.32),
                ],
                0.07,
                colour,
            )
        p.board((x + dx, y - 0.108, 1.06), (0.047, 0.04, 0.71), "cfab74", 0.005)
        p.board((x + dx, y - 0.109, 1.18), (0.40, 0.039, 0.055), "cfab74", 0.005)
        p.board((x + dx, y - 0.095, 0.60), (0.64, 0.16, 0.08), "f1dfbf", 0.02)
    for dx in (-0.25, 0.25):
        p.board((x + dx, y + 0.20, 2.56), (0.13, 0.29, 0.69), "efd2a6")
    panel(p, x, y + 0.02, [(-0.41, 2.85), (0.41, 2.85), (0, 3.16)], 0.36, "cd7968")
    turned(p, x, y + 0.17, [(2.42, 0.16), (2.46, 0.17), (2.52, 0.105), (2.70, 0.07)], "e9af4c", 10)
    p.limb((x, y + 0.17, 2.66), (x, y + 0.17, 2.87), 0.025, 0.025, "79654f", 6)
    # The wayside chapel sits just under the garden HUD.
    p.finish().scale.z = 0.76


def vicarage(group):
    base(group, "d6b58a", "b98859")
    chapel(group)
    tree(group, -8.6, -4.4, 0.80)
    tree(group, 8.7, 4.5, 1, cypress=True)
    p = Part(group, "Dry stone wall with central opening")
    for left, right in [(-10, -1.05), (1.05, 10)]:
        for row, count in [(0, 12), (1, 11), (2, 13)]:
            step = (right - left) / count
            for j in range(count):
                x = left + (j + 0.5) * step
                p.board(
                    (x, 1.75 + rng.uniform(-0.023, 0.023), 0.115 + row * 0.175),
                    (step - 0.018, 0.67 - row * 0.068, 0.23 if row < 2 else 0.16),
                    rng.choice(["88958a", "9fa696", "aab0a0", "747f78", "c3ae87"]),
                    0.088,
                )
    p.finish()
    p = Part(group, "Five soil beds and gravel walk")
    for x, y, r in [
        (-4.8, -1.9, 1.3),
        (0.4, -2.9, 1.1),
        (5.2, -1.3, 1.35),
        (-3.6, 4.1, 1.0),
        (4.0, 4.0, 1.05),
    ]:
        bed(p, x, y, r)
    p.board((-0.2, -4.7, 0.030), (1.30, 1.80, 0.060), "c3ae87", 0.16)
    for i in range(44):
        p.egg(
            (rng.uniform(-0.78, 0.38), rng.uniform(-5.52, -3.88), 0.061),
            (0.052, 0.039, 0.022),
            rng.choice(["d6b58a", "efd2a6", "aab0a0"]),
            6,
            3,
            i,
        )
    p.finish()
    p = Part(group, "Slatted bench")
    x, y = 8.2, -4.4
    for dx in (-0.68, 0.68):
        for dy in (-0.21, 0.21):
            p.board((x + dx, y + dy, 0.21), (0.11, 0.11, 0.42), "3a7774", 0.013)
        p.board((x + dx, y - 0.26, 0.57), (0.105, 0.10, 0.69), "3a7774", 0.012)
    for dy in (-0.17, 0, 0.17):
        p.board((x, y + dy, 0.45), (1.90, 0.14, 0.10), "cfab74", 0.018)
    for h in (0.68, 0.86):
        p.board((x, y - 0.26, h), (1.87, 0.09, 0.13), "b98859", 0.021)
    p.finish()


def leaf(p, start, angle, reach, width, rise, dark, light, serrated=False):
    """Fold a leaf along its midrib. Saw teeth lie in the leaf silhouette."""
    x, y, z = start
    dx, dy = math.cos(angle), math.sin(angle)
    tip = len(p.vertices)
    p.vertices.append((x, y, z))
    profile = (
        [(0.18, 0.39), (0.32, 1.0), (0.39, 0.43), (0.55, 0.93), (0.63, 0.36), (0.79, 0.68), (0.85, 0.24)]
        if serrated
        else [(0.24, 0.67), (0.53, 1), (0.78, 0.69)]
    )
    last = None
    for t, w in profile:
        cx, cy = x + dx * reach * t, y + dy * reach * t
        h = z + rise * t + math.sin(math.pi * t) * width * 0.52
        idx = len(p.vertices)
        p.vertices.extend(
            [
                (cx + dy * width * w, cy - dx * width * w, h),
                (cx, cy, h + width * w * 0.36),
                (cx - dy * width * w, cy + dx * width * w, h),
            ]
        )
        if last is None:
            p.face((tip, idx, idx + 1), dark)
            p.face((tip, idx + 1, idx + 2), light)
        else:
            p.face((last, idx, idx + 1, last + 1), dark)
            p.face((last + 1, idx + 1, idx + 2, last + 2), light)
        last = idx
    end = len(p.vertices)
    p.vertices.append((x + dx * reach, y + dy * reach, z + rise))
    p.face((last, end, last + 1), dark)
    p.face((last + 1, end, last + 2), light)


def hedge(p, x, y, length, vertical, formal=False):
    def size(long, width, h):
        return (width, long, h) if vertical else (long, width, h)

    p.board((x, y, 0.33), size(length, 0.53, 0.65), "50794f", 0.11)
    count = max(3, round(length / (0.57 if formal else 0.47)))
    step = length / count
    for j in range(count):
        u = (j + 0.5) * step - length / 2
        cx, cy = (x, y + u) if vertical else (x + u, y)
        if formal:
            p.board(
                (cx, cy, 0.58), size(step + 0.02, 0.60, 0.39), ["7da26b", "7da26b", "8caf71"][j % 3], 0.05
            )
        else:
            height = rng.uniform(0.80, 0.91)
            p.board(
                (cx, cy, height * 0.66),
                size(step + 0.065, 0.59, height * 0.68),
                rng.choice(["65946a", "7da26b", "658658"]),
                0.10,
            )
            for k in (-1, 1):
                leaf(
                    p,
                    (cx + k * 0.09, cy + 0.04, height - 0.007),
                    rng.uniform(0, TAU),
                    0.17,
                    0.060,
                    0.028,
                    "7da26b",
                    "91ae71",
                )


def sash(p, x, front, h, width, height, shutters=False):
    p.board((x, front, h), (width + 0.10, 0.09, height + 0.10), "cfab74", 0.025)
    p.board((x, front - 0.05, h), (width, 0.045, height), "3a7774", 0.014)
    p.board((x, front - 0.08, h), (0.045, 0.032, height), "f1dfbf", 0.005)
    p.board((x, front - 0.08, h + height * 0.07), (width, 0.032, 0.045), "f1dfbf", 0.005)
    p.board((x, front - 0.04, h - height / 2 - 0.065), (width + 0.21, 0.22, 0.084), "ebd6b3", 0.02)
    if shutters:
        for s in (-1, 1):
            sx = x + s * (width / 2 + 0.19)
            p.board((sx, front, h), (0.26, 0.07, height + 0.08), "518d8b", 0.024)
            for dz in (-0.22, -0.07, 0.08, 0.23):
                p.board((sx, front - 0.038, h + dz), (0.21, 0.03, 0.034), "87b3a5", 0.004)


def allotment(group):
    base(group, "cfab74", "946849")
    p = Part(group, "Dividing hedgerows")
    for x, y, length in [(-3.2, 3.0, 5), (-3.2, -3.6, 3.8), (3.4, 3.6, 3.8), (3.4, -2.6, 5.8)]:
        hedge(p, x, y, length, vertical=True)
    p.finish()
    p = Part(group, "Potting shed")
    x, y = -7.6, 4.1
    p.board((x, y, 0.76), (2.46, 1.70, 1.52), "b98859", 0.045)
    front = y - 0.85
    for i in range(13):
        px = x - 1.13 + i * 0.187
        p.board(
            (px, front - 0.012, 0.77), (0.174, 0.053, 1.43), ["b98859", "c39361", "c99b66"][i % 3], 0.012
        )
    p.board((x - 0.59, front - 0.05, 0.65), (0.71, 0.09, 1.30), "3a7774", 0.022)
    for dx in (-0.26, -0.09, 0.09, 0.26):
        p.board((x - 0.59 + dx, front - 0.10, 0.65), (0.153, 0.03, 1.23), "518d8b", 0.008)
    p.limb((x - 0.87, front - 0.13, 0.15), (x - 0.31, front - 0.13, 1.1), 0.045, 0.045, "87b3a5", 4)
    p.egg((x - 0.34, front - 0.15, 0.67), (0.042, 0.037, 0.045), "e9af4c", 7, 4)
    sash(p, x + 0.54, front - 0.07, 0.91, 0.62, 0.55)
    roof(p, x, y, 2.67, 1.91, 1.50, 0.64, "50794f", "7da26b")
    p.finish()
    for x, y, width, cabbages in [(0.1, 3.7, 3.2, True), (6.8, 3.9, 2.8, False)]:
        p = Part(group, "Raised cabbage bed" if cabbages else "Raised carrot bed")
        p.board((x, y, 0.26), (width - 0.12, 0.86, 0.26), "785544", 0.06)
        for side in (-1, 1):
            for h in (0.15, 0.34):
                p.board((x, y + side * 0.46, h), (width, 0.08, 0.17), "b98859", 0.017)
                p.board((x + side * (width / 2 - 0.045), y, h), (0.08, 0.88, 0.17), "c39361", 0.017)
            for dy in (-0.42, 0.42):
                p.board((x + side * (width / 2 - 0.07), y + dy, 0.24), (0.13, 0.13, 0.48), "946849", 0.016)
        for j in range(5):
            for dy in (-0.20, 0.20):
                px, py = x + (j - 2) * (width - 0.6) / 5, y + dy
                if cabbages:
                    p.egg((px, py, 0.48), (0.14, 0.14, 0.12), "a6bc75", 8, 4, j)
                else:
                    p.egg((px, py, 0.40), (0.085, 0.08, 0.068), "d9995e", 7, 4)
                for k in range(5 if cabbages else 3):
                    leaf(
                        p,
                        (px, py, 0.41),
                        k * 2.35 + j,
                        0.18 if cabbages else 0.105,
                        0.072 if cabbages else 0.029,
                        0.09 if cabbages else 0.24,
                        "557c53",
                        "91ae71",
                    )
        p.finish()
    p = Part(group, "Slatted compost bin")
    x, y = 8.6, -4.3
    for dx in (-0.37, 0.37):
        for dy in (-0.37, 0.37):
            p.board((x + dx, y + dy, 0.34), (0.10, 0.10, 0.68), "896342", 0.02)
    for h in (0.13, 0.32, 0.51):
        for s in (-1, 1):
            p.board((x, y + s * 0.37, h), (0.82, 0.07, 0.13), "b98859", 0.014)
            p.board((x + s * 0.37, y, h), (0.07, 0.72, 0.13), "c39361", 0.014)
    p.egg((x, y, 0.44), (0.38, 0.37, 0.22), "785544", 10, 5)
    for k in range(7):
        a = k * 2.4
        leaf(
            p,
            (x + 0.20 * math.cos(a), y + 0.20 * math.sin(a), 0.61),
            a + 1,
            0.14,
            0.05,
            -0.045,
            "936943",
            "a6bc75" if k % 2 else "c99b66",
        )
    p.finish()


def fountain(group):
    p = Part(group, "Fountain, pool and water jets")
    turned(p, 0, 0, [(0, 1.22), (0.08, 1.30), (0.25, 1.26), (0.36, 1.26)], "9fa696", 32)
    # A raised profile around a recessed, opaque water surface.
    segments = 32
    profiles = [(1.26, 0.33), (1.30, 0.41), (1.26, 0.46), (1.13, 0.46), (1.09, 0.38)]
    for i in range(segments):
        a, b = TAU * i / segments, TAU * (i + 1) / segments
        at = len(p.vertices)
        for r, h in profiles:
            p.vertices.extend(
                [(r * math.cos(a), r * math.sin(a), h), (r * math.cos(b), r * math.sin(b), h)]
            )
        for k in range(len(profiles) - 1):
            v = at + 2 * k
            p.face((v, v + 1, v + 3, v + 2), ["c3ae87", "ebd6b3", "f1dfbf", "aab0a0"][k])
    turned(p, 0, 0, [(0.36, 1.12), (0.389, 1.12)], "518d8b", 32)
    for radius in (0.53, 0.87):
        for k in range(12):
            a = k * TAU / 12 + radius
            for j in range(3):
                b = a + 0.11
                p.limb(
                    (radius * math.cos(a), radius * math.sin(a), 0.395),
                    (radius * math.cos(b), radius * math.sin(b), 0.395),
                    0.014,
                    0.010,
                    "87b3a5",
                    5,
                )
                a = b
    turned(
        p,
        0,
        0,
        [
            (0.38, 0.35),
            (0.48, 0.37),
            (0.56, 0.25),
            (0.69, 0.14),
            (0.82, 0.20),
            (0.97, 0.47),
            (1.04, 0.49),
            (1.07, 0.44),
        ],
        "ebd6b3",
        16,
    )
    turned(p, 0, 0, [(1.064, 0.42), (1.077, 0.42)], "87b3a5", 20)
    turned(p, 0, 0, [(1.075, 0.13), (1.23, 0.073), (1.39, 0.09), (1.48, 0.035)], "d6b58a", 12)
    p.egg((0, 0, 1.54), (0.058, 0.058, 0.11), "87b3a5", 8, 4)
    for i in range(8):
        a = i * TAU / 8
        prev = None
        for j in range(7):
            t = j / 6
            r = 0.41 + 0.46 * t
            h = 1.06 + 0.28 * t - 0.93 * t * t
            point = (r * math.cos(a), r * math.sin(a), h)
            if prev:
                p.limb(prev, point, 0.021, 0.018, "87b3a5" if i % 2 else "f4e4c3", 5)
            prev = point
    p.finish()


def ram_statue(group, x, y):
    p = Part(group, "Stone ram on plinth")
    for h, width, height, colour in [
        (0.11, 0.57, 0.22, "9fa696"),
        (0.34, 0.40, 0.34, "aab0a0"),
        (0.54, 0.55, 0.10, "ebd6b3"),
    ]:
        p.board((x, y, h), (width, width, height), colour, 0.05)
    p.egg((x, y, 0.71), (0.20, 0.17, 0.19), "c3ae87", 9, 5)
    p.egg((x, y - 0.04, 0.88), (0.17, 0.16, 0.19), "ebd6b3", 9, 5)
    p.egg((x, y - 0.17, 0.83), (0.12, 0.12, 0.109), "aab0a0", 8, 4)
    curl = [
        (0.11, -0.015, 0.98),
        (0.22, 0.05, 1.00),
        (0.25, 0.10, 0.90),
        (0.24, 0.03, 0.84),
        (0.21, -0.04, 0.88),
    ]
    for side in (-1, 1):
        points = [(x + side * dx, y + dy, h) for dx, dy, h in curl]
        for j, (a, b) in enumerate(pairwise(points)):
            p.limb(a, b, 0.062 - j * 0.009, 0.052 - j * 0.009, "9f8768", 7)
    p.finish()


def palace(group):
    base(group, "d6b58a", "aab0a0")
    fountain(group)
    p = Part(group, "Parterre box hedges")
    for x in (-5.4, 5.4):
        for y in (-3, 3):
            hedge(p, x, y, 3.6, vertical=False, formal=True)
    p.finish()
    for x in (-2.7, 2.7):
        for y in (-2.4, 2.4):
            ram_statue(group, x, y)


def cottage(group):
    p = Part(group, "Cottage, porch and shuttered windows")
    # The terrace is the collision rectangle. The facade sits along its rear edge.
    y = 5.28
    p.board((0, 4.95, 0.10), (8.4, 1.20, 0.20), "c3ae87", 0.10)
    for i in range(-5, 6):
        p.board((i * 0.72, 4.66, 0.207), (0.694, 0.47, 0.055), "d6b58a", 0.025)
    p.board((0, y + 0.12, 1.07), (7.72, 0.63, 1.95), "efd2a6", 0.055)
    front = y - 0.21
    p.board((0, front, 0.43), (7.72, 0.11, 0.35), "c39361", 0.038)
    for i in range(-6, 7):
        p.board((i * 0.55, front - 0.052, 0.43), (0.51, 0.025, 0.20), "cfab74", 0.014)
    p.board((0, front - 0.01, 1.03), (1.01, 0.12, 1.62), "b98859", 0.035)
    p.board((0, front - 0.08, 1.01), (0.78, 0.08, 1.48), "3a7774", 0.03)
    for h in (0.66, 1.0):
        p.board((0, front - 0.13, h), (0.54, 0.035, 0.24), "518d8b", 0.025)
    p.board((0, front - 0.13, 1.48), (0.54, 0.035, 0.30), "87b3a5", 0.028)
    p.board((0, front - 0.15, 1.48), (0.035, 0.028, 0.31), "efd2a6", 0.004)
    p.egg((0.27, front - 0.16, 1.05), (0.055, 0.047, 0.055), "e9af4c", 7, 4)
    for x in (-2.43, 2.43):
        sash(p, x, front - 0.074, 1.27, 1.10, 0.75, shutters=True)
    roof(p, 0, y + 0.15, 8.15, 1.06, 1.99, 0.73, "b95848", "cd7968")
    panel(p, 0, front - 0.18, [(-0.88, 1.98), (0.88, 1.98), (0, 2.66)], 0.68, "b98859")
    panel(p, 0, front - 0.205, [(-0.72, 2.01), (0.72, 2.01), (0, 2.54)], 0.035, "f4e4c3")
    for s in (-1, 1):
        p.limb((0, front - 0.19, 2.68), (s * 0.91, front - 0.19, 1.98), 0.061, 0.061, "cd7968", 5)
    p.board((2.96, y + 0.19, 2.64), (0.42, 0.39, 0.68), "ce654c", 0.027)
    p.board((2.96, y + 0.19, 2.98), (0.50, 0.46, 0.13), "efd2a6", 0.026)
    p.finish()


def gnome(group, x, y, hat, lean):
    p = Part(group, "Garden gnome")
    for dx in (-0.084, 0.084):
        p.egg((x + dx, y - 0.035, 0.074), (0.095, 0.14, 0.075), "584039", 8, 4)
    p.egg((x, y, 0.23), (0.19, 0.145, 0.20), "518d8b", 9, 5)
    p.egg((x, y - 0.009, 0.42), (0.148, 0.134, 0.15), "d99b85", 10, 5)
    p.limb((x, y - 0.114, 0.40), (x, y - 0.134, 0.19), 0.135, 0.015, "f4e4c3", 9)
    p.egg((x, y - 0.149, 0.43), (0.069, 0.078, 0.054), "e7b77d", 8, 4)
    for s in (-1, 1):
        p.egg((x + s * 0.068, y - 0.123, 0.46), (0.020, 0.018, 0.020), "454342", 7, 3)
    p.limb((x, y, 0.48), (x + lean * 0.045, y, 0.69), 0.173, 0.098, hat, 10)
    p.limb((x + lean * 0.045, y, 0.69), (x + lean * 0.135, y + 0.055, 0.84), 0.099, 0.016, hat, 10)
    p.finish()


def front_garden(group):
    base(group, "efd2a6", "b98859")
    cottage(group)
    tree(group, -8.8, 4.5, 0.93)
    tree(group, 8.8, 4.5, 0.93)
    gnome(group, -2.3, -4.6, "b95848", -1)
    gnome(group, 2.4, 2.9, "ce654c", 1)
    p = Part(group, "Staggered flagstone walk")
    p.board((0, -1.6, 0.012), (1.30, 7.8, 0.026), "9f8768", 0.057)
    rows = 12
    length = 7.8 / rows
    for j in range(rows):
        y = -5.5 + (j + 0.5) * length
        edge = 0.14 if j % 2 else -0.14
        for a, b in [(-0.65, edge), (edge, 0.65)]:
            p.board(
                ((a + b) / 2, y, 0.039),
                (b - a - 0.035, length - 0.045, 0.045),
                rng.choice(["c3ae87", "d6b58a", "ebd6b3", "aab0a0"]),
                0.046,
            )
    p.finish()


def petal(p, x, y, h, angle, reach, width, colour, highlight):
    dx, dy = math.cos(angle), math.sin(angle)
    # A cupped petal with a broad, softly pointed tip.
    idx = len(p.vertices)
    for t, w, dz in [
        (0, 0, 0),
        (0.55, -0.88, 0.008),
        (0.89, -0.66, 0.021),
        (1, 0, 0.023),
        (0.89, 0.66, 0.021),
        (0.55, 0.88, 0.008),
        (0.68, 0, 0.015),
    ]:
        p.vertices.append(
            (x + dx * reach * t - dy * width * w, y + dy * reach * t + dx * width * w, h + dz)
        )
    p.face((idx, idx + 1, idx + 2, idx + 3, idx + 6), colour)
    p.face((idx, idx + 6, idx + 3, idx + 4, idx + 5), highlight)


def flower(group, variety):
    p = Part(group, variety.capitalize() + " perennial")
    count, radius, width, petals, highlight, centre = {
        "pink": (6, 0.108, 0.053, "cd7968", "e79bb3", "e9af4c"),
        "yellow": (5, 0.106, 0.061, "e6ae4b", "f7cc63", "80573d"),
        "white": (9, 0.111, 0.034, "f4e4c3", "fff0c8", "e9af4c"),
    }[variety]
    for k in range(8):
        leaf(p, (0, 0, 0), k * TAU / 8, 0.214, 0.047, 0.06 + 0.04 * (k % 3), "557c53", "7da26b")
    for i, (x, y, h) in enumerate([(-0.122, -0.018, 0.255), (0.122, 0.013, 0.287), (-0.005, 0.085, 0.332)]):
        p.limb((x * 0.24, y * 0.24, 0), (x, y, h), 0.016, 0.010, "557c53", 6)
        leaf(p, (x * 0.7, y * 0.7, h * 0.61), i * 2.83, 0.094, 0.028, 0.061, "658658", "91ae71")
        for j in range(count):
            petal(p, x, y, h - 0.003, j * TAU / count + i * 0.84, radius, width, petals, highlight)
        p.egg((x, y, h + 0.012), (0.037, 0.037, 0.022), centre, 9, 4, i)
    p.finish()


def thistle(group):
    p = Part(group, "Serrated rosettes, stems and teasel heads")
    green, rim = "50794f", "7da26b"
    for j in range(13):
        a = j * TAU / 13
        root = (0.44 * math.cos(a), 0.44 * math.sin(a), 0)
        leaf(p, root, a, 0.56, 0.128, 0.12 + (j % 3) * 0.035, green, rim, True)
    for i in range(11):
        a = i * 2.39996 + 0.35
        r = 0.73 * math.sqrt(i / 10)
        x, y = r * math.cos(a), r * math.sin(a)
        h = 0.56 + 0.105 * (i % 3)
        p.limb((x * 0.86, y * 0.86, 0.01), (x, y, h - 0.07), 0.031, 0.017, "557c53", 7)
        for j in range(3):
            leaf(
                p,
                (x * 0.96, y * 0.96, h * (0.24 + 0.16 * j)),
                a + j * 2.4 + 0.4,
                0.24 - 0.022 * j,
                0.077 - 0.008 * j,
                0.09 + 0.015 * j,
                green,
                "65946a",
                True,
            )
        p.egg((x, y, h - 0.04), (0.114, 0.114, 0.128), "50794f", 9, 5, a)
        for j in range(7):
            angle = j * TAU / 7 + a
            leaf(
                p,
                (x + 0.06 * math.cos(angle), y + 0.06 * math.sin(angle), h - 0.09),
                angle,
                0.086,
                0.030,
                0.12,
                green,
                rim,
            )
        p.egg((x, y, h + 0.040), (0.118, 0.118, 0.081), "8e6aa0", 11, 4, a)
        for j in range(8):
            angle = j * TAU / 8
            dx, dy = 0.082 * math.cos(angle), 0.082 * math.sin(angle)
            p.limb(
                (x + dx * 0.55, y + dy * 0.55, h + 0.045),
                (x + dx, y + dy, h + 0.105 + (j % 2) * 0.020),
                0.027,
                0.006,
                "b997b7" if j % 3 else "8e6aa0",
                5,
            )
    p.finish()


def tall_grass(group):
    p = Part(group, "Two-bite meadow grass")
    extent = 0.435
    p.vertices.extend(
        [
            (-extent, -extent, 0.016),
            (extent, -extent, 0.016),
            (extent, extent, 0.016),
            (-extent, extent, 0.016),
        ]
    )
    p.face((0, 1, 2, 3), "71984f")
    colours = [("50794f", "7da26b"), ("557c53", "85a954"), ("658658", "a4bd67")]
    for j in range(13):
        x, y = rng.uniform(-0.19, 0.19), rng.uniform(-0.19, 0.19)
        for k in range(3):
            angle = j * 2.4 + k * TAU / 3 + rng.uniform(-0.25, 0.25)
            dark, light = colours[(j + k) % len(colours)]
            leaf(
                p,
                (x, y, 0.02),
                angle,
                rng.uniform(0.17, 0.24),
                rng.uniform(0.076, 0.108),
                rng.uniform(0.54, 0.85),
                dark,
                light,
            )
    for x, y, h, angle in [(-0.18, 0.12, 0.80, 2.0), (0.15, -0.11, 0.76, 0.30), (0.04, 0.19, 0.72, -1.2)]:
        dx, dy = math.cos(angle) * 0.11, math.sin(angle) * 0.11
        p.limb((x, y, 0.04), (x + dx, y + dy, h), 0.014, 0.008, "7e9d62", 5)
        for j in range(4):
            leaf(
                p,
                (x + dx, y + dy, h - 0.06 + j * 0.029),
                angle + j * 2.55,
                0.052,
                0.018,
                0.043,
                "91ae71",
                "a4bd67",
            )
    p.finish()


def sprinkler(group):
    p = Part(group, "Brass rotary garden sprinkler")
    turned(p, 0, 0, [(0, 0.225), (0.033, 0.275), (0.09, 0.275), (0.123, 0.21)], "3a7774", 16)
    turned(p, 0, 0, [(0.11, 0.18), (0.14, 0.19), (0.16, 0.12), (0.20, 0.10)], "e9af4c", 12)
    turned(p, 0, 0, [(0.18, 0.095), (0.26, 0.095), (0.29, 0.070)], "518d8b", 12)
    for side in (-1, 1):
        p.limb((0, 0, 0.235), (side * 0.245, 0, 0.235), 0.046, 0.046, "cfab74", 8)
        p.limb((side * 0.225, 0, 0.235), (side * 0.235, side * 0.085, 0.274), 0.062, 0.066, "b95848", 8)
        p.limb(
            (side * 0.235, side * 0.084, 0.273),
            (side * 0.235, side * 0.095, 0.281),
            0.034,
            0.033,
            "454342",
            8,
        )
    p.egg((0, 0, 0.291), (0.063, 0.063, 0.028), "e9af4c", 8, 4)
    p.finish()


def main():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    first = bpy.context.scene
    models = [
        ("vicarage", "02 Pfarrgarten", vicarage),
        ("allotment", "03 Schrebergarten", allotment),
        ("palace_park", "04 Schlosspark", palace),
        ("front_garden", "05 Vorgarten", front_garden),
        ("flower_pink", "Blume – Rosa", lambda group: flower(group, "pink")),
        ("flower_yellow", "Blume – Gelb", lambda group: flower(group, "yellow")),
        ("flower_white", "Blume – Weiß", lambda group: flower(group, "white")),
        ("thistle", "Distelfeld", thistle),
        ("tall_grass", "Hohes Gras", tall_grass),
        ("sprinkler", "Rasensprenger", sprinkler),
    ]
    for index, (filename, name, build) in enumerate(models):
        scene = first if index == 0 else bpy.data.scenes.new(name)
        scene.name = name
        scene.unit_settings.system = "METRIC"
        bpy.context.window.scene = scene
        group = bpy.data.collections.new(name)
        scene.collection.children.link(group)
        build(group)
        prepare_model(group, filename)
        export_model(group, MODELS / (filename + ".glb"))
    bpy.context.window.scene = first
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
    bpy.ops.wm.save_as_mainfile(filepath=str(ART / "Gaerten.blend"), compress=True)


if __name__ == "__main__":
    main()
