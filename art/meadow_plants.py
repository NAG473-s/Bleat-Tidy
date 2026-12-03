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
        (0.33, 1, 0.54),
        (0.68, 0.71, 0.87),
        (1, 0.42 if cropped else 0.035, 1),
    ]:
        bend = t * t * reach
        cx, cy = x + dx * bend, y + dy * bend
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


def clover(p, x, y, angle, size):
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
                (x + (dx * t - dy * w) * size, y + (dy * t + dx * w) * size, 0.058 + h * size)
            )
        p.face(tuple(start + k for k in (0, 1, 2, 3, 4, 8)), "84aa6c")
        p.face(tuple(start + k for k in (0, 8, 4, 5, 6, 7)), "b8ca83")


def patch(group, kind, seed):
    rng = random.Random(seed)
    tall, cropped = kind == "oats", kind == "stubble"
    p = Part(
        group,
        {"oats": "Nodding oat heads", "stubble": "Clipped stems and fallen leaves"}.get(
            kind, "Folded fescue and clover"
        ),
    )
    # Jittered roots fill a tile without drawn borders. Allow tips to overlap neighbours.
    for row in range(3):
        for col in range(3):
            x = (col - 1) * 0.28 + rng.uniform(-0.075, 0.075)
            y = (row - 1) * 0.28 + rng.uniform(-0.075, 0.075)
            turn = rng.uniform(0, math.tau)
            for k in range(3 if cropped else 4):
                a = turn + k * 1.65 + rng.uniform(-0.32, 0.32)
                if cropped:
                    h, reach, w = (
                        rng.uniform(0.033, 0.087),
                        rng.uniform(0.035, 0.12),
                        rng.uniform(0.013, 0.029),
                    )
                elif tall:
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
                blade(p, x, y, a, reach, h, w, rng.choice(LEAVES), cropped)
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
        for x, y, h, a in [(-0.25, 0.04, 0.82, 1.3), (0.22, 0.16, 0.76, 0.2), (0.04, -0.23, 0.9, -1.2)]:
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


def undergrowth(group):
    # A feathered wash remains fixed to the soil while the fescue above it sways.
    p = Part(group, "Soft ground cover around grass roots")
    count = 18
    p.vertices.append((0, 0, 0))
    radii = [(0.24, 0.80), (0.43, 0.64), (0.59, 0.24), (0.69, 0.0)]
    for j, (radius, _) in enumerate(radii):
        for i in range(count):
            angle = math.tau * i / count
            wobble = 1 + 0.077 * math.cos(3 * angle + 0.72) + 0.051 * math.sin(5 * angle)
            p.vertices.append((math.cos(angle) * radius * wobble, math.sin(angle) * radius * wobble, 0))
            b = 1 + j * count + i
            n = 1 + j * count + (i + 1) % count
            p.face((b - count, b, n, n - count) if j else (0, b, n), "709350")
    obj = p.finish()
    # glTF includes vertex alpha when a material actually consumes the alpha channel.
    paint = obj.data.materials[0].copy()
    paint.name = "Translucent root wash"
    nodes = paint.node_tree.nodes
    vertex = next(n for n in nodes if n.type == "VERTEX_COLOR")
    paint.node_tree.links.new(vertex.outputs["Alpha"], nodes["Principled BSDF"].inputs["Alpha"])
    paint.surface_render_method = "BLENDED"
    obj.data.materials[0] = paint
    layer = obj.data.color_attributes["Paint"]
    for loop in obj.data.loops:
        v = loop.vertex_index
        layer.data[loop.index].color[3] = radii[(v - 1) // count if v else 0][1]
