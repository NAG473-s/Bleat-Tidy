"""Write the marker-only placeholder layouts of the winter gardens 16 to 20 to assets/gardens.

Like art/kueste_markers.py: each garden is a list of markers as Blender would export them (see
src/layout.rs). The game draws these gardens from plain shapes until the Blender models are
delivered (zeichnen.md, orders 38 to 44). Positions are in metres, x to the right and z towards
the camera, like in the game.

    python art/winter_markers.py
"""

import json

from kueste_markers import DEST, circles, node, pasture, rects, start


def snowfall(period):
    return [("Schneefall", (0, 0), (1, 1), {"takt": period}, None)]


def firs(spots):
    return circles("Baum", [(x, z, 0.6) for x, z in spots])


GARDENS = {
    "winterweide": [
        *pasture(14, 8),
        *start((-12, -1), (-11.5, 2)),
        # Everything but a strip on the left lies under snow.
        *rects("Schnee", [(2, 0, 11.6, 7.9)]),
        *circles("Blumen", [(-3, -5, 1.1), (6, 4.5, 1.2)]),
        *firs([(-12.6, -6.6), (12.4, 6.6), (11.9, -6.4)]),
        # A hay rack.
        *rects("Block", [(9, -1, 1.2, 0.5)]),
        ("Picknick", (-11.5, 5.5), (1, 1), {}, None),
    ],
    "dorfteich": [
        *pasture(15, 9),
        *start((-13, 0), (-12, 3)),
        *rects("Eis", [(2, 0, 6, 4)]),
        *rects("Schnee", [(-8.2, 0, 3.6, 8.8), (11.6, 0, 3.2, 8.8), (2, -6.6, 6, 2.2)]),
        # Stones in the ice stop a slide.
        *circles("Baum", [(0.5, -1.2, 0.42), (4.5, 1.8, 0.4)]),
        # Christmas roses right where a slide to the east ends.
        *circles("Blumen", [(9.4, 0.4, 1.1), (-3.5, 7, 1.0)]),
        *firs([(-13.6, -7.6), (13.6, 7.6)]),
        ("Picknick", (-12, -6), (1, 1), {}, None),
    ],
    "tannenhof": [
        *pasture(16, 9),
        *start((-14, 0), (-13.5, 3)),
        *snowfall(24.0),
        *rects("Schnee", [(1.6, 0, 14.2, 8.9)]),
        *firs([(-6, -4), (-1, 4), (5, -3), (10, 3), (13, -6), (-10, 6)]),
        *circles("Blumen", [(2, -7, 1.0), (9, 7, 1.0)]),
        ("Picknick", (-13.5, -6), (1, 1), {}, None),
    ],
    "rodelhang": [
        *pasture(17, 10),
        *start((-14, 0), (-13, 3)),
        # Two snow walls with a passage each, plugged by a snowball.
        *rects(
            "Block",
            [(-4, -6, 0.12, 4.0), (-4, 4.75, 0.12, 5.25), (6, -4.75, 0.12, 5.25), (6, 6, 0.12, 4.0)],
        ),
        *circles("Schneekugel", [(-4, -1.25, 0.55), (6, 1.25, 0.55)]),
        # The sled run crosses the middle part.
        *rects("Eis", [(0.2, 5.5, 3.4, 1.2)]),
        *rects("Schnee", [(1, 0, 4.8, 9.9), (11.5, 0, 5.3, 9.9)]),
        *circles("Blumen", [(-10, -6, 1.1), (12, 6, 1.0)]),
        *firs([(-15.5, -8.5), (15.5, 8.5), (15.4, -8.4)]),
        ("Picknick", (-13, 7), (1, 1), {}, None),
    ],
    "winterhof": [
        *pasture(20, 12),
        *start((-17, 1), (-16, 4)),
        *snowfall(36.0),
        # A fence across the yard with a snowball in its passage.
        *rects("Block", [(-9, -5, 11, 0.12), (11.8, -5, 8.2, 0.12)]),
        *circles("Schneekugel", [(2.8, -5, 0.55)]),
        # The stable.
        *rects("Block", [(15, -0.5, 2.5, 2.0)]),
        *rects("Eis", [(7, 5, 5, 3.5)]),
        # Snow behind the fence and on the east half of the yard.
        *rects("Schnee", [(-4.5, -8.6, 15.4, 3.3), (10.5, 3.6, 9.4, 8.3)]),
        *firs([(-12, 3), (-4, 7), (0, -9), (12, -9), (15.5, 9.5), (-15, -8)]),
        *circles("Blumen", [(-6, -9, 1.1), (1, 9.5, 1.1)]),
        ("Picknick", (-16, 9), (1, 1), {}, None),
    ],
}


def main():
    DEST.mkdir(parents=True, exist_ok=True)
    for name, markers in GARDENS.items():
        nodes = [node(i, *marker) for i, marker in enumerate(markers)]
        doc = {
            "asset": {"version": "2.0", "generator": "Bleat & Tidy winter_markers.py"},
            "scene": 0,
            "scenes": [{"name": name, "nodes": list(range(len(nodes)))}],
            "nodes": nodes,
        }
        path = DEST / f"{name}.gltf"
        path.write_text(json.dumps(doc, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        print(f"{path.name}: {len(nodes)} markers")


if __name__ == "__main__":
    main()
