"""Orchard grasses, flowering bulbs, seed clocks and the young lamb."""

import math
import random

from mathutils import Matrix, Vector
from alm_props import blade, daisy, vessel
from browse_plants import BrowsedPlant, LOBED, leaf
from mesh_parts import Part, TAU
from meadow_plants import blade as folded_blade


def point(origin, angle, reach, height):
    x, y, z = origin
    return (x + reach * math.cos(angle), y + reach * math.sin(angle), z + height)


def turf(group, summer, stage, variant=0):
    p = Part(group, f"{variant + 1:02} {stage}")
    rng = random.Random(331 + variant + 17 * summer)
    colors = ("63874b", "8ca95e", "a7b760") if summer else ("568955", "77a75c", "a2c373")
    short, tall = stage == "stubble", stage == "tall"
    palettes = (
        [
            ("57794a", "86a158", "c0bb6b"),
            ("547e50", "87a55a", "b6c475"),
            ("69884d", "9ea961", "d1c17d"),
        ]
        if summer
        else [
            ("477956", "70a264", "a4c478"),
            ("528350", "86ac63", "bbcf86"),
            ("487d61", "76a872", "a9c981"),
        ]
    )
    for row in range(3):
        for col in range(3):
            x = (col - 1) * 0.28 + rng.uniform(-0.083, 0.083)
            y = (row - 1) * 0.28 + rng.uniform(-0.083, 0.083)
            turn = -math.pi / 2 + rng.uniform(-0.37, 0.37) if short else rng.uniform(0, TAU)
            tint = rng.choice(palettes)
            for k in range(3 if short else 4):
                angle = turn + (k - 1.5) * (0.33 if short else 0.98) + rng.uniform(-0.18, 0.18)
                outward = k in (0, 3)
                h = rng.uniform(0.22, 0.42) * (1.82 if tall else 1.0) * (0.81 if outward else 1.0)
                reach = rng.uniform(0.13, 0.23) * (1.5 if outward else 0.84)
                width = rng.uniform(0.029, 0.054)
                if short:
                    h, reach, width = rng.uniform(0.042, 0.091), rng.uniform(0.09, 0.18), 0.025
                folded_blade(p, x, y, angle, reach, h, width, tint, short)
            if tall and (row + col) % 2 == 0:
                root = (x, y, 0)
                neck = point(root, turn, 0.07, rng.uniform(0.43, 0.58))
                head = point(neck, turn, 0.115, 0.16)
                p.limb(root, neck, 0.012, 0.008, tint[1], 5)
                p.limb(neck, head, 0.008, 0.004, tint[2], 5)
                for k in range(5):
                    base = Vector(neck).lerp(Vector(head), k / 5)
                    blade(
                        p,
                        base,
                        point(base, turn + (-1) ** k * 0.73, 0.072, 0.065),
                        0.021,
                        "dac47c" if summer else "b6ce81",
                        tint[2],
                    )
    if stage == "grass" and variant:
        for i in range(2):
            x, y = (0.14, -0.09) if i else (-0.11, 0.13)
            if variant == (1 if summer else 2):
                for k in range(3):
                    a = k * TAU / 3 + i
                    blade(
                        p,
                        (x, y, 0.064),
                        point((x, y, 0.064), a, 0.104, 0.035),
                        0.043,
                        "76a56c",
                        "92b476",
                    )
            elif summer:
                p.limb((x, y, 0), (x, y, 0.27), 0.009, 0.006, colors[0], 4)
                for k in range(4):
                    pos = point((x, y, 0.27), k * 2.4, 0.037, 0.017 * (k % 2))
                    p.egg(pos, (0.034, 0.032, 0.018), "e7dfb4", 5, 2)
            else:
                head = (x + 0.016 * i, y, 0.23 + 0.035 * i)
                p.limb((x, y, 0), head, 0.007, 0.005, "86a365", 4)
                daisy(p, head, 0.068, "f5ebd7", petals=6)
    if stage == "thorn":
        for i in range(2):
            a = i * 2.1
            base = point((0, 0, 0.04), a, -0.30, 0)
            last = base
            for j in range(1, 5):
                nxt = point(base, a, j * 0.15, 0.12 * math.sin(j * math.pi / 4))
                p.limb(last, nxt, 0.022, 0.017, "9e6852", 5)
                p.limb(nxt, point(nxt, a + 1.4, 0.05, 0.075), 0.022, 0.001, "d79074", 4)
                last = nxt
    p.finish()


