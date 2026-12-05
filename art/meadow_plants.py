"""Small patches of folded fescue, clover, oat grass and freshly grazed turf."""

import math
import random

from mesh_parts import Part

LEAVES = [
    ("41694e", "668954", "a7bd6e"),
    ("527b50", "7c9f57", "bfd17a"),
    ("597e50", "84a45e", "c4cf83"),
    ("3e7055", "6e995a", "aac373"),
]


def blade(p, x, y, angle, reach, height, width, colours, cropped):
    dx, dy = math.cos(angle), math.sin(angle)
    root, middle, sun = colours
    first = len(p.vertices)
    # A crease catches the light along the spine. The tip curves downwind.
    for t, spread, lift in [
        (0, 0.62, 0),
        (0.33, 1, 0.62),
        (0.68, 0.75, 1.0),
        (1, 0.59 if cropped else 0.025, 0.70 if cropped else 0.94),
    ]:
        bend = t * t * reach
        curl = math.sin(t * math.pi) * reach * 0.16
        cx, cy = x + dx * bend - dy * curl, y + dy * bend + dx * curl
        w = width * spread
        p.vertices.extend(
            [
                (cx - dy * w, cy + dx * w, height * lift),
                (cx - dx * w * 0.4, cy - dy * w * 0.4, height * lift + w * 0.28),
                (cx + dy * w, cy - dx * w, height * lift),
            ]
        )
    for k, (shade, light) in enumerate([(root, middle), (middle, sun), (middle, sun)]):
        a = first + k * 3
        p.face((a, a + 3, a + 4, a + 1), shade)
        p.face((a + 1, a + 4, a + 5, a + 2), light)
    if cropped:
        # An oblique, straw-coloured fracture is visible across the squared-off tip.
        a = first + 9
        lip = len(p.vertices)
        for i in range(3):
            px, py, pz = p.vertices[a + i]
            p.vertices.append((px + dx * 0.013, py + dy * 0.013, pz - 0.008 - 0.003 * i))
        p.face((a, lip, lip + 1, a + 1), "d9cc92")
        p.face((a + 1, lip + 1, lip + 2, a + 2), sun)


def clippings(group):
    p = Part(group, "Folded grass tips and torn fibres")
    for x, y, a, reach, h, w, colours in [
        (-0.019, 0, 0.35, 0.151, 0.090, 0.021, ("c7bb82", "83a15a", "bdcb76")),
        (0.014, 0.012, 2.65, 0.108, 0.127, 0.018, ("dac78b", "68945e", "a6bf70")),
    ]:
        blade(p, x, y, a, reach, h, w, colours, False)
    p.finish()


def clover(p, x, y, angle, size, base=0.058):
    for i in range(3):
        a = angle + math.tau * i / 3
        dx, dy = math.cos(a), math.sin(a)
        start = len(p.vertices)
        for t, w, h in [
            (0, 0, 0),
            (0.55, -0.40, 0.20),
            (0.88, -0.29, 0.34),
            (1, -0.11, 0.27),
            (0.88, 0, 0.24),
            (1, 0.11, 0.27),
            (0.88, 0.29, 0.34),
            (0.55, 0.40, 0.20),
            (0.52, 0, 0.35),
        ]:
            p.vertices.append(
                (x + (dx * t - dy * w) * size, y + (dy * t + dx * w) * size, base + h * size)
            )
        p.face(tuple(start + k for k in (0, 1, 2, 3, 4, 8)), "84aa6c")
        p.face(tuple(start + k for k in (0, 8, 4, 5, 6, 7)), "b8ca83")


def patch(group, kind, seed):
    rng = random.Random(seed)
    tall = kind == "oats"
    p = Part(group, "Nodding oat heads" if tall else "Folded fescue and clover")
    # Jittered roots fill a tile without drawn borders. Allow tips to overlap neighbours.
    for row in range(3):
        for col in range(3):
            x = (col - 1) * 0.28 + rng.uniform(-0.075, 0.075)
            y = (row - 1) * 0.28 + rng.uniform(-0.075, 0.075)
            turn = rng.uniform(0, math.tau)
            tint = rng.choice(LEAVES)
            for k in range(4):
                # Blades growing from one crown fan out together before the outer pair bows.
                a = turn + (k - 1.5) * 0.89 + rng.uniform(-0.27, 0.27)
                if tall:
                    h, reach, w = (
                        rng.uniform(0.38, 0.72),
                        rng.uniform(0.13, 0.25),
                        rng.uniform(0.033, 0.067),
                    )
                else:
                    h, reach, w = (
                        rng.uniform(0.17, 0.37),
                        rng.uniform(0.105, 0.225),
                        rng.uniform(0.034, 0.064),
                    )
                blade(p, x, y, a, reach * (1.3 if k in (0, 3) else 0.77), h, w, tint, False)
    if kind == "clover":
        for _ in range(5):
            clover(
                p,
                rng.uniform(-0.32, 0.32),
                rng.uniform(-0.32, 0.32),
                rng.uniform(0, 6.28),
                rng.uniform(0.095, 0.14),
            )
    if tall:
        for x, y, h, a in [
            (-0.25, 0.04, 0.82, 1.3),
            (0.22, 0.16, 0.76, 0.2),
            (0.04, -0.23, 0.9, -1.2),
        ]:
            dx, dy = math.cos(a), math.sin(a)
            neck = (x + dx * 0.06, y + dy * 0.06, h * 0.75)
            head = (x + dx * 0.16, y + dy * 0.16, h)
            p.limb((x, y, 0.015), neck, 0.015, 0.010, "869954", 5)
            p.limb(neck, head, 0.011, 0.006, "c7b66b", 5)
            for i in range(5):
                t = i / 5
                q = tuple(u + (v - u) * t for u, v in zip(neck, head))
                side = (-1) ** i
                tip = (
                    q[0] + dx * 0.074 + side * dy * 0.047,
                    q[1] + dy * 0.074 - side * dx * 0.047,
                    q[2] + 0.066,
                )
                p.limb(q, tip, 0.030, 0.004, "ecd18a" if i % 2 else "c3ad63", 5)
    p.finish()


