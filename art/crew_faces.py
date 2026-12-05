"""Painted faces, cupped ears and ringed horns. Shape deltas are in head-local space."""

import math
from mathutils import Vector
from mathutils.bvhtree import BVHTree

TAU = math.tau


def eyes(head, animal, blink=None):
    # Project the skin and lids on the actual skull facets on both sides.
    skull = BVHTree.FromPolygons(head.vertices, head.faces)
    for side in (-1, 1):
        eye(head, skull, side, animal, blink)


def eye(head, skull, side, animal, blink):
    goat = animal == "goat"
    if animal == "lamb":
        centre = Vector((side * 0.091, -0.251, 0.417))
        unit, segments = 0.30, 12
        fur, rim_colour = ("d0baa3", "ddc7ad"), "917761"
    else:
        centre = Vector(
            (
                side * (0.298 if goat else 0.294),
                -0.775 if goat else -0.832,
                1.478 if goat else 1.368,
            )
        )
        unit, segments = 1.0, 24
        fur = ("d0a273", "dbad7b") if goat else ("665b55", "70635b")
        rim_colour = "765c46" if goat else "50443b"
    normal = Vector((side * 0.75, -0.60, 0.28)).normalized()
    across = Vector((side * 0.60, 0.75, 0)).normalized()
    up = normal.cross(across) * side
    width, height = (0.077, 0.039) if goat else (0.074, 0.038)

    def surface(u, v, lift):
        tangent = centre + unit * (across * u + up * (v + 0.08 * u))
        skin, _, _, _ = skull.ray_cast(tangent + 0.16 * unit * normal, -normal, 0.32 * unit)
        if skin is None:
            raise ValueError("The eye socket extends beyond the skull")
        return skin + normal * (unit * lift)

    def seam(u):
        return height * (-0.17 + 0.06 * (u / width) ** 2)

    def vertex(u, v, lift, closed=None):
        i = len(head.vertices)
        pos = surface(u, v, lift)
        head.vertices.append(pos)
        if closed is not None and blink is not None:
            blink[i] = surface(u, *closed) - pos
        return i

    def face(indices, paint):
        head.face(indices if side > 0 else indices[::-1], paint)

    def almond(sine):
        return sine * (0.42 + 0.58 * abs(sine))

    def oval(w, h, lift, upper, lower, du=0.0, dv=0.0):
        rim = []
        for j in range(segments):
            angle = TAU * j / segments
            u = du + w * math.cos(angle)
            v = dv + h * almond(math.sin(angle))
            rim.append(vertex(u, v, lift, (seam(u), 0.003)))
        mid = vertex(du, dv, lift + 0.0015, (seam(du), 0.003))
        for j, edge in enumerate(rim):
            face((edge, rim[(j + 1) % len(rim)], mid), upper if j < len(rim) // 2 else lower)

    # A nearly hidden canthus, a warm iris and the horizontal pupil sit under the lids.
    oval(width, height, 0.0040, "584737", "766248")
    iris = ("745438", "a4804e") if goat else ("674c37", "99764d")
    oval(width * 0.91, height * 0.97, 0.0075, *iris)
    oval(width * 0.66, height * 0.24, 0.0110, "302b27", "382f29", -0.002)
    oval(0.0075, 0.0050, 0.0145, "e3d2b1", "c6bda5", -0.021, 0.010)

    for upper in (False, True):
        previous = None
        sign = 1 if upper else -1
        for j in range(segments - 3):
            angle = math.pi * j / (segments - 4)
            u = -math.cos(angle) * width * 1.015
            arch = almond(math.sin(angle)) * height
            outer, edge = sign * arch * 1.21, sign * arch * (0.69 if upper else 0.86)
            shut = seam(u) * math.sin(angle) - sign * 0.0006
            rim = sign * 0.0028 * math.sin(angle)
            row = (
                vertex(u, outer, 0.0015),
                vertex(u, edge + rim, 0.015, (shut + rim, 0.018)),
                vertex(u, edge, 0.017, (shut, 0.020)),
            )
            if previous:
                lid = fur[0] if upper else fur[1]
                for k, colour in enumerate((lid, rim_colour)):
                    panel = (previous[k], row[k], row[k + 1], previous[k + 1])
                    face(panel[::-1] if upper else panel, colour)
            previous = row


def ear(head, side, goat, motion):
    pivot = Vector((side * 0.238, -0.555 if goat else -0.59, 1.514 if goat else 1.41))
    across = Vector((0, 0.60, 0.80))
    front = Vector((0, -0.80, 0.60))
    skin = "dca976" if goat else "847368"
    hem = "efd2a3" if goat else "bcaa94"
    inner = "db9f8c" if goat else "cb9c90"
    previous = None
    flick = motion["Ear left" if side < 0 else "Ear right"]
    for t, w in [
        (0, 0.045),
        (0.22, 0.098),
        (0.49, 0.122),
        (0.72, 0.111),
        (0.89, 0.076),
        (1, 0.013),
    ]:
        centre = pivot + Vector(
            (
                side * t * (0.453 if goat else 0.471),
                (0.105 if goat else 0.046) * t - 0.035 * math.sin(t * math.pi),
                (
                    0.155 * t - 0.101 * t * t
                    if goat
                    else 0.10 * math.sin(t * math.pi) - 0.146 * t * t
                ),
            )
        )
        row = []
        for cross, depth in [
            (-1, 0),
            (-0.77, 0.029),
            (0, -0.020),
            (0.75, 0.027),
            (1, 0),
            (0, -0.061),
        ]:
            pos = (
                centre + w * cross * across + depth * (0.35 + 0.65 * math.sin(t * math.pi)) * front
            )
            i = len(head.vertices)
            head.vertices.append(pos)
            row.append(i)
            # The cartilage at the base stays put while the tip turns towards a sound.
            flick[i] = Vector(
                (
                    -side * 0.050 * t * t,
                    -0.147 * t * t,
                    (0.105 if goat else 0.174) * t**1.65 + cross * 0.022 * t,
                )
            )
        if previous:
            for j, colour in enumerate(
                (hem, inner, "bc8472" if goat else "b38279", hem, skin, skin)
            ):
                n = (j + 1) % len(row)
                face = (previous[j], row[j], row[n], previous[n])
                head.face(face if side > 0 else face[::-1], colour)
        previous = row


def horns(head, side):
    base = Vector((side * 0.188, -0.535, 1.687))
    controls = [
        base,
        Vector((side * 0.265, -0.53, 1.982)),
        Vector((side * 0.351, -0.33, 2.249)),
        Vector((side * 0.329, 0.055, 2.26)),
    ]
    previous = None
    for j in range(29):
        t = j / 28
        a, b, c, d = controls
        centre = a * (1 - t) ** 3 + 3 * b * t * (1 - t) ** 2 + 3 * c * t * t * (1 - t) + d * t**3
        axis = (
            3 * (b - a) * (1 - t) ** 2 + 6 * (c - b) * (1 - t) * t + 3 * (d - c) * t * t
        ).normalized()
        across = axis.cross(Vector((0, 1, 0))).normalized()
        along = axis.cross(across)
        ridge = (1 - t) * (0.105 if j % 4 == 1 else -0.040 if j % 4 == 0 else 0.015)
        radius = (0.124 * (1 - t) ** 0.70 + 0.006) * (1 + ridge)
        row = []
        for k in range(12):
            q = TAU * k / 12
            row.append(len(head.vertices))
            head.vertices.append(
                centre + across * (radius * math.cos(q)) + along * (radius * 0.84 * math.sin(q))
            )
        if previous:
            for k in range(12):
                n = (k + 1) % 12
                palette = (
                    ("806b51", "ae9373", "bba586") if t < 0.58 else ("ac9476", "c4ae88", "d9c29d")
                )
                colour = (
                    palette[0]
                    if j % 4 == 0
                    else palette[2]
                    if j % 4 == 2 or 4 <= k < 7
                    else palette[1]
                )
                head.face((previous[k], previous[n], row[n], row[k]), colour)
        previous = row
    head.face(tuple(previous), "dac8a6")


def blaze(head, goat):
    """Follow both ellipsoids of the face so the forehead mark reaches the nose."""
    skull = ((-0.58, 1.40), (0.36, 0.34, 0.4)) if goat else ((-0.65, 1.27), (0.355, 0.33, 0.365))
    snout = ((-0.91, (1.36 if goat else 1.22) - 0.055), (0.245, 0.263, 0.175))

    def point(x, z):
        ys = []
        for (y, h), (rx, ry, rz) in (skull, snout):
            d = 1.0 - (x / rx) ** 2 - ((z - h) / rz) ** 2
            if d >= 0:
                ys.append(y - ry * math.sqrt(d))
        return (x, min(ys) - 0.009, z)

    rows = (
        [
            (1.766, 0.019),
            (1.72, 0.071),
            (1.64, 0.080),
            (1.55, 0.058),
            (1.49, 0.044),
            (1.43, 0.049),
            (1.37, 0.027),
            (1.322, 0.010),
        ]
        if goat
        else [
            (1.48, 0.018),
            (1.43, 0.066),
            (1.37, 0.051),
            (1.29, 0.040),
            (1.24, 0.058),
            (1.18, 0.047),
            (1.15, 0.016),
        ]
    )
    previous = None
    for z, width in rows:
        row = []
        for x in (-width, 0, width):
            row.append(len(head.vertices))
            head.vertices.append(point(x, z))
        if previous:
            for k, colour in enumerate(("f1d8ad", "ffe5bb") if goat else ("93827a", "a78f81")):
                head.face((previous[k], row[k], row[k + 1], previous[k + 1]), colour)
        previous = row
