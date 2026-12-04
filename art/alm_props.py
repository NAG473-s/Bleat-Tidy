"""Alpine livestock, wildflowers and movable props. Local forward is Blender -Y."""

import math
import random
from itertools import pairwise

import bpy
from browse_plants import BrowsedPlant, radial
from mathutils import Vector
from mesh_parts import TAU, Part


def joint(part, location=(0, 0, 0), parent=None):
    obj = part.finish()
    obj.parent = parent
    obj.location = location
    return obj


def empty(group, name):
    obj = bpy.data.objects.new(name, None)
    group.objects.link(obj)
    obj.empty_display_size = 0.18
    return obj


def stem(p, points, radii, colour, sides=6):
    for i, (a, b) in enumerate(pairwise(points)):
        p.limb(a, b, radii[i], radii[i + 1], colour, sides)


def blade(p, start, end, width, colour, underside=None):
    """A creased, two-sided lanceolate leaf in the plane of its stalk."""
    a, b = Vector(start), Vector(end)
    side = (b - a).cross(Vector((0, 0, 1)))
    if side.length < 0.0001:
        side = Vector((1, 0, 0))
    across = side.normalized() * width
    mid = a.lerp(b, 0.54)
    ridge = mid + Vector((0, 0, width * 0.40))
    s = len(p.vertices)
    p.vertices.extend((a, mid + across, b, mid - across, ridge))
    for face, tint in [
        ((0, 1, 4), colour),
        ((1, 2, 4), colour),
        ((2, 3, 4), underside or colour),
        ((3, 0, 4), underside or colour),
    ]:
        p.face(tuple(s + i for i in face), tint)
    p.face(tuple(s + i for i in (0, 3, 2, 1)), underside or colour)


def vessel(p, centre, profile, colour, sides=10, aspect=(1, 1)):
    x, y, z = centre
    p.loops(
        [
            [
                (
                    x + r * aspect[0] * math.cos(i * TAU / sides),
                    y + r * aspect[1] * math.sin(i * TAU / sides),
                    z + h,
                )
                for i in range(sides)
            ]
            for h, r in profile
        ],
        colour,
    )


def brass_bell(p, x, y, z, size):
    """The hanger is at z, with the lip and clapper below."""
    for profile, colour in [
        ([(-0.96, 0.43), (-0.83, 0.56), (-0.51, 0.44), (-0.13, 0.31), (0, 0.22)], "bc8444"),
        ([(-0.94, 0.56), (-0.84, 0.57)], "f3c575"),
        ([(-0.52, 0.46), (-0.46, 0.45)], "e7b45b"),
    ]:
        vessel(p, (x, y, z), [(h * size, r * size) for h, r in profile], colour, 10, (1, 0.79))
    p.egg((x, y, z - size * 0.99), (size * 0.15, size * 0.13, size * 0.17), "725143", 8, 3)


def daisy(p, pos, radius, colour, middle="edbc56", petals=6):
    x, y, z = pos
    for i in range(petals):
        a = i * TAU / petals
        blade(
            p,
            (x, y, z),
            (x + radius * math.cos(a), y + radius * math.sin(a), z + 0.23 * radius),
            radius * 0.28,
            colour,
        )
    p.egg((x, y, z + 0.13 * radius), (radius * 0.29, radius * 0.29, radius * 0.25), middle, 7, 3)


