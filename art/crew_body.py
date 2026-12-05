"""Soft tissue, cloven feet and sewn neckerchiefs for the two adult grazers."""

import math
from mathutils import Vector
from mesh_parts import Part, TAU
from pasture_coats import neck_fleece


def soft(part):
    obj = part.finish()
    for face in obj.data.polygons:
        face.use_smooth = True
    return obj


def hoof(p, x, y, side, goat):
    """One claw with a broad heel, tapered toe and a flat bearing edge."""
    row_before = None
    for z, width, length, drift in [
        (0.004, 0.045, 0.099, -0.005),
        (0.037, 0.050, 0.105, -0.012),
        (0.093, 0.045, 0.085, 0.011),
        (0.129, 0.035, 0.060, 0.036),
    ]:
        row = []
        for j in range(12):
            a = TAU * j / 12
            front = max(0.0, -math.sin(a))
            cx = x + side * (0.039 + front * 0.019)
            row.append(len(p.vertices))
            p.vertices.append(
                (cx + width * (1 - 0.23 * front) * math.cos(a), y + drift + length * math.sin(a), z)
            )
        if row_before is None:
            p.face(tuple(reversed(row)), "443e3d")
        else:
            for j in range(12):
                n = (j + 1) % 12
                colour = (
                    ("8c796a" if goat else "80736b")
                    if z > 0.10
                    else ("655c56" if j in (7, 8, 9) else "514b49")
                )
                p.face((row_before[j], row_before[n], row[n], row[j]), colour)
        row_before = row
    p.face(tuple(row), "72665e")


def leg(group, x, y, goat):
    front = y < 0
    p = Part(group, f"{'Front' if front else 'Hind'} {'left' if x < 0 else 'right'} leg")
    previous = None
    # A bent hock breaks the hind silhouette; the front cannon is straight below the knee.
    for z, dx, dy, rx, ry, paint in [
        (0.105, 0, -0.006, 0.072, 0.073, "99816e" if goat else "968474"),
        (0.175, 0, 0.031, 0.076, 0.080, "776858"),
        (0.268, 0, 0.045 if front else 0.103, 0.066, 0.063, "675b54"),
        (0.375, -0.01, 0.016 if front else 0.138, 0.071, 0.079, "796559"),
        (0.455, -0.013, -0.012 if front else 0.069, 0.089, 0.087, "8c725e" if goat else "76675e"),
        (0.581, -0.018, 0.002 if front else -0.050, 0.097, 0.112, "c4986e" if goat else "968675"),
        (0.718, -0.020, 0.006 if front else -0.058, 0.123, 0.138, "d2ae80" if goat else "c5b39a"),
        (0.870, -0.030, 0.006, 0.138, 0.156, "d3ac7f" if goat else "ddd0b6"),
    ]:
        row = []
        for k in range(12):
            a = TAU * k / 12
            row.append(len(p.vertices))
            p.vertices.append(
                (x + (dx if x > 0 else -dx) + rx * math.cos(a), y + dy + ry * math.sin(a), z)
            )
        if previous:
            for k in range(12):
                n = (k + 1) % 12
                p.face((previous[k], previous[n], row[n], row[k]), paint)
        previous = row
    p.face(tuple(previous), "b89a79" if goat else "d5c6ab")
    for s in (-1, 1):
        hoof(p, x, y - 0.030, s, goat)
    # Dewclaws below the fetlock pick out the heel from behind.
    p.egg((x, y + 0.100, 0.163), (0.044, 0.029, 0.045), "897766", 8, 4)
    return soft(p), (x * 0.95, y, 0.76)


def tail(p, goat):
    start = len(p.vertices)
    pivot = Vector((0, 0.63, 0.95 if goat else 0.91))
    if goat:
        previous = None
        for t, r in [(0, 0.106), (0.27, 0.12), (0.54, 0.113), (0.77, 0.082), (1, 0.013)]:
            pos = pivot + Vector((0.056 * t, 0.29 * t, 0.29 * t + 0.065 * math.sin(t * math.pi)))
            row = []
            for j in range(10):
                a = TAU * j / 10
                row.append(len(p.vertices))
                p.vertices.append(
                    pos + Vector((r * math.cos(a), -0.66 * r * math.sin(a), 0.75 * r * math.sin(a)))
                )
            if previous:
                for j in range(10):
                    n = (j + 1) % 10
                    p.face(
                        (previous[j], row[j], row[n], previous[n]), "efcea0" if j >= 5 else "c69c73"
                    )
            previous = row
    else:
        p.egg((0, 0.76, 0.876), (0.138, 0.151, 0.184), "e8d5b6", 12, 6)
        p.egg((0.009, 0.832, 0.774), (0.112, 0.100, 0.115), "f2e3c9", 11, 6)
    return pivot, range(start, len(p.vertices))


