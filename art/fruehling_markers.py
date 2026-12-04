"""Write the marker-only placeholder layouts of the spring gardens 21 to 25 to assets/gardens.

Like art/kueste_markers.py: each garden is a list of markers as Blender would export them (see
src/layout.rs). The game draws these gardens from plain shapes until the Blender models are
delivered (see zeichnen.md). Positions are in metres, x to the right and z towards the camera,
like in the game.

    python art/fruehling_markers.py
"""

import json

from kueste_markers import DEST, circles, node, pasture, rects, start

DANDELION = {"reichweite": 1.15, "kauzeit": 0.9}


def dandelions(spots):
    return [("Loewenzahn", (x, z), (0.7, 0.7), dict(DANDELION), None) for x, z in spots]


def seeds(spots):
    return [("Saat", (x, z), (0.7, 0.7), dict(DANDELION), None) for x, z in spots]


def seeding(period):
    return [("Samenflug", (0, 0), (1, 1), {"takt": period}, None)]


def lambs(spots):
    return [("Lamm", (x, z), (1, 1), {}, None) for x, z in spots]


def rain(period, shower):
    return [("Regen", (0, 0), (1, 1), {"takt": period, "dauer": shower}, None)]


def pen(x, z, hx, hz, creep):
    return [("Pferch", (x, z), (hx, hz), {}, None), ("Schlupf", creep, (1, 1), {}, None)]


def fruit_trees(spots):
    return circles("Baum", [(x, z, 0.6) for x, z in spots])


GARDENS = {
    "loewenzahnwiese": [
        *pasture(14, 8),
        *start((-12, -1), (-11.5, 2)),
        # Too far apart for the goat to eat them all before the first seeds fly.
        *seeding(12.0),
        *dandelions([(-6, -5), (-3, 4.5), (4, -3), (9, 4), (12, -5.5)]),
        *seeds(
            [
                (-9, -1.5),
                (-1, -6.5),
                (-7, 1.5),
                (1, 1.5),
                (2, 5.8),
                (7, 0),
                (7, -6),
                (12, -1.5),
                (12.3, 6),
                (-2, -1.5),
            ]
        ),
        # Tulip beds.
        *circles("Blumen", [(-9, 5.8, 1.1), (3, -5.5, 1.1)]),
        *fruit_trees([(-1, 3.5), (13, -7), (-12.5, -6.5)]),
        # A bench.
        *rects("Block", [(9.5, 6.8, 1.0, 0.35)]),
        ("Picknick", (-11.5, 5.5), (1, 1), {}, None),
    ],
    "laemmerweide": [
        *pasture(15, 9),
        *start((-13, 0), (-12, 3)),
        *lambs([(-5, -6), (5, 5.5), (12, -4)]),
        # Two hedges, each leaving half the pasture open.
        *rects("Block", [(3, -5, 0.15, 4.0), (-2, 5.5, 0.15, 3.5)]),
        *seeding(12.0),
        *dandelions([(3, 0.5), (8, -6), (-7, 3)]),
        *seeds([(6, 2), (0, -4), (10, 1), (-10, -2), (12, 4)]),
        *circles("Blumen", [(-8, -6, 1.1), (9, 6.5, 1.1)]),
        *fruit_trees([(-13.5, -7.5), (13.5, 7.5), (-6, 6.5)]),
        ("Picknick", (-12, -5.5), (1, 1), {}, None),
    ],
    "aprilgarten": [
        *pasture(16, 9),
        *start((-14, 0), (-13.5, 3)),
        *rain(22.0, 5.0),
        # Two damp hollows, a good third of the garden.
        *rects("Wuchs", [(-5, -4, 5.5, 4.0), (8.5, 3.5, 6.0, 4.5)]),
        *lambs([(-2, 5.5), (10, -6)]),
        # No seeds fly here: the dandelions only stand in the way.
        *dandelions([(-6, -3), (7, 2), (12, 6)]),
        *circles("Blumen", [(-9, 5.5, 1.1), (3, -6, 1.1)]),
        *fruit_trees([(-15, 8), (14.5, -7.5), (0, 1.5)]),
        # The garden shed.
        *rects("Block", [(-13, -7, 1.3, 0.9)]),
        ("Picknick", (-12.5, 5.5), (1, 1), {}, None),
    ],
    "laemmerpferch": [
        *pasture(17, 10),
        *start((-15, 0), (-14, 3)),
        # Two pens at the fence, each with its creep on the open side.
        *pen(-5, -7.3, 3.5, 2.7, (-5, -4.1)),
        *pen(9, 6.9, 4.0, 3.1, (9, 3.3)),
        *lambs([(-12, 5.5), (2, 0), (13, -6)]),
        *seeding(12.0),
        *dandelions([(-9, -1), (6, -3), (15, 7)]),
        *seeds([(-5, 1), (0, -3.2), (10, 0), (3, 3), (-11, -3), (15, -2)]),
        *circles("Blumen", [(-7, 7.5, 1.0), (1, 7.5, 1.0), (15, 2, 1.0)]),
        *fruit_trees([(16, -9), (-16, 9), (4, -8)]),
        ("Picknick", (-14, -6), (1, 1), {}, None),
    ],
    "maiwiese": [
        *pasture(20, 12),
        *start((-17, 1), (-16, 4)),
        *seeding(12.0),
        *rain(26.0, 5.0),
        # The maypole.
        *circles("Baum", [(0, 0, 0.5)]),
        *pen(-11, -9.2, 4.0, 2.8, (-11, -5.9)),
        *pen(13, 8.9, 4.5, 3.1, (13, 5.3)),
        *rects("Wuchs", [(5, -6.5, 6.0, 4.5), (-8, 6, 6.0, 4.5)]),
        *lambs([(-17.5, -9), (3, 8), (17, -8), (10, 1)]),
        *dandelions([(-6, -1), (8, -5), (16, 1), (-16, -3)]),
        *seeds([(-12, 0), (-3, -7), (2, -4), (12, -9), (11, 3), (18, -3), (-9, 4)]),
        # A hedge between the west hollow and the east pen.
        *rects("Block", [(-0.5, 8, 0.15, 4.0)]),
        *circles("Blumen", [(-18, 10.5, 1.0), (0, -10, 1.1), (19, 4, 0.9)]),
        *fruit_trees([(-19, -11), (19, 11)]),
        # The barn.
        *rects("Block", [(18, -10.5, 1.5, 1.0)]),
        ("Picknick", (-15.5, 7), (1, 1), {}, None),
    ],
}


def main():
    DEST.mkdir(parents=True, exist_ok=True)
    for name, markers in GARDENS.items():
        nodes = [node(i, *marker) for i, marker in enumerate(markers)]
        doc = {
            "asset": {"version": "2.0", "generator": "Bleat & Tidy fruehling_markers.py"},
            "scene": 0,
            "scenes": [{"name": name, "nodes": list(range(len(nodes)))}],
            "nodes": nodes,
        }
        path = DEST / f"{name}.gltf"
        path.write_text(json.dumps(doc, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        print(f"{path.name}: {len(nodes)} markers")


if __name__ == "__main__":
    main()
