"""Write the marker-only placeholder layouts of the coast gardens 11 to 15 to assets/gardens.

Each garden is a list of markers as Blender would export them: named empties with position,
scale and custom properties (see src/layout.rs). The game draws these gardens from plain shapes
until the Blender models are delivered (zeichnen.md, orders 30 to 37). Positions are in metres,
x to the right and z towards the camera, like in the game.

    python art/kueste_markers.py
"""

import json
import math
from pathlib import Path

DEST = Path(__file__).resolve().parents[1] / "assets" / "gardens"
EAST = (0.0, math.sin(math.pi / 4), 0.0, math.cos(math.pi / 4))


def pasture(hx, hz):
    return [("Weide", (0, 0), (hx, hz), {}, None)]


def start(sheep, goat):
    return [("Schaf", sheep, (1, 1), {}, EAST), ("Ziege", goat, (1, 1), {}, EAST)]


def circles(kind, spots, **extras):
    return [(kind, (x, z), (r, r), dict(extras), None) for x, z, r in spots]


def rects(kind, spots, **extras):
    return [(kind, (x, z), (hx, hz), dict(extras), None) for x, z, hx, hz in spots]


def seaweed(spots):
    return [
        ("Seetang", (x, z), (r, r), {"reichweite": round(r + 0.45, 2), "kauzeit": 1.0}, None)
        for x, z, r in spots
    ]


def gulls(spots):
    return [
        ("Moewe", (x, z), (r, r), {"besetzt": True} if taken else {}, None)
        for x, z, r, taken in spots
    ]


def tide(period=16.0, high=7.0):
    return [("Gezeiten", (0, 0), (1, 1), {"takt": period, "flut": high}, None)]


GARDENS = {
    "strand": [
        *pasture(14, 8),
        *start((-10, -2), (-10, 2)),
        *circles("Blumen", [(-7, -6, 1.2), (1, -6.2, 1.2), (8.5, -5.8, 1.3)]),
        *seaweed([(-11, 5.6, 0.9), (-4, 5.2, 1.0), (3.5, 5.0, 1.1), (10, 5.4, 0.9)]),
        # Driftwood and a beach chair.
        *rects("Block", [(5.5, 0.5, 1.4, 0.3), (-2.5, -1.5, 0.3, 1.2), (11, -2.5, 0.6, 0.5)]),
        ("Picknick", (9, 2), (1, 1), {}, None),
    ],
    "salzwiese": [
        *pasture(16, 9),
        *start((-12, 0), (-11.5, 3)),
        *tide(),
        # Two creeks across the whole meadow, each in two overlapping pieces.
        *rects(
            "Priel",
            [(-5.5, -5, 0.6, 4.0), (-4.9, 3.5, 0.6, 5.5), (6, -4, 0.6, 5.0), (6.7, 5, 0.6, 4.2)],
        ),
        *circles("Blumen", [(-11, -4.5, 1.2), (0.5, 4.5, 1.1), (11.5, -4.5, 1.2), (12, 5, 1.0)]),
        ("Picknick", (0.5, -4), (1, 1), {}, None),
    ],
    "seedeich": [
        *pasture(16, 9),
        *start((-13, 1), (-12, 4)),
        # The crest of the dike: a track without grass.
        *rects("Kies", [(0, -7.6, 16, 0.5)]),
        *circles("Blumen", [(-8, 5, 1.1), (9, -3, 1.1)]),
        *gulls(
            [
                (-6, -3, 1.6, True),
                (3, 1.5, 1.6, True),
                (10, 4.5, 1.6, True),
                (-12, -2, 1.6, False),
                (0, -4.5, 1.6, False),
                (6, 6, 1.6, False),
                (13, -4.5, 1.6, False),
            ]
        ),
        # Sheep hurdles on the dike.
        *rects("Block", [(-2, 4, 2.5, 0.1), (5, -1.5, 0.1, 1.8)]),
        ("Picknick", (12.5, 6), (1, 1), {}, None),
    ],
    "koog": [
        *pasture(17, 10),
        *start((-14, 2), (-13, 5)),
        *rects("Koog", [(5, 0, 7, 6)]),
        ("Siel", (-6, -8.5), (1, 1), {}, None),
        # The sluice keeper's shed.
        *rects("Block", [(-8.5, -8.5, 1.2, 0.9)]),
        *seaweed([(3, -1, 1.0), (8, 3, 1.0), (-12, 7, 0.9)]),
        *circles("Blumen", [(-10, -5, 1.2), (13.5, -7.5, 1.0)]),
        ("Picknick", (-6, 6), (1, 1), {}, None),
    ],
    "hallig": [
        *pasture(20, 12),
        *start((-17, -2), (-15, 3)),
        *tide(),
        # The house on its mound in the middle.
        *rects("Block", [(0, 0, 2.5, 2.0)]),
        *rects("Priel", [(-8.3, -6, 0.6, 6.3), (-7.7, 6, 0.6, 6.3), (11, 7.5, 9.2, 0.6)]),
        *rects("Koog", [(12, -6, 6, 4.5)]),
        ("Siel", (2, -10), (1, 1), {}, None),
        *gulls(
            [
                (-14, -6, 1.6, True),
                (-2, 6, 1.6, True),
                (12, 10.3, 1.6, True),
                (8, 3, 1.6, False),
                (-3, -7, 1.6, False),
                (-15, 8, 1.6, False),
            ]
        ),
        *seaweed([(-12, 1, 1.0), (6, 10, 1.0), (13, -4, 1.0)]),
        *circles("Blumen", [(-17, -9.5, 1.2), (17, 10.3, 1.0)]),
        ("Picknick", (-4, 9), (1, 1), {}, None),
    ],
}


def node(index, kind, pos, scale, extras, rotation):
    item = {
        "name": f"{kind}.{index:03}",
        "translation": [pos[0], 0.0, pos[1]],
        "scale": [scale[0], 1.0, scale[1]],
    }
    if rotation:
        item["rotation"] = [round(v, 4) for v in rotation]
    if extras:
        item["extras"] = extras
    return item


def main():
    DEST.mkdir(parents=True, exist_ok=True)
    for name, markers in GARDENS.items():
        nodes = [node(i, *marker) for i, marker in enumerate(markers)]
        doc = {
            "asset": {"version": "2.0", "generator": "Bleat & Tidy kueste_markers.py"},
            "scene": 0,
            "scenes": [{"name": name, "nodes": list(range(len(nodes)))}],
            "nodes": nodes,
        }
        path = DEST / f"{name}.gltf"
        path.write_text(json.dumps(doc, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        print(f"{path.name}: {len(nodes)} markers")


if __name__ == "__main__":
    main()
