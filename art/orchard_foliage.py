"""Branch-scale leaf masses and folded sprays for the pasture trees."""

import math
import random

from mathutils import Vector
from mesh_parts import TAU

# Interior shadow, lower branches, mature leaves, new growth, sunlit edge.
APPLE = ("446b52", "557e5a", "68945d", "8ca869", "b3bd79")
PEAR = ("496e58", "5d805b", "77965c", "99ae66", "b9c478")
MAY = ("54755c", "688d63", "85a46b", "a6b97a", "c0cc8c")
CHERRY = ("3f6956", "507c56", "66915c", "83a362", "a9b971")
POPLAR = ("446b61", "5b8471", "72966f", "92aa79", "afbc85")


def offset(point, bearing, reach, height):
    x, y, z = point
    return (x + math.cos(bearing) * reach, y + math.sin(bearing) * reach, z + height)


def leaf(p, root, angle, reach, width, end_height, paint):
    """Two creased halves meet at a raised midrib; a pale facet turns over at the tip."""
    a = Vector(root)
    direction = Vector((math.cos(angle), math.sin(angle), 0))
    across = Vector((-direction.y, direction.x, 0))
    along = direction * reach + Vector((0, 0, end_height))
    first = len(p.vertices)
    p.vertices.extend(
        [
            a,
            a + along * 0.31 - across * width * 0.74,
            a + along * 0.63 - across * width,
            a + along + across * width * 0.12,
            a + along * 0.57 + across * width,
            a + along * 0.27 + across * width * 0.75,
            a + along * 0.46 + Vector((0, 0, width * 0.62)),
        ]
    )
    for face, color in [
        ((0, 1, 6), paint[0]),
        ((1, 2, 3, 6), paint[0]),
        ((3, 4, 6), paint[1]),
        ((4, 5, 0, 6), paint[1]),
    ]:
        p.face(tuple(first + i for i in face), color)
    p.face(tuple(first + i for i in (0, 5, 4, 3, 2, 1)), paint[0])


