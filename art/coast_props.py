"""Small vertex-painted models for the Frisian pastures, in Blender's Z-up coordinates."""

import itertools
import math
import random

from alm_landscape import poly
from alm_props import blade, daisy, stem
from browse_plants import BrowsedPlant, frond, radial
from mesh_parts import Part


def sward(group, tall):
    rng = random.Random(736 if tall else 531)
    p = Part(group, "Cordgrass, sea purslane and glasswort")
    for j in range(10 if tall else 9):
        angle = j * 2.4
        reach = 0.35 * math.sqrt(j / 10)
        x, y = reach * math.cos(angle), reach * math.sin(angle)
        for k in range(6):
            a = angle + k * 1.24 + rng.uniform(-0.2, 0.2)
            h = rng.uniform(0.34, 0.58) if tall else rng.uniform(0.18, 0.35)
            dx, dy = math.cos(a), math.sin(a)
            knee = (x + h * 0.17 * dx, y + h * 0.17 * dy, h * 0.7)
            tip = (x + h * 0.72 * dx, y + h * 0.72 * dy, h)
            cols = rng.choice(
                [("688a73", "abb980"), ("73967e", "b3c598"), ("94a56a", "c4c58c")]
            )
            blade(p, (x, y, 0), knee, h * 0.10, *cols)
            blade(p, knee, tip, h * 0.057, *cols)
            if tall and k == 1:
                stem(
                    p,
                    [tip, (tip[0] + 0.024 * dx, tip[1] + 0.024 * dy, h + 0.12)],
                    [0.012, 0.008],
                    "b89e68",
                )
                for k2 in range(4):
                    p.egg(
                        (
                            tip[0] + 0.008 * k2 * dx,
                            tip[1] + 0.008 * k2 * dy,
                            h + 0.030 * k2,
                        ),
                        (0.019, 0.018, 0.035),
                        "c7b780",
                        6,
                        3,
                    )
        if j % 3 == 0 and not tall:
            for k in range(4):
                a = angle + 1.55 * k
                blade(
                    p,
                    (x, y, 0.018),
                    (x + 0.10 * math.cos(a), y + 0.10 * math.sin(a), 0.065),
                    0.029,
                    "879e84",
                    "a8b894",
                )
    p.finish()


def coast_flower(group, kind):
    p = Part(group, kind)
    rng = random.Random({"marram": 701, "sea_lavender": 702, "sea_aster": 703}[kind])
    for i in range(11):
        a = i * 2.39
        spread = rng.uniform(0.09, 0.17)
        blade(
            p,
            (0, 0, 0.018),
            (math.cos(a) * spread, math.sin(a) * spread, rng.uniform(0.07, 0.16)),
            0.029,
            "839577",
            "a3b095",
        )
    for j in range(5):
        a = j * 2.40
        h = rng.uniform(0.24, 0.37)
        x, y = 0.105 * math.cos(a), 0.105 * math.sin(a)
        stem(
            p,
            [(0, 0, 0.016), (x * 0.45, y * 0.45, h * 0.60), (x, y, h)],
            [0.009, 0.007, 0.005],
            "87966f",
            5,
        )
        if kind == "marram":
            for k in range(5):
                s = (k - 2) * 0.018
                p.egg(
                    (x + s * 0.22, y + s * 0.15, h + s),
                    (0.015, 0.017, 0.031),
                    "cfb879" if k % 2 else "b8a577",
                    6,
                    3,
                )
        elif kind == "sea_aster":
            daisy(p, (x, y, h), 0.056, "bab0cd" if j % 2 else "afa0c6", "efc464", 9)
        else:
            for k in range(4):
                angle = a + k * 1.6
                tx, ty = x + 0.047 * math.cos(angle), y + 0.047 * math.sin(angle)
                tip = h + rng.uniform(-0.013, 0.034)
                p.limb((x, y, h - 0.045), (tx, ty, tip), 0.006, 0.004, "83916e", 5)
                for off in (-0.014, 0.008):
                    p.egg(
                        (tx + off, ty, tip + off * 0.45),
                        (0.019, 0.016, 0.023),
                        "a690b3" if k % 2 else "b9a2c2",
                        6,
                        3,
                    )
    p.finish()


