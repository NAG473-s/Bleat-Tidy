"""Frame the five winter map stops from the same GLBs used on their pastures."""

import math
import random
import sys
from pathlib import Path

import bpy

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
from render_alm import Stage, import_model, light, markers, photograph
from winter_landscape import GARDENS

# Aim at the feature a player can use to recognise each stop at medallion size.
CARDS = [
    ((9, -0.85, 0.85), (3, -9, 4.7), 6.5),
    ((-0.45, -2.16, 0.33), (2.8, -10, 6.1), 8.35),
    ((5, -3, 1.21), (4, -11, 5.6), 7.6),
    ((-2.69, 5.55, 0.37), (3.1, -9, 5.3), 7.15),
    ((15, 0.05, 1.39), (3, -11, 5.8), 8.3),
]


def dress(key, number):
    stage = Stage()
    points = markers(import_model(key))
    stage.place("winter_kulisse", 0, 0)
    rng = random.Random(42500 + number)
    _, _, w, d, _ = points["Weide"][0]
    trees = points["Baum"]

    def inside(x, z, group):
        return any(abs(x - cx) < rx and abs(z - cz) < rz for cx, cz, rx, rz, _ in points.get(group, []))

    def near(x, z, group, extra=0):
        return any(math.hypot(x - cx, z - cz) < r + extra for cx, cz, r, _, _ in points.get(group, []))

    cols, rows = int(2 * w / 0.87), int(2 * d / 0.87)
    powder = {}
    for j in range(rows):
        for i in range(cols):
            x, z = (i - (cols - 1) / 2) * 0.87, (j - (rows - 1) / 2) * 0.87
            if inside(x, z, "Block") or inside(x, z, "Eis") or near(x, z, "Baum"):
                continue
            if near(x, z, "Blumen"):
                name = (
                    "christmas_rose"
                    if number <= 17
                    else rng.choice(["christmas_rose", "winter_heath", "snowdrop"])
                )
            elif (
                inside(x, z, "Schnee")
                and not near(x, z, "Schneekugel", 0.30)
                and not (
                    points.get("Schneefall") and any(math.hypot(x - cx, z - cz) < 2 for cx, cz, *_ in trees)
                )
            ):
                powder[i, j] = (x, z)
                continue
            else:
                name = "winter_grass"
            stage.place(name, x, z, rng.uniform(0.96, 1.12), rng.uniform(0, math.tau), 0.035)
    # Share evaluated meshes for equal borders, as the game shares the original shapes.
    caps = import_model("snow_cap")
    crowns = [o for o in caps if o.type == "MESH"]
    for (i, j), (x, z) in powder.items():
        edges = [(i + di, j + dj) not in powder for di, dj in [(1, 0), (-1, 0), (0, 1), (0, -1)]]
        variant = (i + 2 * j) % 3
        name = "Snow {} {}".format(variant, sum(int(e) << side for side, e in enumerate(edges)))
        if name not in stage.meshes:
            crown = crowns[variant]
            for k, edge in zip(crown.data.shape_keys.key_blocks[1:], edges):
                k.value = float(edge)
            graph = bpy.context.evaluated_depsgraph_get()
            graph.update()
            stage.meshes[name] = bpy.data.meshes.new_from_object(crown.evaluated_get(graph))
        stage.place(name, x, z)
    for o in caps:
        bpy.data.objects.remove(o, do_unlink=True)
    for x, z, *_ in points.get("Schneekugel", []):
        stage.place("snowball", x, z, h=0.55)
    # A resting animal lends each photograph scale without obscuring the landmark.
    name, x, z, a = [
        ("sheep", 7.70, -0.06, -0.55),
        ("goat", -0.96, -2.0, 0.48),
        ("goat", 4.08, -1.69, 0.55),
        ("sheep", -1.57, 5.49, -0.85),
        ("goat", 13.59, 2.1, 0.68),
    ][number - 16]
    stage.place(name, x, z, angle=a, h=0.12)


def main():
    for i, key in enumerate(GARDENS):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        dress(key, i + 16)
        light(*CARDS[i], (520, 200))
        photograph(ART.parent / "assets/ui" / f"garden{i + 16}.png")


if __name__ == "__main__":
    main()
