"""Vertex-painted browse plants and the three edible layers used by the goat."""

import math
from contextlib import contextmanager

from mathutils import Vector
from mesh_parts import Part


class BrowsedPlant(Part):
    """Fold each edible section into its own attachment; unmarked geometry stays rooted."""

    def __init__(self, group, name):
        super().__init__(group, name)
        self.sections = {"Tips": [], "Shoots": [], "Stems": []}

    @contextmanager
    def bite(self, layer, attachment):
        first = len(self.vertices)
        yield
        self.sections[layer].append(
            (range(first, len(self.vertices)), tuple(attachment))
        )

    def finish(self):
        obj = super().finish()
        obj.shape_key_add(name="Basis")
        for name, sections in self.sections.items():
            shape = obj.shape_key_add(name=name)
            for vertices, attachment in sections:
                for i in vertices:
                    shape.data[i].co = attachment
        return obj


SMOOTH = [(0.24, 0.67), (0.53, 1), (0.78, 0.69)]
LOBED = [
    (0.18, 0.39),
    (0.32, 1.0),
    (0.39, 0.43),
    (0.55, 0.93),
    (0.63, 0.36),
    (0.79, 0.68),
    (0.85, 0.24),
]
TOOTHED = [
    (0.14, 0.52),
    (0.27, 0.86),
    (0.31, 0.74),
    (0.45, 1),
    (0.49, 0.86),
    (0.64, 0.89),
    (0.68, 0.70),
    (0.79, 0.66),
    (0.82, 0.44),
]


def radial(radius, angle, z):
    return Vector((radius * math.cos(angle), radius * math.sin(angle), z))


def leaf(p, start, angle, reach, width, rise, dark, light, profile=SMOOTH):
    """Fold a leaf along its midrib. Saw teeth lie in the leaf silhouette."""
    x, y, z = start
    dx, dy = math.cos(angle), math.sin(angle)
    tip = len(p.vertices)
    p.vertices.append((x, y, z))
    last = None
    for t, w in profile:
        cx, cy = x + dx * reach * t, y + dy * reach * t
        h = z + rise * t + math.sin(math.pi * t) * width * 0.52
        idx = len(p.vertices)
        p.vertices.extend(
            [
                (cx + dy * width * w, cy - dx * width * w, h),
                (cx, cy, h + width * w * 0.36),
                (cx - dy * width * w, cy + dx * width * w, h),
            ]
        )
        if last is None:
            p.face((tip, idx, idx + 1), dark)
            p.face((tip, idx + 1, idx + 2), light)
        else:
            p.face((last, idx, idx + 1, last + 1), dark)
            p.face((last + 1, idx + 1, idx + 2, last + 2), light)
        last = idx
    end = len(p.vertices)
    p.vertices.append((x + dx * reach, y + dy * reach, z + rise))
    p.face((last, end, last + 1), dark)
    p.face((last + 1, end, last + 2), light)


def berry(p, top, ripe, turn):
    # A blackberry is a cluster of small drupelets, round at the shoulder, narrow at the tip.
    colours = ("49334f", "614663", "7c5d76") if ripe else ("954953", "b45b63", "cc7773")
    x, y, z = top
    p.egg((x, y, z - 0.079), (0.068, 0.068, 0.10), colours[0], 8, 4)
    for row, (ring, count, h, bead) in enumerate(
        [(0.063, 7, 0.035, 0.045), (0.073, 8, 0.090, 0.043), (0.042, 5, 0.144, 0.039)]
    ):
        for j in range(count):
            angle = math.tau * j / count + turn + 0.47 * row
            pos = (x + ring * math.cos(angle), y + ring * math.sin(angle), z - h)
            p.egg(pos, (bead, bead, bead * 0.94), colours[(j + row) % 3], 6, 3, angle)
    for j in range(4):
        leaf(p, top, turn + j * math.pi / 2, 0.088, 0.021, -0.024, "557244", "809558")