def stubble(group, region, seed):
    """Short blades lie in glTF +Z, the direction the sheep last grazed."""
    rng = random.Random(seed)
    palettes = {
        "village": [("527b50", "80a05c", "becc85"), ("47724c", "6d9155", "c4c883")],
        "alm": [("506f64", "829780", "bdc1a0"), ("60745f", "9da480", "cdc298")],
        "coast": [("507a71", "7d9d8b", "b6c4a0"), ("577e72", "88a28b", "c5c6a0")],
    }
    width = {"village": 0.024, "alm": 0.018, "coast": 0.031}[region]
    p = Part(group, f"{region.title()} stubble and cut stems")
    for row in range(3):
        for col in range(3):
            x = (col - 1) * 0.28 + rng.uniform(-0.078, 0.078)
            y = (row - 1) * 0.28 + rng.uniform(-0.078, 0.078)
            for _ in range(3):
                a = -math.pi / 2 + rng.uniform(-0.78, 0.78)
                blade(
                    p,
                    x,
                    y,
                    a,
                    rng.uniform(0.09, 0.205),
                    rng.uniform(0.045, 0.10),
                    width * rng.uniform(0.75, 1.25),
                    rng.choice(palettes[region]),
                    True,
                )
    if region == "village":
        clover(p, -0.07, 0.13, 1.3, 0.080, 0.018)
        clover(p, 0.27, -0.23, -0.4, 0.067, 0.012)
    elif region == "alm":
        for x, y, a in [(-0.22, 0.12, -1.2), (0.08, -0.23, -1.8), (0.29, 0.20, -1.1)]:
            blade(p, x, y, a, 0.18, 0.033, 0.014, ("948b64", "bbaa75", "d3c18c"), True)
    else:
        # A few broken, fleshy leaves of the salt meadow lie below the cut tips.
        for x, y in [(-0.20, 0.18), (0.18, -0.13)]:
            for side in (-1, 1):
                start = len(p.vertices)
                p.vertices.extend(
                    [
                        (x, y, 0.015),
                        (x + side * 0.069, y - 0.007, 0.029),
                        (x + side * 0.096, y - 0.086, 0.024),
                        (x + side * 0.028, y - 0.075, 0.027),
                        (x + side * 0.042, y - 0.041, 0.044),
                    ]
                )
                p.face(tuple(start + i for i in (0, 1, 2, 4)), "8aa896")
                p.face(tuple(start + i for i in (0, 4, 2, 3)), "aac1a0")
    p.finish()


def undergrowth(group, mown=False):
    # A feathered wash remains fixed to the soil while the fescue above it sways.
    p = Part(group, "Feathered edge of a grazed lane" if mown else "Soft ground cover around grass roots")
    count = 24 if mown else 18
    p.vertices.append((0, 0, 0))
    radii = (
        [(0.27, 1.0), (0.40, 0.95), (0.48, 0.56), (0.58, 0.0)]
        if mown
        else [(0.24, 0.80), (0.43, 0.64), (0.59, 0.24), (0.69, 0.0)]
    )
    for j, (radius, _) in enumerate(radii):
        for i in range(count):
            angle = math.tau * i / count
            wobble = 1 + 0.077 * math.cos(3 * angle + 0.72) + 0.051 * math.sin(5 * angle)
            x, y = math.cos(angle), math.sin(angle)
            if mown:
                # Rounded shoulders overlap the neighbouring cut. The tips of the sweep taper away.
                x = math.copysign(abs(x) ** 0.66, x) * (1 + y * 0.045)
                y = math.copysign(abs(y) ** 0.66, y)
                wobble = 1 + 0.035 * math.sin(5 * angle - 0.3)
            p.vertices.append((x * radius * wobble, y * radius * wobble, 0))
            b = 1 + j * count + i
            n = 1 + j * count + (i + 1) % count
            p.face((b - count, b, n, n - count) if j else (0, b, n), "fffbe9" if mown else "709350")
    obj = p.finish()
    # glTF includes vertex alpha when a material actually consumes the alpha channel.
    paint = obj.data.materials[0].copy()
    paint.name = "Grazed turf wash" if mown else "Translucent root wash"
    nodes = paint.node_tree.nodes
    vertex = next(n for n in nodes if n.type == "VERTEX_COLOR")
    paint.node_tree.links.new(vertex.outputs["Alpha"], nodes["Principled BSDF"].inputs["Alpha"])
    paint.surface_render_method = "BLENDED"
    obj.data.materials[0] = paint
    layer = obj.data.color_attributes["Paint"]
    for loop in obj.data.loops:
        v = loop.vertex_index
        layer.data[loop.index].color[3] = radii[(v - 1) // count if v else 0][1]