def kerchief(group, goat):
    p = Part(group, "Sewn neckerchief and knotted ends")
    main, shade, light = ("438982", "356f70", "69a69a") if goat else ("b25952", "994746", "d17665")
    piping = "e9c88d" if goat else "f1d4ab"

    def cloth(a, t):
        side, back = math.cos(a), math.sin(a)
        # Back of the collar rests on the withers. The front falls into a folded bib.
        bib = max(0.0, -back) ** 2
        high = 1.33 + 0.102 * back + (0 if goat else 0.014)
        low = high - (0.112 + 0.167 * bib + 0.037 * math.cos(a + 0.48) ** 4)
        width = (0.357 if goat else 0.382) + t * (0.077 if goat else 0.084)
        return Vector((width * side, -0.472 + (0.224 + t * 0.070) * back, high + (low - high) * t))

    steps = 40
    # A continuous neck fills the collar as the poll tips forward to graze.
    rings = []
    centre = Vector((0, -0.472, 1.33 + (0 if goat else 0.014)))
    for radius, forward, rise in [
        (0.61, -0.005, -0.20),
        (0.96, 0, -0.09),
        (0.984, 0, 0.002),
        (0.89, -0.055, 0.061),
        (0.68, -0.127, 0.117),
        (0.27, -0.19, 0.145),
    ]:
        ring = []
        for j in range(steps):
            rim = cloth(TAU * j / steps, 0) - centre
            ring.append(centre + radius * rim + Vector((0, forward, rise)))
        rings.append(ring)
    p.loops(rings, "cda375" if goat else "dfceaf")
    if not goat:
        neck_fleece(p, rings)
    last = None
    for band, t in enumerate((0, 0.085, 0.17, 0.39, 0.70, 0.81, 0.867, 0.943, 1)):
        ring = []
        for j in range(steps):
            a = TAU * j / steps
            at = cloth(a, t)
            ring.append(len(p.vertices))
            p.vertices.append(at)
        if last:
            for j in range(steps):
                n = (j + 1) % steps
                colours = (shade, light, main, main, main, piping, main, shade)
                p.face((last[j], ring[j], ring[n], last[n]), colours[band - 1])
        last = ring
    # Running stitches are bound to the fabric all the way around its hem.
    for j in range(28):
        a = TAU * j / 28
        at = cloth(a, 0.58)
        to = cloth(a + 0.104, 0.61)
        lift = Vector((math.cos(a) * 0.008, math.sin(a) * 0.009, 0.003))
        p.limb(at + lift, to + lift, 0.005, 0.004, piping, 4)
    knot = cloth(-0.50, 0.52) + Vector((0.012, -0.011, 0))
    p.egg(knot, (0.065, 0.077, 0.066), light, 10, 5, -0.4)
    for k in range(2):
        aim = Vector(
            (0.071 if not k else 0.084, 0.166 if not k else -0.021, -0.177 if not k else -0.215)
        )
        across = Vector((0.010, 0.041, 0.013))
        last = None
        for t, w in [(0, 0.40), (0.36, 1), (0.72, 0.79), (1, 0.06)]:
            c = (
                knot
                + aim * t
                + Vector((0.027 * math.sin(math.pi * t), 0, 0.017 * math.sin(2 * math.pi * t)))
            )
            row = []
            for v, crease in [(-w, 0), (0, 0.017 * w), (w, 0)]:
                row.append(len(p.vertices))
                p.vertices.append(c + across * v + Vector((crease, 0, 0)))
            if last:
                for j, colour in enumerate((light, main)):
                    p.sheet((last[j], row[j], row[j + 1], last[j + 1]), colour, shade)
            last = row
    return soft(p)