def flowers(p, pos, a, scale, pink):
    # Five shallow, round-ended petals. The centre remains a separate warm dot at playing distance.
    for i in range(5):
        d = a + i * TAU / 5
        base = offset(pos, d, scale * 0.09, 0)
        first = len(p.vertices)
        p.vertices.extend(
            (
                base,
                offset(pos, d - 0.43, scale * 0.69, scale * 0.19),
                offset(pos, d - 0.21, scale, scale * 0.36),
                offset(pos, d + 0.25, scale * 0.95, scale * 0.44),
                offset(pos, d + 0.49, scale * 0.63, scale * 0.25),
            )
        )
        p.face(
            tuple(first + j for j in range(5)), ("e8a4ac", "f3c9c6", "fff0da")[(pink + i // 3) % 3]
        )
    p.egg(
        (pos[0], pos[1], pos[2] + scale * 0.14),
        (scale * 0.26, scale * 0.25, scale * 0.23),
        "e8bb73",
        6,
        2,
    )


def crown(p, centre, radii, seed, palette, *, flowering=False, distant=False):
    """An asymmetric bough with deep scallops and separate outer twigs that let light through."""
    rng = random.Random(seed)
    x, y, z = centre
    sx, sy, sz = radii
    turn = rng.uniform(0, TAU)
    sides = 14
    lobes = [
        rng.uniform(0.90, 1.10) if j % 2 == 0 else rng.uniform(0.72, 0.88) for j in range(sides)
    ]
    loops = []
    for h, spread, drift in [
        (-0.68, 0.37, -0.10),
        (-0.34, 0.83, -0.06),
        (0.08, 1.0, 0),
        (0.49, 0.78, 0.08),
        (0.81, 0.37, 0.11),
    ]:
        loop = []
        for j in range(sides):
            a = turn + j * TAU / sides + drift
            r = spread * lobes[j]
            loop.append(len(p.vertices))
            p.vertices.append(
                (
                    x + sx * (math.cos(a) * r + 0.08 * h),
                    y + sy * math.sin(a) * r,
                    z + sz * (h + 0.12 * math.sin(3 * a + h) + 0.07 * math.cos(5 * a)),
                )
            )
        loops.append(loop)
    p.face(tuple(reversed(loops[0])), palette[0])
    for row, (lo, hi) in enumerate(zip(loops, loops[1:])):
        for j in range(sides):
            k = (j + 1) % sides
            sun = math.cos(turn + j * TAU / sides - 0.4)
            tint = max(0, min(4, row + (sun > 0.38) - (sun < -0.67 and row > 0)))
            p.face((lo[j], lo[k], hi[k], hi[j]), palette[tint])
    p.face(tuple(loops[-1]), palette[3])
    # Each spray grows from a real twig that remains visible through the gaps between leaves.
    # Far crowns keep the scalloped outline and a few large sprays at the silhouette.
    sprays = 6 if distant else 14
    for j in range(sprays):
        top = j >= sprays - (2 if distant else 4)
        a = turn + j * 2.39996
        r = rng.uniform(0.38, 0.60) if top else rng.uniform(0.78, 0.97)
        h = rng.uniform(0.54, 0.78) if top else rng.uniform(-0.24, 0.32)
        root = (x + sx * r * math.cos(a), y + sy * r * math.sin(a), z + sz * h)
        size = min(sx, sy)
        length = size * rng.uniform(0.31, 0.53)
        angle = a + rng.uniform(-0.38, 0.38)
        end = offset(root, angle, length, size * 0.06)
        p.limb(root, end, size * 0.017, size * 0.0055, "867951", 5)
        for k in (0, 3) if distant else range(4):
            t = 0.20 + k * 0.24
            base = Vector(root).lerp(Vector(end), t)
            side = 1 if k % 2 else -1
            leaf_length = size * rng.uniform(0.25, 0.39)
            shade = 3 if top or k == 3 else 2
            leaf(
                p,
                base,
                angle + side * (0.66 + 0.23 * k),
                leaf_length,
                leaf_length * 0.26,
                size * rng.uniform(-0.18, 0.16),
                (palette[shade - 1], palette[shade + 1]),
            )
        if flowering and j % 2 == 0:
            for k in (2,) if distant else range(3):
                pos = offset(
                    end,
                    angle + k * 2.2,
                    size * (0.045 + 0.063 * k),
                    size * (0.025 + 0.055 * (k % 2)),
                )
                flowers(p, pos, angle + k * 0.8, size * (0.14 + 0.030 * k), k % 2)
    if flowering and not distant:
        # Upright flower spurs break through the leaf mass as well as overhanging its edge.
        for j in range(3):
            a = turn + j * TAU / 3
            top = (x + 0.42 * sx * math.cos(a), y + 0.42 * sy * math.sin(a), z + 0.78 * sz)
            bud = offset(top, a, 0.12 * size, 0.12 * sz)
            p.limb(
                offset(top, a, -0.08 * size, -0.19 * sz),
                bud,
                0.020 * size,
                0.009 * size,
                "8c785a",
                5,
            )
            flowers(p, bud, a, 0.21 * size, j)
            flowers(p, offset(bud, a + 1.7, 0.19 * size, -0.06 * sz), a + 0.8, 0.14 * size, j + 1)


def bark_marks(p, base, s, cherry=False):
    """Short lenticels on cherry bark and split ridges on orchard trunks."""
    x, y, z = base
    for i in range(12):
        a = i * 2.39996
        h = (0.19 + 0.106 * i) * s
        radius = (0.192 - 0.043 * i / 12) * s
        at = (x + math.cos(a) * radius, y + math.sin(a) * radius, z + h)
        tang = a + math.pi / 2
        if cherry:
            p.limb(
                offset(at, tang, -0.07 * s, 0),
                offset(at, tang, 0.079 * s, 0.016 * s),
                0.011 * s,
                0.005 * s,
                "c49a78",
                4,
            )
        else:
            p.limb(at, offset(at, tang, 0.032 * s, 0.19 * s), 0.016 * s, 0.003 * s, "a88866", 5)


def conifer_tip(p, pos, angle, size, snowy=False):
    # Drooping outer needles are spaced between the solid branch whorls.
    tip = offset(pos, angle, size * 0.72, -size * 0.19)
    p.limb(pos, tip, size * 0.029, size * 0.009, "796f54", 5)
    for k in range(3):
        base = Vector(pos).lerp(Vector(tip), 0.17 + k * 0.28)
        for side in (-1, 1):
            leaf(
                p,
                base,
                angle + side * 0.68,
                size * (0.56 - k * 0.075),
                size * 0.075,
                -size * (0.12 + 0.05 * k),
                ("557968", "a7bbb0") if snowy else ("58785b", "8fa16c"),
            )