def paint_hide(p, sections, pattern):
    # Cut the two colours into one skin along a continuous piebald contour.
    # Each flank has a different pattern; both meet seamlessly along the spine.
    n = 16
    rings = [
        [Vector((rx * math.cos(TAU * i / n), y, h + rz * math.sin(TAU * i / n))) for i in range(n)]
        for y, rx, rz, h in sections
    ]
    patches = [
        (2.35, 0.8, 1.22, 2.1),
        (5.7, 15.2, 1.40, 2.65),
        (1.6, 8.2, 1.1, 2.2),
        (5.35, 7.15, 1.38, 2.15),
        (3.1, 10.15, 0.84, 1.25),
        (3.56, 3.8, 0.52, 0.85),
    ]

    def colour_field(u, v):
        jitter = 0.14 * math.sin(1.7 * u + v * TAU / 4 + pattern) + 0.11 * math.cos(v * TAU / 8 - 2.6 * u)
        v = (v + 0.57 * pattern * math.sin(u * 1.1)) % n
        return (
            1
            + jitter
            - min(
                ((u - cx) / w) ** 2 + (min(abs(v - cy), n - abs(v - cy)) / h) ** 2
                for cx, cy, w, h in patches
            )
        )

    def chip(verts, colour):
        start = len(p.vertices)
        p.vertices.extend(verts)
        p.face(tuple(range(start, start + len(verts))), colour)

    def sample(k, i):
        u, v = k / 2, i / 2
        row = min(int(u), len(rings) - 2)
        col = int(v) % n
        a = rings[row][col].lerp(rings[row][(col + 1) % n], v % 1)
        b = rings[row + 1][col].lerp(rings[row + 1][(col + 1) % n], v % 1)
        return a.lerp(b, u - row), colour_field(u, v)

    def patch_triangle(tri):
        for sign, tint in ((1, "f2e7d0"), (-1, ["9d5a39", "9c6443", "905436"][pattern % 3])):
            vertices = []
            for i, (a, fa) in enumerate(tri):
                b, fb = tri[(i + 1) % 3]
                if sign * fa >= 0:
                    vertices.append(a)
                if fa * fb < 0:
                    vertices.append(a.lerp(b, fa / (fa - fb)))
            if len(vertices) >= 3:
                chip(vertices, tint)

    chip(rings[0], "985b3e")
    chip(list(reversed(rings[-1])), "9b6244")
    rows = [[sample(k, i) for i in range(n * 2)] for k in range(2 * (len(rings) - 1) + 1)]
    for first, second in pairwise(rows):
        for i in range(n * 2):
            j = (i + 1) % (n * 2)
            a, b, c, d = first[i], second[i], second[j], first[j]
            patch_triangle((a, b, c))
            patch_triangle((a, c, d))


