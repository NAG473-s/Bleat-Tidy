"""Surface modelling for the sheep's overlapping wool locks and the goat's short coat."""

import math
import random
from itertools import pairwise

from mathutils import Vector
from mesh_parts import Part


def wool_lock(p, centre, normal, width, length, slant, colours):
    # Build from the outer skirt to the raised, curling tip. The skirt sits under the next lock.
    along = Vector((0, 1, 0))
    along = (along - normal * normal.dot(along)).normalized()
    across = along.cross(normal)
    rings = []
    for scale, rise, tip in [
        (1, -0.035, 0),
        (0.90, 0.035, 0),
        (0.62, 0.102, 0.12),
        (0.25, 0.118, 0.34),
    ]:
        row = []
        for j in range(10):
            a = math.tau * j / 10
            u = scale * math.cos(a)
            v = scale * math.sin(a)
            u += slant * (0.30 * v + tip)
            v += tip
            point = centre + width * u * across + length * v * along + normal * rise
            row.append(len(p.vertices))
            p.vertices.append(tuple(point))
        rings.append(row)
    for k, (outer, inner) in enumerate(pairwise(rings)):
        for j in range(10):
            n = (j + 1) % 10
            p.face((outer[j], outer[n], inner[n], inner[j]), colours[k])
    p.face(tuple(rings[-1]), colours[-1])

    # A tapered comma curves over one face. Its width falls to zero at each end.
    previous = None
    for j in range(8):
        t = j / 7
        a = -1.60 + 2.85 * t
        r = 0.67 - 0.48 * t
        u = slant * (r * math.cos(a) + 0.12)
        v = r * math.sin(a) + 0.14
        height = 0.110 + 0.021 * t
        at = centre + across * (width * u) + along * (length * v) + normal * height
        half = across * (0.014 * math.sin(math.pi * t))
        pair = (len(p.vertices), len(p.vertices) + 1)
        p.vertices.extend((tuple(at - half), tuple(at + half)))
        if previous is not None:
            p.face((previous[0], previous[1], pair[1], pair[0]), colours[0])
        previous = pair


def fleece(p):
    rng = random.Random(901)
    coats = [
        ("dcc9a7", "ead8b8", "f7e9c9"),
        ("dfccac", "efdec1", "ffefd2"),
        ("d8c5a6", "e6d3b1", "f2e3c2"),
    ]
    for row, y in enumerate((-0.41, -0.19, 0.055, 0.31, 0.54, 0.69)):
        ry = (y - 0.03) / 0.77
        radius = math.sqrt(1 - ry * ry)
        count = round(3 + 5.2 * radius)
        for j in range(count):
            angle = -0.19 + (j + 0.3 * (row % 2)) * (math.pi + 0.26) / (count - 0.62)
            angle += rng.uniform(-0.035, 0.035)
            nx, nz = radius * math.cos(angle), radius * math.sin(angle)
            normal = Vector((nx / 0.55, ry / 0.77, nz / 0.53)).normalized()
            centre = Vector((0.55 * nx, y, 0.89 + 0.53 * nz))
            width = (0.144 + radius * 0.024) * rng.uniform(0.94, 1.08)
            wool_lock(
                p,
                centre,
                normal,
                width,
                rng.uniform(0.164, 0.20),
                (-1 if (row + j) % 3 else 1),
                rng.choice(coats),
            )


def goat_coat(p):
    # Rings follow the spine. A narrow dark dorsal stripe widens onto the shoulders;
    # the light belly and deep chestnut flanks follow the same surface.
    rings = []
    sides = 26
    for i in range(17):
        latitude = -1.55 + 3.10 * i / 16
        y = 0.03 + 0.77 * math.sin(latitude)
        r = math.cos(latitude)
        ring = []
        for j in range(sides):
            a = math.tau * j / sides
            ring.append(len(p.vertices))
            p.vertices.append(
                (0.48 * r * math.sin(a), y, 0.89 + 0.44 * r * math.cos(a))
            )
        rings.append(ring)
    for i, (front, rear) in enumerate(pairwise(rings)):
        for j in range(sides):
            n = (j + 1) % sides
            lat = min(j + 0.5, sides - j - 0.5)
            if lat < (2 if i < 7 or i > 13 else 1):
                colour = "925e48"
            elif lat < 3 and i < 9:
                colour = "b57b54"
            elif lat > 8.5 + 0.7 * math.cos(i * 0.52):
                colour = "e9c895"
            elif lat > 6 and i > 9:
                colour = "dba675"
            else:
                colour = "d39761"
            p.face((front[j], front[n], rear[n], rear[j]), colour)
    p.face(tuple(reversed(rings[0])), "b9825c")
    p.face(tuple(rings[-1]), "d4a674")


def blaze(p):
    # The ivory blaze lies on the bridge between the eyes and narrows above the nose.
    outline = [
        (-0.065, -0.751, 1.732),
        (-0.083, -0.838, 1.662),
        (-0.054, -0.915, 1.552),
        (-0.027, -0.947, 1.467),
        (0, -0.953, 1.444),
        (0.042, -0.931, 1.535),
        (0.080, -0.844, 1.652),
        (0.043, -0.750, 1.734),
    ]
    start = len(p.vertices)
    p.vertices.extend(outline + [(0, -0.886, 1.608)])
    for i in range(len(outline)):
        p.face(
            (start + i, start + (i + 1) % len(outline), start + len(outline)),
            "f5ddb1" if i < 4 else "edc899",
        )


def mouthful(group):
    """Three folded blades between the sheep's lips, authored in the extended pose."""
    p = Part(group, "Fresh blades between the lips")
    for side, span, drop, colour in [
        (1, 0.39, 0.17, "8ea550"),
        (1, 0.30, 0.042, "bcca71"),
        (-1, 0.32, 0.10, "88a65d"),
    ]:
        blade = []
        for t, width in [(0, 0.011), (0.32, 0.031), (0.73, 0.020), (1, 0.002)]:
            x = side * (0.043 + span * t)
            y = -1.032 - 0.18 * t
            z = 1.080 + 0.085 * math.sin(math.pi * t) - drop * t
            blade.append(len(p.vertices))
            p.vertices.extend([(x, y, z - width), (x, y - 0.017, z), (x, y, z + width)])
        for a, b in pairwise(blade):
            for k, c in enumerate((colour, "ccce7b")):
                face = (a + k, b + k, b + k + 1, a + k + 1)
                p.face(face if side > 0 else face[::-1], c)
    return p.finish()