def flower(group, species):
    p = Part(group, species)
    petals, inner = {
        "tulip": ("e8827e", "a44759"),
        "daffodil": ("fff0a0", "e8a242"),
        "crocus": ("c39bd8", "78568f"),
        "lavender": ("9a85c0", "6b6094"),
        "cornflower": ("729ad8", "465592"),
        "poppy": ("ed785e", "573e49"),
    }[species]
    for i, (x, y, h) in enumerate(
        [(-0.10, -0.10, 0.41), (0.13, 0.065, 0.54), (-0.12, 0.15, 0.33)]
    ):
        a = i * 2.4 + 0.4
        base = (x, y, 0.014)
        top = point(base, a, 0.047, h * (0.69 if species == "crocus" else 1.0))
        p.limb(base, top, 0.014, 0.01, "648a5c", 5)
        for k in range(3):
            leaf(
                p,
                base,
                a + k * 2.18,
                0.16 + 0.035 * k,
                0.039,
                h * 0.62,
                "598563",
                "89aa76",
            )
        if species == "lavender":
            for k in range(5):
                for j in range(3):
                    v = point(
                        top,
                        j * TAU / 3 + k * 1.7,
                        0.026 * (1 - k * 0.13),
                        (k - 3) * 0.028,
                    )
                    p.egg(v, (0.027, 0.028, 0.038), (inner, petals)[(k + j) % 2], 6, 3)
        elif species == "daffodil":
            daisy(p, top, 0.135, petals, inner, 6)
            vessel(p, top, [(0, 0.027), (0.052, 0.034), (0.064, 0.052)], inner, 8)
        elif species == "cornflower":
            for k in range(11):
                tang = k * TAU / 11
                blade(p, top, point(top, tang, 0.104, 0.054), 0.028, petals, inner)
                blade(p, top, point(top, tang + 0.10, 0.096, 0.075), 0.018, petals)
            p.egg(top, (0.045, 0.045, 0.036), inner, 8, 3)
        else:
            cup = species != "poppy"
            radius, lift = (0.084, 0.135) if cup else (0.134, 0.069)
            for k in range(6 if cup else 5):
                tang = k * TAU / (6 if cup else 5) + a
                # A cupped petal, widest near its lip.
                vertices = [
                    top,
                    point(top, tang - 0.52, radius * 0.85, lift * 0.67),
                    point(top, tang - 0.3, radius, lift),
                    point(top, tang + 0.3, radius, lift * 1.04),
                    point(top, tang + 0.52, radius * 0.85, lift * 0.68),
                    point(top, tang, radius * 0.64, lift * 0.47),
                ]
                start = len(p.vertices)
                p.vertices.extend(vertices)
                for f in [(0, 1, 5), (1, 2, 5), (2, 3, 5), (3, 4, 5), (4, 0, 5)]:
                    tint = "ec927e" if species == "poppy" and k % 3 == 0 else petals
                    p.sheet(tuple(start + n for n in f), tint, petals)
            p.egg(
                point(top, 0, 0, lift * 0.42),
                (0.032, 0.032, 0.032),
                inner if species != "crocus" else "efba62",
                7,
                3,
            )
    p.finish()


def seed_head(p, top, radius):
    # Groups of ivory parachutes leave small openings around the ochre receptacle.
    p.egg(top, (radius * 0.55,) * 3, "d5c9a1", 8, 4)
    for k in range(22):
        z = 1 - 2 * (k + 0.5) / 22
        a = k * 2.39996
        cloud = point(top, a, radius * math.sqrt(1 - z * z), radius * z)
        p.limb(top, cloud, 0.006, 0.004, "dbd8bb", 4)
        p.egg(
            cloud,
            (radius * 0.34, radius * 0.32, radius * 0.29),
            ("f5f0d7", "fcf4dc", "e2dfc5")[k % 3],
            6,
            3,
        )


def dandelion(group):
    p = BrowsedPlant(group, "Downy clocks and toothed rosettes")
    for i in range(12):
        with p.bite("Stems", (0, 0, 0.035)):
            leaf(
                p,
                (0, 0, 0.03),
                i * 2.4,
                0.83 + 0.12 * math.sin(i),
                0.142,
                0.14,
                "518858",
                "8bb06b",
                LOBED,
            )
    for i in range(5):
        a = i * 2.4
        root = point((0, 0, 0.03), a, 0.08, 0)
        bend = point(root, a, 0.19, 0.28)
        top = point(bend, a, 0.17, 0.30 + 0.16 * (i % 3))
        with p.bite("Stems", root):
            p.limb(root, bend, 0.029, 0.022, "73965d", 6)
        with p.bite("Shoots", bend):
            p.limb(bend, top, 0.022, 0.015, "a1b473", 6)
        with p.bite("Tips", top):
            if i % 3:
                seed_head(p, top, 0.145)
            else:
                daisy(p, top, 0.17, "f4c655", "e8a43e", 13)
                daisy(p, point(top, 0, 0, 0.022), 0.11, "f3b542", "ebae49", 9)
    p.finish()


