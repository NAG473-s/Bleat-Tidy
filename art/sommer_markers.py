"""Write the marker-only placeholder layouts of the summer gardens 26 to 30 to assets/gardens.

Like art/kueste_markers.py: each garden is a list of markers as Blender would export them (see
src/layout.rs). The game draws these gardens from plain shapes until the Blender models are
delivered (zeichnen.md, orders 54 to 63). Positions are in metres, x to the right and z towards
the camera, like in the game.

    python art/sommer_markers.py
"""

import json
import math

from kueste_markers import DEST, circles, node, pasture, rects, start

S = math.sin(math.pi / 4)
# Facings for markers whose rotation counts: the gates look out of their rooms.
FACING = {
    "+x": (0.0, S, 0.0, S),
    "-x": (0.0, -S, 0.0, S),
    "+z": None,
    "-z": (0.0, 1.0, 0.0, 0.0),
}


def cherry_trees(spots, count=6, throw=2.4):
    return [
        ("Kirschbaum", (x, z), (0.6, 0.6), {"kirschen": count, "wurf": throw}, None)
        for x, z in spots
    ]


def roses(spots):
    return [("Rosen", (x, z), (r, r), {"dornen": seam}, None) for x, z, r, seam in spots]


def gate(x, z, hx, hz, facing, plates):
    # The box is in the marker's own axes: a gate turned to face along x has it swapped.
    size = (hz, hx) if facing in ("+x", "-x") else (hx, hz)
    return [("Pforte", (x, z), size, {}, FACING[facing])] + [
        ("Platte", (px, pz), (0.6, 0.6), {}, None) for px, pz in plates
    ]


def seesaw(x, z, hx, hz, reach=2.4):
    return [("Wippe", (x, z), (hx, hz), {"weite": reach}, None)]


def thistles(spots):
    return circles("Distel", [(x, z, 0.6) for x, z in spots])