def cow(group, festive=False, label="Cow", parent=None, pattern=0):
    """Articulated parts are built around their pivots and also form the two static cow exports."""
    p = Part(group, label + " | hide and markings")
    # Offset loops along the spine make a broad rump, rib cage, withers and breast. Markings
    # are painted onto adjacent hide faces and wrap around the body without floating patches.
    sections = [
        (-0.71, 0.13, 0.22, 0.85),
        (-0.62, 0.24, 0.31, 0.86),
        (-0.43, 0.30, 0.37, 0.84),
        (-0.17, 0.35, 0.37, 0.84),
        (0.09, 0.36, 0.38, 0.84),
        (0.33, 0.355, 0.39, 0.86),
        (0.57, 0.32, 0.38, 0.87),
        (0.69, 0.24, 0.31, 0.87),
        (0.74, 0.11, 0.21, 0.86),
    ]
    paint_hide(p, sections, pattern)
    p.egg((0, -0.55, 1.00), (0.235, 0.285, 0.37), "a56445")
    p.egg((0, 0.32, 0.51), (0.145, 0.16, 0.085), "d5a28d", 9, 4)
    joint(p, parent=parent)
    head = Part(group, label + " | face, ears and horns")
    head.egg((0, -0.13, 0.10), (0.222, 0.26, 0.23), "9e6042", 12, 6)
    head.egg((0, -0.245, 0.075), (0.11, 0.151, 0.19), "fff0d9", 10, 5)
    head.egg((0, -0.31, -0.02), (0.191, 0.15, 0.111), "dfad93", 10, 5)
    for side in (-1, 1):
        head.egg((side * 0.088, -0.435, -0.005), (0.037, 0.025, 0.023), "664738", 8, 4)
        head.egg((side * 0.173, -0.243, 0.146), (0.048, 0.045, 0.053), "5f3b2e", 9, 4)
        head.egg((side * 0.183, -0.263, 0.151), (0.03, 0.032, 0.036), "292c28", 9, 4)
        head.egg((side * 0.195, -0.282, 0.166), (0.011, 0.013, 0.012), "fff4d8", 7, 3)
        ear = [(side * 0.13, -0.045, 0.17), (side * 0.24, -0.042, 0.21), (side * 0.405, -0.00, 0.245)]
        stem(head, ear, [0.055, 0.084, 0.013], "86533b")
        stem(
            head,
            [(side * 0.205, -0.102, 0.202), (side * 0.30, -0.084, 0.222), (side * 0.37, -0.039, 0.24)],
            [0.035, 0.030, 0.004],
            "da9983",
        )
        horn = [
            (side * 0.142, -0.014, 0.226),
            (side * 0.19, 0.003, 0.319),
            (side * 0.263, 0.025, 0.369),
            (side * 0.272, 0.048, 0.431),
        ]
        stem(head, horn, [0.054, 0.044, 0.024, 0.004], "d8bd8c", 8)
    head.egg((0, -0.106, 0.285), (0.105, 0.103, 0.08), "884b32", 9, 4)
    if festive:
        # A crown of spruce sprigs and alternating campion, daisies and gentians.
        for i in range(18):
            a = i * TAU / 18
            x, y = 0.231 * math.cos(a), -0.09 + 0.175 * math.sin(a)
            z = 0.258 + 0.04 * math.sin(a)
            blade(
                head,
                (x * 0.85, y, z),
                (x * 1.25, y + 0.057 * math.sin(a), z + 0.105),
                0.025,
                "2c5844",
                "598056",
            )
            if i % 2 == 0:
                daisy(
                    head,
                    (x, y, z + 0.045),
                    0.069,
                    ["f9df9b", "c64851", "6f75c1", "e99876", "f9ece1"][i // 2 % 5],
                )
        for side in (-1, 1):
            head.limb((side * 0.197, -0.00, 0.24), (side * 0.229, 0.035, -0.054), 0.027, 0.019, "bd4252", 5)
            head.limb((side * 0.21, 0.014, 0.235), (side * 0.25, 0.085, 0.01), 0.019, 0.008, "e6b352", 5)
    h = joint(head, (0, -0.58, 1.12), parent)
    collar = Part(group, label + " | leather collar and bell")
    for side in (-1, 1):
        stem(
            collar,
            [
                (side * 0.16, 0.01, 0.10),
                (side * 0.225, -0.082, -0.066),
                (side * 0.165, -0.183, -0.232),
                (side * 0.035, -0.253, -0.263),
            ],
            [0.045, 0.048, 0.046, 0.039],
            "a63e3e" if festive else "654635",
        )
        if festive:
            for k in range(3):
                collar.egg(
                    (side * (0.224 - k * 0.009), -0.08 - k * 0.030, -0.056 - k * 0.051),
                    (0.014, 0.019, 0.016),
                    "efc77a",
                    6,
                    3,
                )
    brass_bell(collar, 0, -0.253, -0.255, 0.208 if festive else 0.176)
    bell = joint(collar, (0, -0.55, 1.12), parent)
    legs = []
    for name, x, y in [
        ("FL", -0.205, -0.433),
        ("FR", 0.205, -0.433),
        ("HL", -0.207, 0.459),
        ("HR", 0.207, 0.459),
    ]:
        p = Part(group, label + " | leg " + name)
        bend = 0.084 if name.startswith("H") else -0.023
        stem(
            p,
            [(0, 0, 0), (0, bend, -0.245), (0, 0.015, -0.415), (0, -0.003, -0.51)],
            [0.114, 0.079, 0.055, 0.05],
            "986044",
            8,
        )
        p.limb((0, 0.015, -0.387), (0, -0.011, -0.527), 0.063, 0.054, "eedfc7", 8)
        for sign in (-1, 1):
            p.egg((sign * 0.033, -0.027, -0.556), (0.037, 0.094, 0.052), "47443b", 8, 4)
        legs.append(joint(p, (x, y, 0.608), parent))
    tail = Part(group, label + " | tail")
    stem(
        tail,
        [(0, 0, 0), (0.026, 0.078, -0.19), (0.052, 0.09, -0.405), (0.085, 0.124, -0.56)],
        [0.044, 0.032, 0.024, 0.018],
        "aa6a43",
    )
    tail.egg((0.083, 0.123, -0.566), (0.052, 0.054, 0.096), "594839", 8, 4)
    return legs, h, bell, joint(tail, (0, 0.648, 1.068), parent)


def hay(group):
    p = Part(group, "Rolled timothy | straw, spirals and twine")
    rng = random.Random(434)

    def point(x, r, a):
        return (x, r * math.sin(a), 0.559 + r * math.cos(a))

    n = 26
    surface = ["cda24d", "daaf56", "deb65b", "d3a650", "e4bc65"]
    rings = [(-0.47, 0.45), (-0.436, 0.523), (-0.31, 0.545), (0.28, 0.55), (0.436, 0.524), (0.47, 0.45)]
    for x, r in rings:
        p.vertices.extend(point(x, r, i * TAU / n) for i in range(n))
    p.face(tuple(range(n)), "d9b560")
    p.face(tuple(i + 5 * n for i in reversed(range(n))), "e3bd67")
    for k in range(5):
        for i in range(n):
            j = (i + 1) % n
            p.face(
                (k * n + i, (k + 1) * n + i, (k + 1) * n + j, k * n + j),
                surface[(i * 3 + k // 2) % len(surface)],
            )
    for sign in (-1, 1):
        for step in range(58):
            angle = lambda t: t * 0.33
            radius = lambda t: 0.024 + 0.0073 * t
            p.limb(
                point(sign * 0.471, radius(step), angle(step)),
                point(sign * 0.472, radius(step + 1), angle(step + 1)),
                0.013,
                0.011,
                "b88c41",
                5,
            )
    for x in (-0.267, 0.257):
        for i in range(n):
            p.limb(
                point(x, 0.55, i * TAU / n), point(x, 0.55, (i + 1) * TAU / n), 0.009, 0.009, "976a39", 5
            )
    for i in range(70):
        x = rng.uniform(-0.42, 0.34)
        a = rng.uniform(0, TAU)
        dx = rng.uniform(0.04, 0.115)
        p.limb(
            point(x, 0.546, a),
            point(x + dx, 0.549, a + rng.uniform(-0.08, 0.08)),
            0.006,
            0.002,
            rng.choice(["f2d684", "b68f47", "ecca75"]),
            4,
        )
    p.finish()


def flower(group, variant):
    p = Part(group, "Basal leaves, stems and alpine blossoms")
    blue = variant == "gentian_blue"
    white = variant == "edelweiss"
    for i in range(9):
        a = i * 2.4
        blade(
            p,
            (0, 0, 0.026),
            (0.138 * math.cos(a), 0.125 * math.sin(a), 0.066 + (i % 3) * 0.016),
            0.027,
            "66866a" if white else "4a7751",
            "73956b",
        )
    for idx, (x, y, h, r) in enumerate(
        [(-0.047, 0.015, 0.32, 0.077), (0.044, -0.035, 0.255, 0.063), (0.047, 0.064, 0.209, 0.052)]
    ):
        stem(
            p,
            [(0, 0, 0), (x * 0.42, y * 0.38, h * 0.46), (x, y, h)],
            [0.010, 0.007, 0.006],
            "759267" if white else "47764d",
        )
        for side in (-1, 1):
            blade(
                p,
                (x * 0.45, y * 0.42, h * 0.46),
                (x + side * 0.079, y + side * 0.033, h * 0.74),
                0.017,
                "8b9e7a" if white else "59894e",
            )
        if white:
            for i in range(9):
                a = TAU * i / 9 + idx * 0.7
                rr = r * (1.16 if i % 2 == 0 else 0.86)
                blade(
                    p,
                    (x, y, h),
                    (x + rr * math.cos(a), y + rr * math.sin(a), h + r * 0.21),
                    r * 0.21,
                    "e6ebd6",
                    "b8c6b3",
                )
            for i in range(6):
                a = i * TAU / 5
                d = r * 0.27 if i < 5 else 0
                p.egg(
                    (x + d * math.cos(a), y + d * math.sin(a), h + 0.013),
                    (r * 0.185, r * 0.185, r * 0.14),
                    "d6ae5d" if i % 2 else "e5c775",
                    7,
                    3,
                )
        else:
            colours = (
                ("283d8a", "4263be", "6589de", "b2beeb")
                if blue
                else ("4c438b", "705da4", "9982c5", "d3b6df")
            )
            sides = 10
            start = len(p.vertices)
            for radius, high in [
                (r * 0.24, h - 0.094),
                (r * 0.52, h - 0.065),
                (r * 0.84, h - 0.028),
                (r, h),
            ]:
                for i in range(sides):
                    a = TAU * i / sides + 0.34 * idx
                    tip = high == h and i % 2 == 0
                    rr = radius * (1.18 if tip else 1)
                    p.vertices.append(
                        (x + rr * math.cos(a), y + rr * math.sin(a), high + (0.033 if tip else 0))
                    )
            for k in range(3):
                for i in range(sides):
                    j = (i + 1) % sides
                    p.face(
                        (
                            start + k * sides + i,
                            start + k * sides + j,
                            start + (k + 1) * sides + j,
                            start + (k + 1) * sides + i,
                        ),
                        colours[(k + (i % 2)) // 2],
                    )
            center = len(p.vertices)
            p.vertices.append((x, y, h - 0.051))
            for i in range(sides):
                p.face(
                    (center, start + 3 * sides + i, start + 3 * sides + (i + 1) % sides), colours[2 + i % 2]
                )
            p.egg((x, y, h - 0.040), (0.013, 0.013, 0.012), "f2cd69", 7, 3)
    p.finish()


def scrub(group):
    p = BrowsedPlant(group, "Mountain pine | crooked limbs, needle sprays and candles")
    rng = random.Random(819)

    for i in range(12):
        a = i * TAU / 12 + rng.uniform(-0.12, 0.12)
        reach = rng.uniform(0.32, 0.44)
        h = rng.uniform(0.16, 0.29)
        heel = radial(0.13, a - 0.13, 0.055)
        elbow = radial(reach * 0.74, a + 0.12, h * 0.57)
        fork = radial(reach, a, h)
        p.limb(radial(0.025, a, 0.025), heel, 0.045, 0.035, "795943")
        p.egg(heel, (0.031, 0.031, 0.014), "c79c71", 7, 3)
        with p.bite("Stems", heel):
            stem(p, [heel, elbow, fork], [0.035, 0.025, 0.009], "8a624b")
        for k in range(4):
            b = a + (k - 1.6) * 0.37
            r = reach * (0.42 + 0.12 * k)
            rise = h + 0.048 + (3 - k) * 0.023
            base = radial(r, b, rise - 0.14)
            end = radial(r + 0.061, b, rise + 0.047)
            with p.bite("Stems", heel):
                p.limb(elbow, base, 0.015, 0.011, "87674e")
            with p.bite("Shoots", base):
                p.limb(base, end, 0.014, 0.007, "986f50")
            for j in range(11):
                t = j / 12
                joint = base.lerp(end, t)
                angle = j * 2.4 + i
                width = 0.084 - 0.036 * t
                tip = joint + radial(width, angle, 0.05 + 0.025 * t)
                with p.bite("Tips" if j > 4 else "Shoots", joint if j > 4 else base):
                    blade(
                        p,
                        joint,
                        tip,
                        0.016,
                        rng.choice(["305e4c", "376b52", "477951", "598c62", "749768"]),
                        "3b6b50",
                    )
            with p.bite("Tips", end):
                p.egg(end, (0.015, 0.015, 0.028), "bc925f", 6, 3)
                if k == 1 and i % 2 == 0:
                    candle = end + radial(0.016, b, 0.057)
                    p.limb(end, candle, 0.018, 0.012, "b0ac65")
                    p.egg(candle, (0.017, 0.017, 0.023), "cbbc79", 7, 3)
    p.finish().scale = (1.23, 1.23, 1)


def mantle_rosette(p, x, y, angle, rng):
    """Pleated, fan-shaped lady's mantle leaves, low enough to sit among the grass."""
    for leaf in range(4):
        turn = angle + leaf * 2.4
        reach = rng.uniform(0.06, 0.11)
        root = (x + reach * math.cos(turn), y + reach * math.sin(turn), rng.uniform(0.08, 0.14))
        p.limb((x, y, 0.01), root, 0.008, 0.006, "527748", 4)
        radius = rng.uniform(0.12, 0.16)
        centre = len(p.vertices)
        p.vertices.append(root)
        for k in range(15):
            direction = turn + (k - 7) * 0.244
            lobe = radius * (1 if k % 2 else 0.83) * (1 - 0.16 * abs(k - 7) / 7)
            p.vertices.append(
                (
                    root[0] + lobe * math.cos(direction),
                    root[1] + lobe * math.sin(direction),
                    root[2] + radius * (0.32 if k % 2 else 0.15),
                )
            )
        for k in range(14):
            p.face((centre, centre + k + 1, centre + k + 2), "89a868" if k % 2 else "648b59")


def alpine_sward(group, kind):
    """Four swards for one-metre mowing cells. Flower beds use separate meshes."""
    from meadow_plants import blade as grass_blade

    tall = kind == "alm_grass_tall"
    matgrass = kind == "alm_matgrass"
    mantle = kind == "alm_mantle"
    rng = random.Random(
        {"alm_grass": 704, "alm_matgrass": 292, "alm_mantle": 930, "alm_grass_tall": 855}[kind]
    )
    p = Part(group, group.name)
    palette = [
        ("3b6956", "5a8769", "8cae77"),
        ("507557", "739868", "a6ba7c"),
        ("477769", "649785", "96b584"),
        ("597653", "7c985e", "b2b97a"),
    ]
    if matgrass:
        palette = [("4b7056", "708955", "a3ae71"), ("4f7055", "829558", "b7b878")]
    roots = 9 if tall else 7
    for i in range(roots):
        a = i * 2.39996
        r = 0.45 * math.sqrt((i + 0.3) / roots)
        x, y = r * math.cos(a) + rng.uniform(-0.04, 0.04), r * math.sin(a) + rng.uniform(-0.04, 0.04)
        if mantle and i in (0, 4):
            mantle_rosette(p, x, y, a, rng)
            continue
        count = rng.randrange(4, 7)
        height = rng.uniform(0.39, 0.58) if tall else rng.uniform(0.17, 0.34)
        for k in range(count):
            angle = a + k * math.tau / count + rng.uniform(-0.29, 0.29)
            reach = rng.uniform(0.07, 0.17) if matgrass else rng.uniform(0.13, 0.28)
            width = rng.uniform(0.022, 0.036) if matgrass else rng.uniform(0.030, 0.048)
            grass_blade(
                p,
                x + rng.uniform(-0.035, 0.035),
                y + rng.uniform(-0.035, 0.035),
                angle,
                reach,
                height * rng.uniform(0.75, 1.18),
                width,
                rng.choice(palette),
                False,
            )
        if i not in ((1, 3, 5, 8) if tall else (4,)):
            continue
        h = height * (1.46 if tall else 1.10)
        dirx, diry = math.cos(a), math.sin(a)
        foot = (x, y, 0.02)
        top = (x + 0.09 * dirx, y + 0.09 * diry, h)
        p.limb(foot, top, 0.009 if tall else 0.006, 0.005, "799362", 5)
        for j in range(6):
            frac = 0.66 + j * 0.052
            node = (x + frac * 0.09 * dirx, y + frac * 0.09 * diry, h * frac)
            angle = a + j * 2.05
            reach = (1 - frac) * 0.32
            tip = (node[0] + math.cos(angle) * reach, node[1] + math.sin(angle) * reach, node[2] + 0.045)
            p.limb(node, tip, 0.005, 0.0035, "9ba66b", 4)
            p.limb(
                tip,
                (tip[0] + 0.018 * dirx, tip[1] + 0.018 * diry, tip[2] + 0.031),
                0.011,
                0.002,
                "d1bd7d" if tall else "adb780",
                5,
            )
    p.finish()
