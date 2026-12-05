"""Surface modelling for the sheep's overlapping wool locks and the goat's short coat."""

import math
import random
from itertools import pairwise

from mathutils import Vector
from mesh_parts import Part
from orchard_foliage import leaf


def wool_lock(p, centre, normal, width, length, slant, colours, loft=1.0):
    # Build from the outer skirt to the raised, curling tip. The skirt sits under the next lock.
    along = Vector((0, 1, 0))
    along = (along - normal * normal.dot(along)).normalized()
    across = along.cross(normal)
    rings = []
    for scale, rise, tip in [
        (1, -0.040, -0.10),
        (0.93, 0.009, -0.06),
        (0.77, 0.063, 0.02),
        (0.57, 0.086, 0.15),
        (0.30, 0.096, 0.24),
        (0.087, 0.094, 0.39),
    ]:
        row = []
        for j in range(10):
            a = math.tau * j / 10
            u = scale * math.cos(a)
            v = scale * math.sin(a)
            u *= 1.0 - 0.24 * math.sin(a)
            u += slant * (0.23 * v + tip)
            v += tip
            point = (
                centre
                + width * u * across
                + length * v * along
                + normal * (loft * (rise + 0.009 * scale * math.sin(2 * a)))
            )
            row.append(len(p.vertices))
            p.vertices.append(tuple(point))
        rings.append(row)
    for k, (outer, inner) in enumerate(pairwise(rings)):
        for j in range(10):
            n = (j + 1) % 10
            p.face((outer[j], outer[n], inner[n], inner[j]), colours[min(k // 2, 2)])
    p.face(tuple(rings[-1]), colours[-1])

    # A tapered comma curves over one face. Its width falls to zero at each end.
    previous = None
    for j in range(8):
        t = j / 7
        a = -1.45 + 4.25 * t
        r = 0.63 - 0.52 * t
        u = slant * (r * math.cos(a) + 0.12)
        v = r * math.sin(a) + 0.14
        height = loft * (0.105 + 0.008 * t)
        at = centre + across * (width * u) + along * (length * v) + normal * height
        half = (across * (slant * math.cos(a)) + along * math.sin(a)) * (
            0.011 * loft * math.sin(math.pi * t)
        )
        pair = (len(p.vertices), len(p.vertices) + 1)
        p.vertices.extend((tuple(at - half), tuple(at + half)))
        if previous is not None:
            face = (previous[0], previous[1], pair[1], pair[0])
            p.face(face if slant > 0 else face[::-1], colours[0])
        previous = pair


def neck_fleece(p, rings):
    # Short curls cover the nape exposed between the forelock and collar during a bite.
    colours = ("d6c3a6", "e6d3b3", "f1e0c3")
    steps = len(rings[0])
    for band, count, width in [(2, 15, 0.088), (3, 11, 0.089), (4, 8, 0.080)]:
        outer, inner = rings[band : band + 2]
        for j in range(count):
            i = round((j + (band % 2) * 0.5) * steps / count) % steps
            tangent = outer[(i + 1) % steps] - outer[i - 1]
            normal = tangent.cross(inner[i] - outer[i]).normalized()
            at = outer[i].lerp(inner[i], 0.48)
            wool_lock(p, at, normal, width, 0.092, 1 if at.x > 0 else -1, colours, 0.44)
    crown = sum(rings[-1], Vector((0, 0, 0))) / steps
    wool_lock(p, crown, Vector((0, -0.415, 0.91)).normalized(), 0.10, 0.091, 1, colours, 0.42)


def fleece(p):
    rng = random.Random(901)
    coats = [
        ("dcc9a7", "ead8b8", "f7e9c9"),
        ("dfccac", "efdec1", "ffefd2"),
        ("d8c5a6", "e6d3b1", "f2e3c2"),
    ]
    for row, y in enumerate((-0.52, -0.34, -0.13, 0.08, 0.30, 0.49, 0.655)):
        ry = (y - 0.03) / 0.77
        radius = math.sqrt(1 - ry * ry)
        count = round(4 + 5.2 * radius)
        for j in range(count):
            angle = -0.51 + (j + 0.48 * (row % 2)) * (math.pi + 0.92) / (count - 0.50)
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
                (-1 if math.cos(angle) > 0 else 1),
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
                (
                    (0.49 + 0.045 * math.cos(latitude * 3.0) - 0.028 * math.sin(latitude * 4.0))
                    * r
                    * math.sin(a),
                    y,
                    0.89
                    + 0.047 * math.cos(latitude * 3.4)
                    + (0.449 + 0.041 * math.sin(latitude * 2.7)) * r * math.cos(a),
                )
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


def mouthful(group, goat):
    """Sculpt food about the lip pin in pasture axes, so its free end hangs under gravity."""
    if goat:
        p = Part(group, "Freshly stripped shoot")
        root, elbow, tip = (0, -1.08, 1.224), (0.20, -1.33, 1.275), (0.43, -1.52, 1.16)
        p.limb(root, elbow, 0.019, 0.014, "c4a572", 6)
        p.limb(elbow, tip, 0.014, 0.006, "a58b5e", 5)
        for k in range(5):
            pos = Vector(elbow).lerp(Vector(tip), 0.06 + 0.21 * k)
            angle = 0.76 if k % 2 else -1.44
            leaf(p, pos, angle, 0.165 - 0.013 * k, 0.047, -0.048 + 0.014 * k, ("769458", "c0c879"))
        return p.finish()
    p = Part(group, "Plucked fescue between the lips")
    for side, span, forward, drop, colour in [
        (1, 0.40, 0.40, 0.16, "85a455"),
        (1, 0.22, 0.53, 0.05, "acbc65"),
        (-1, 0.37, 0.33, 0.13, "91ad5c"),
        (-1, 0.19, 0.45, 0.012, "adbd6b"),
    ]:
        blade = []
        for t, width in [(0, 0.012), (0.32, 0.037), (0.73, 0.027), (0.96, 0.014), (1, 0.012)]:
            x = side * (0.043 + span * t)
            y = -1.071 - forward * t + 0.032 * math.sin(t * math.pi * 2)
            z = 1.085 + 0.075 * math.sin(math.pi * t) - drop * t
            blade.append(len(p.vertices))
            p.vertices.extend(
                [
                    (x - side * width * 0.51, y, z - width * 0.74),
                    (x, y - 0.014, z + 0.009),
                    (x + side * width * 0.51, y, z + width * 0.74),
                ]
            )
        for a, b in pairwise(blade):
            for k, c in enumerate((colour, "d2d27e") if b != blade[-1] else ("efd79a", "dfcd89")):
                face = (a + k, b + k, b + k + 1, a + k + 1)
                p.sheet(face if side > 0 else face[::-1], c, colour)
    return p.finish()