GARDENS = {
    "kirschgarten": [
        *pasture(14, 8),
        *start((-12, -6), (-12.5, -4.5)),
        # A low wall splits the garden; brambles plug its gap.
        # Walls and hedges reach half a metre past the fence, so nobody walks round their ends.
        *rects("Mauer", [(2, 0, 0.25, 8.5)]),
        *rects("Luecke", [(2, 0, 0.3, 0.8)]),
        *circles("Brombeere", [(2, 0, 0.8)]),
        # The last tree stands in the tall grass: its luck is best saved for there.
        *cherry_trees([(-10, 3.5), (-4, -3.5), (-3, 4.5), (7, 4), (10, -4)]),
        *rects("HohesGras", [(9, -3, 4, 3.5)]),
        *circles("Blumen", [(-7.5, -5, 1.3), (6, 1, 1.2)]),
        ("Picknick", (-11, 6), (1, 1), {}, None),
    ],
    "rosengarten": [
        *pasture(15, 9),
        *start((-13.5, 0), (-13.5, 1.5)),
        # A parterre of six roses, and one in each corner.
        *roses(
            [
                (-5, -2.5, 1.0, 1.1),
                (0, -2.5, 1.0, 1.1),
                (5, -2.5, 1.0, 1.1),
                (-5, 2.5, 1.0, 1.1),
                (0, 2.5, 1.0, 1.1),
                (5, 2.5, 1.0, 1.1),
                (-11, -5.5, 1.0, 1.0),
                (11, -5.5, 1.0, 1.0),
                (-11, 5.5, 1.0, 1.0),
                (11, 5.5, 1.0, 1.0),
            ]
        ),
        *cherry_trees([(0, -7)]),
        *thistles([(-8, 0), (8, 0), (0, 7)]),
        *circles("Blumen", [(-6, 7.3, 1.0), (6, 7.3, 1.0)]),
        ("Picknick", (13.5, 0), (1, 1), {}, None),
    ],
    "heckenzimmer": [
        *pasture(16, 9),
        *start((-14, 4), (-14, 5.5)),
        # Three hedge rooms along the north fence: the south hedge with three openings.
        *rects(
            "Block",
            [
                (-13.985, -2, 2.515, 0.25),
                (-5.335, -2, 4.535, 0.25),
                (5.335, -2, 4.535, 0.25),
                (13.985, -2, 2.515, 0.25),
                (-5.33, -5.875, 0.25, 3.625),
                (5.33, -5.875, 0.25, 3.625),
            ],
        ),
        *gate(-10.67, -2, 0.8, 0.25, "+z", [(-8.0, 1.2)]),
        *gate(0, -2, 0.8, 0.25, "+z", [(2.6, 1.2), (3.0, -3.8)]),
        *gate(10.67, -2, 0.8, 0.25, "+z", [(13.0, 2.6), (8.2, -4.2)]),
        # Two pushes towards the camera put the bale on plate E: room E stays open for good.
        *circles("Heuballen", [(13.0, 0.86, 0.6)]),
        # Room W: tall grass, the sheep needs in.
        *rects("HohesGras", [(-10.67, -5.6, 4.6, 3.2)]),
        # Room M: roses and thistles, the goat needs in.
        *roses([(-2.5, -6, 0.9, 0.9), (2.5, -6, 0.9, 0.9)]),
        *thistles([(0, -8.2), (0, -4)]),
        # Room E: open lawn and a bed.
        *circles("Blumen", [(12.5, -6.5, 1.0)]),
        # The south.
        *roses([(-5, 6, 1.0, 0.9), (5, 6, 1.0, 0.9)]),
        *cherry_trees([(-9.5, 5), (9.5, 5)]),
        *circles("Blumen", [(0, 7, 1.0), (-13, 7.5, 1.0)]),
        ("Picknick", (14, 7.5), (1, 1), {}, None),
    ],
    "spielplatz": [
        *pasture(17, 10),
        *start((-14, -1), (-13, -2.5)),
        # Two box hedges split the playground into three parts.
        *rects("Mauer", [(-6, 0, 0.25, 10.5), (6, -4.25, 0.25, 6.25)]),
        # North of the east box hedge a tall hedge with a gate closes the east part.
        *rects("Block", [(6, 3.6, 0.25, 1.6), (6, 8.65, 0.25, 1.85)]),
        *gate(6, 6, 0.25, 0.8, "-x", [(2.8, 8.2), (9.2, 3.8)]),
        *seesaw(-6, 3, 1.8, 0.25),
        *seesaw(6, -5, 1.8, 0.25),
        # West.
        *cherry_trees([(-12, -5)]),
        *circles("Blumen", [(-11, 7, 1.2)]),
        # Middle.
        *roses([(0, -7.5, 0.9, 0.9), (-1, 7, 0.9, 0.9)]),
        *thistles([(2, 0), (-3, -3)]),
        # East.
        *rects("HohesGras", [(12, 1, 4, 3)]),
        *cherry_trees([(14, -6)]),
        *roses([(12.5, 7.5, 0.9, 0.9)]),
        *thistles([(15, 4)]),
        ("Picknick", (-15, 8.5), (1, 1), {}, None),
    ],
    "seegut": [
        *pasture(20, 12),
        *start((-17, -7.2), (-15.5, -8.0)),
        # A long box hedge with a seesaw keeps the shore apart from the meadow.
        *rects("Mauer", [(-8.25, -5, 12.25, 0.25)]),
        *seesaw(-6, -5, 0.25, 1.8),
        # The rose garden behind tall hedges, one gate to the shore and one to the meadow.
        *rects(
            "Block",
            [
                (4, -10.65, 0.25, 1.85),
                (4, -2.975, 0.25, 4.225),
                (8.725, 1, 4.475, 0.25),
                (17.65, 1, 2.85, 0.25),
            ],
        ),
        *gate(4, -8, 0.25, 0.8, "-x", [(0.8, -8.0), (7.0, -10.5)]),
        *gate(14, 1, 0.8, 0.25, "+z", [(16.5, 4.5), (10.5, -1.2)]),
        # Three pushes away from the camera put the bale on the south gate's plate.
        *circles("Heuballen", [(16.5, 7.11, 0.6)]),
        *roses(
            [
                (10, -9.5, 1.0, 0.9),
                (15, -9.5, 1.0, 0.9),
                (12.5, -4.5, 1.0, 0.9),
                (17.5, -4.5, 1.0, 0.9),
                (2, 8, 1.0, 0.9),
            ]
        ),
        *cherry_trees([(7, -5), (-12, -9), (-9, 5)]),
        *circles("Blumen", [(18, -0.8, 1.0), (-17, -10.5, 1.0), (-2.5, -10.6, 1.0)]),
        *circles("Blumen", [(-17, 10.5, 1.0), (9, 9, 1.2)]),
        # The jetty on the lake shore, where the raft casts off.
        *rects("Kies", [(0, -11.2, 1.2, 0.8)]),
        ("Floss", (0, -10.6), (1, 1), {}, None),
        *rects("HohesGras", [(-12, 5, 6, 4)]),
        *thistles([(-2, 10), (7, 5), (12, 10)]),
    ],
}


def main():
    DEST.mkdir(parents=True, exist_ok=True)
    for name, markers in GARDENS.items():
        nodes = [node(i, *marker) for i, marker in enumerate(markers)]
        doc = {
            "asset": {"version": "2.0", "generator": "Bleat & Tidy sommer_markers.py"},
            "scene": 0,
            "scenes": [{"name": name, "nodes": list(range(len(nodes)))}],
            "nodes": nodes,
        }
        path = DEST / f"{name}.gltf"
        path.write_text(json.dumps(doc, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        print(f"{path.name}: {len(nodes)} markers")


if __name__ == "__main__":
    main()