def blackberry(group):
    p = BrowsedPlant(group, "Blackberry | arching thorn canes and fruiting laterals")
    palettes = [("476d4d", "819f5e"), ("577e4f", "9daf6d"), ("477756", "83a46b")]
    # Fallen leaves and a length of old cane stay low on the soil after the hedge is clear.
    p.limb((-0.19, 0.02, 0.018), (-0.042, -0.035, 0.025), 0.018, 0.015, "806047", 6)
    p.limb((-0.042, -0.035, 0.025), (0.10, -0.056, 0.012), 0.015, 0.008, "987553", 6)
    leaf(
        p, (-0.11, 0.032, 0.012), 2.71, 0.138, 0.051, 0.004, "798151", "a49866", TOOTHED
    )
    leaf(
        p, (0.096, 0.003, 0.011), 0.54, 0.104, 0.044, 0.007, "7f7454", "ae9068", TOOTHED
    )
    bases = [(-0.098, 0.038, 0.012), (0.086, -0.043, 0.011), (-0.030, 0.084, 0.009)]
    for i, height in enumerate((0.82, 0.63, 0.91, 0.70, 0.78, 0.93, 0.66)):
        a = i * math.tau / 7 + 0.21
        reach = 0.55 + 0.045 * (i % 3)
        root = Vector(bases[i % len(bases)])
        heel = root + radial(0.081 + 0.020 * (i % 4), a - 0.23, 0.032 + 0.015 * (i % 3))
        elbow = radial(reach * 0.38, a - 0.28, height * 0.64)
        arch = radial(reach * 0.73, a + 0.07, height)
        tip = radial(reach, a + 0.18, height - 0.145)
        bark = ("855744", "925e52", "795547")[i % 3]
        if i in (0, 4, 5):
            p.limb(root, heel, 0.031, 0.023, bark)
            p.egg(heel, (0.021, 0.021, 0.009), "c9a677", 7, 3)
        else:
            with p.bite("Stems", root):
                p.limb(root, heel, 0.033, 0.025, bark)
        with p.bite("Stems", heel):
            p.limb(heel, elbow, 0.036, 0.027, bark)
            p.limb(elbow, arch, 0.029, 0.018, bark)
            for t in (0.26, 0.68):
                joint = heel.lerp(elbow, t)
                p.limb(
                    joint,
                    joint + radial(0.061, a + 1.1, -0.028),
                    0.019,
                    0.002,
                    "b67e64",
                    4,
                )
        with p.bite("Shoots", arch):
            p.limb(arch, tip, 0.019, 0.012, "8c6550")
        for j, joint in enumerate(
            [heel.lerp(elbow, 0.64), elbow, elbow.lerp(arch, 0.7), arch]
        ):
            turn = a + (1.05 if j % 2 else -0.88)
            spread = (0.29, 0.265, 0.245, 0.215)[j]
            base = joint + radial(0.076, turn, 0.036)
            with p.bite("Shoots" if j < 2 else "Tips", joint):
                p.limb(joint, base, 0.012, 0.008, "7b804f", 5)
                sides = (-1.6, -0.83, 0, 0.83, 1.6) if j == 1 else (-0.93, 0, 0.93)
                for k, side in enumerate(sides):
                    size = spread * (1 - 0.24 * abs(side))
                    dark, light = palettes[(i + j + k) % len(palettes)]
                    leaf(
                        p,
                        base,
                        turn + side,
                        size,
                        size * 0.37,
                        0.034 - 0.025 * j,
                        dark,
                        light,
                        TOOTHED,
                    )
        with p.bite("Tips", tip):
            berry(p, tip, i % 4 != 2, a)
    return p.finish()


def frond(p, start, end, width, curl, palette):
    """Undulating bladderwrack ribbon, with a raised ochre midrib and rolled edges."""
    direction = end - start
    side = Vector((-direction.y, direction.x, 0)).normalized()
    previous = None
    for t, spread in [(0, 0.30), (0.25, 0.76), (0.56, 1), (0.83, 0.88), (1, 0.44)]:
        wave = math.sin(math.pi * t)
        centre = start.lerp(end, t) + side * (wave * curl)
        centre.z += wave * 0.013
        w = width * spread
        row = len(p.vertices)
        for across, lift in [
            (1, 0.004 + wave * 0.009),
            (0.12, 0.009),
            (-0.10, 0.007),
            (-1, 0.003 - wave * 0.007),
        ]:
            p.vertices.append(
                tuple(centre + side * (across * w) + Vector((0, 0, lift)))
            )
        if previous is not None:
            for n, colour in enumerate(palette):
                p.face((previous + n, previous + n + 1, row + n + 1, row + n), colour)
        previous = row


def browse_clippings(group):
    # Keep one mesh per species. The Mesh0..3 handles in Bevy follow these numbered names.
    group["game_parts"] = True
    p = Part(group, "01 Blackberry")
    berry(p, (0, 0, 0.076), True, 0.31)
    p.finish()

    p = Part(group, "02 Pine needle pair")
    p.limb((0, -0.048, -0.033), (0, 0, 0), 0.014, 0.018, "9e7957", 5)
    for angle, rise in ((0.75, 0.047), (1.72, 0.071)):
        leaf(p, (0, 0, 0), angle, 0.205, 0.018, rise, "497c58", "849a64")
    p.finish()

    p = Part(group, "03 Thistledown")
    p.egg((0, 0, -0.065), (0.019, 0.021, 0.038), "92745b", 6, 3)
    p.limb((0, 0, -0.052), (0, 0, 0.012), 0.008, 0.006, "d2bb8b", 5)
    for j in range(10):
        a = j * math.tau / 10
        end = radial(0.096 + 0.016 * (j % 2), a, 0.067 + 0.012 * (j % 3))
        p.limb((0, 0, 0.012), end, 0.011, 0.003, "f0e2b9" if j % 3 else "dccba5", 4)
    p.finish()

    p = Part(group, "04 Wrack fork")
    fork = Vector((0, 0, 0))
    paint = ("75653f", "c4a668", "948151")
    frond(p, Vector((-0.095, 0, 0)), fork, 0.031, 0.015, paint)
    for side in (-1, 1):
        frond(p, fork, Vector((0.105, side * 0.063, 0.025)), 0.026, 0.009 * side, paint)
    p.finish()

    p = Part(group, "05 Dandelion stem")
    p.limb((-.047, 0, -.025), (.056, .013, .043), .012, .008, "afbb73", 6)
    leaf(p, (0, 0, 0), 1.5, .079, .02, .021, "7b9b65", "98af70", LOBED)
    p.finish()
    p = Part(group, "06 Rose thorn cutting")
    p.limb((-.065, 0, -.023), (.069, .015, .032), .014, .009, "a76d56", 6)
    p.limb((-.013, .004, .003), (.002, -.017, .045), .012, .001, "d88c70", 5)
    leaf(p, (.011, 0, .009), .7, .07, .021, .023, "648a61", "87a16a", TOOTHED)
    p.finish()