def seed(group):
    p = Part(group, "Parachute and achene")
    p.egg((0, 0, -0.025), (0.005, 0.006, 0.014), "a28759", 6, 3)
    p.limb((0, 0, -0.02), (0, 0, 0.020), 0.002, 0.0015, "dad4b2", 4)
    for i in range(13):
        a = i * TAU / 13
        blade(p, (0, 0, 0.017), point((0, 0, 0.017), a, 0.04, 0.018), 0.0028, "fffae5")
    p.finish()


def raindrop(group):
    p = Part(group, "Rain with a silver edge")
    vessel(
        p,
        (0, 0, 0),
        [(-0.06, 0.005), (-0.051, 0.017), (-0.032, 0.02), (0.04, 0.006), (0.06, 0.001)],
        "99c9cf",
        7,
    )
    blade(p, (0.012, -0.012, -0.046), (0.008, -0.008, 0.034), 0.0045, "e0f6ee")
    p.finish()


def lamb(group):
    p = Part(group, "Lamb with fleece, muzzle and four hooves")
    parts = []
    for x in (-0.088, 0.088):
        for y in (-0.13, 0.13):
            start = len(p.vertices)
            p.limb((x, y, 0.25), (x * 1.1, y * 1.08, 0.045), 0.038, 0.026, "d9c5aa")
            p.egg((x * 1.1, y * 1.1, 0.035), (0.036, 0.045, 0.032), "755e52", 7, 3)
            parts.append((start, len(p.vertices), (x, y, 0.23), x * y > 0))
    p.egg((0, 0.025, 0.302), (0.162, 0.225, 0.159), "ece3cd", 12, 6)
    for i in range(17):
        a = i * 2.4
        p.egg(
            (
                0.117 * math.cos(a),
                0.025 + 0.16 * math.sin(a),
                0.36 + 0.029 * math.sin(3 * a),
            ),
            (0.06, 0.073, 0.065),
            ("f6edda", "e6dbc4", "fff2dc")[i % 3],
            7,
            4,
        )
    p.egg((0, 0.241, 0.324), (0.055, 0.074, 0.076), "f1e5ce", 8, 4)
    head = len(p.vertices)
    p.egg((0, -0.182, 0.392), (0.121, 0.132, 0.119), "e1cbb1")
    p.egg((0, -0.277, 0.36), (0.081, 0.071, 0.055), "d9b8a5")
    for side in (-1, 1):
        p.egg((side * 0.14, -0.178, 0.433), (0.091, 0.043, 0.044), "efddc4", 9, 4)
        p.egg((side * 0.158, -0.19, 0.45), (0.053, 0.03, 0.014), "d9a09a", 8, 3)
        p.egg((side * 0.091, -0.251, 0.417), (0.028, 0.022, 0.028), "3d3533", 9, 4)
        p.egg((side * 0.097, -0.266, 0.427), (0.009, 0.008, 0.009), "fff3dc", 6, 3)
        p.egg((side * 0.032, -0.336, 0.369), (0.024, 0.012, 0.012), "826760", 7, 3)
    for i in range(4):
        p.egg(
            (0.07 * math.cos(i * 1.7), -0.185 + 0.064 * math.sin(i * 1.7), 0.48),
            (0.056, 0.06, 0.042),
            "f7ebd8",
            8,
            4,
        )
    chin = len(p.vertices)
    p.egg((0, -0.272, 0.323), (0.06, 0.055, 0.023), "e7cdb5", 8, 4)
    obj = p.finish()
    obj.shape_key_add(name="Basis")
    for key in ["Left stride", "Right stride", "Graze", "Chew"]:
        pose = obj.shape_key_add(name=key)
        if key in ("Left stride", "Right stride"):
            for start, end, pivot, diagonal in parts:
                rotation = Matrix.Rotation(
                    0.48 if diagonal == (key == "Left stride") else -0.48, 3, "X"
                )
                for i in range(start, end):
                    v = Vector(pivot)
                    pose.data[i].co = v + rotation @ (obj.data.vertices[i].co - v)
        elif key == "Graze":
            pivot = Vector((0, -0.12, 0.29))
            for i in range(head, len(p.vertices)):
                pose.data[i].co = pivot + Matrix.Rotation(1.05, 3, "X") @ (
                    obj.data.vertices[i].co - pivot
                )
        else:
            for i in range(chin, len(p.vertices)):
                pose.data[i].co += Vector((0.009, -0.009, -0.025))