def wrack(group):
    p = BrowsedPlant(group, "Bladderwrack | curling ribbons, paired bladders and holdfast")
    rng = random.Random(938)
    palettes = [
        ("655c3e", "b19a5e", "88744a"),
        ("766742", "c4a668", "988451"),
        ("655f40", "a9a065", "898556"),
    ]

    for j in range(12):
        a = j * 2.399 + rng.uniform(-0.23, 0.23)
        length = rng.uniform(0.39, 0.52)
        heel = radial(0.095 + 0.035 * (j % 2), a, 0.027)
        fork = radial(length * 0.55, a - 0.14, 0.065)
        palette = palettes[j % 3]
        if j % 2 == 0:
            frond(p, radial(0.025, a + 0.5, 0.019), heel, 0.026, 0.017, palette)
        with p.bite("Stems", heel):
            frond(p, heel, fork, 0.046, -0.025, palette)
        for k, turn in enumerate((-0.30, 0.25)):
            b = a + turn
            joint = radial(length * 0.80, b, 0.062)
            tip = radial(length, b + (0.095 if k else -0.08), rng.uniform(0.031, 0.089))
            with p.bite("Shoots", fork):
                frond(p, fork, joint, 0.047, 0.017, palette)
            with p.bite("Tips", joint):
                frond(p, joint, tip, 0.041, -0.012, palette)
                if (j + k) % 3 == 0:
                    for side in (-1, 1):
                        buoy = joint.lerp(tip, 0.32) + radial(0.031, b + side * math.pi / 2, 0.012)
                        p.egg(buoy, (0.029, 0.035, 0.026), "a48c55" if k else "b09c65", 8, 4)
    p.finish()


def gull(group, flying, name):
    """The bill points along -Y in Blender, +Z in the exported game asset."""
    p = Part(group, name)
    p.egg((0, 0.016, 0.142), (0.103, 0.190, 0.10), "eee7d2", 12, 6)
    p.egg((0, -0.119, 0.235), (0.084, 0.086, 0.085), "f3ecdb", 12, 6)
    p.limb((0, -0.186, 0.226), (0, -0.260, 0.213), 0.027, 0.008, "daa44e", 7)
    for side in (-1, 1):
        p.egg((side * 0.068, -0.157, 0.25), (0.016, 0.017, 0.016), "444d4f", 8, 4)
        p.egg((side * 0.074, -0.164, 0.256), (0.004, 0.004, 0.004), "f6f0dc", 6, 3)
        if flying:
            rows = [
                (0.055, -0.054, 0.156, 0.20),
                (0.24, -0.084, 0.183, 0.218),
                (0.42, -0.115, 0.066, 0.236),
                (0.54, -0.055, 0.008, 0.24),
            ]
            for k, (a, b) in enumerate(itertools.pairwise(rows)):
                u, v, hx, ht = a
                xx, yy, hw, hg = b
                face = [
                    (side * u, v, ht),
                    (side * xx, yy, hg),
                    (side * xx, yy + hw, hg - 0.015),
                    (side * u, v + hx, ht - 0.02),
                ]
                poly(
                    p,
                    face if side > 0 else face[::-1],
                    ["b9c3c0", "a5b0b0", "495963"][k],
                )
                if k == 2:
                    for m in (0, 1):
                        tx, ty = side * (0.43 + m * 0.054), 0.002 - m * 0.023
                        p.egg((tx, ty, 0.234), (0.029, 0.038, 0.007), "e9e9dc", 7, 3)
        else:
            p.egg((side * 0.075, 0.046, 0.177), (0.049, 0.150, 0.060), "b1bdbe", 10, 5)
            p.egg((side * 0.052, 0.155, 0.155), (0.039, 0.061, 0.026), "4c5961", 8, 4)
            p.limb(
                (side * 0.043, 0.032, 0.091),
                (side * 0.043, 0.026, 0.02),
                0.009,
                0.006,
                "c79765",
                6,
            )
            poly(
                p,
                [
                    (side * 0.043, 0.035, 0.014),
                    (side * 0.043 - 0.021, -0.012, 0.009),
                    (side * 0.043 + 0.025, -0.006, 0.009),
                ],
                "d5a56d",
            )
    poly(
        p,
        [
            (-0.063, 0.149, 0.151),
            (0.062, 0.149, 0.151),
            (0.054, 0.243, 0.135),
            (-0.053, 0.243, 0.135),
        ],
        "e3e3d5",
    )
    return p.finish()


def sluice_gate(group):
    p = Part(group, "Sliding oak boards, iron straps and lifting eyes")
    for i in range(5):
        p.board(
            (0, 0, 0.104 + i * 0.185),
            (1.04, 0.105, 0.194),
            "916b4c" if i % 2 else "9d7958",
            0.018,
        )
    for x in (-0.34, 0.34):
        p.board((x, -0.074, 0.49), (0.069, 0.034, 0.88), "596758", 0.01)
        for z in (0.13, 0.5, 0.85):
            p.egg((x, -0.096, z), (0.018, 0.011, 0.018), "bcad89", 6, 3)
    p.board((0, 0, 0.969), (1.14, 0.16, 0.105), "a18b67", 0.018)
    p.limb((0, 0, 0.98), (0, 0, 1.49), 0.037, 0.028, "555e59", 8)
    p.finish()
