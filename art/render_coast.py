"""Render the five coastal map medallions from the exported pasture and plant models."""

import math
import random
import sys
from pathlib import Path

import bpy

ART = Path(__file__).resolve().parent
sys.path.insert(0, str(ART))
from coast_landscape import MODELS
from render_alm import Stage, import_model, light, markers, photograph

CARDS = [
    ((10.8, -2.36, 0.74), (4.1, -11, 6.6), 7.8),
    ((-5.7, -8.7, 0.35), (4.2, -11, 6.8), 7.6),
    ((3.0, 1.5, 0.31), (3.0, -10, 5.2), 5.5),
    ((-6.64, -8.4, 0.85), (3.8, -10, 6.4), 8.7),
    ((0, 0, 1.25), (4.5, -12, 7.8), 10.0),
]


def dress(key, number):
    rng = random.Random(2741 + number)
    stage = Stage()
    points = markers(import_model(key))
    stage.place("kueste_kulisse", 0, 0)
    for x, z, r, _, a in points.get("Seetang", []):
        stage.place("seaweed", x, z, r / 0.5, a, 0.02)
    for x, z, _, _, _ in points.get("Siel", []):
        stage.place("sluice_gate", x, z)
    for x, z, r, _, _ in points.get("Blumen", []):
        for j in range(12):
            a = j * 2.39
            d = math.sqrt((j + 0.4) / 12) * r * 0.9
            names = ["marram", "sea_lavender", "sea_aster"]
            name = names[number - 11] if number <= 13 else names[j % 3]
            stage.place(
                name,
                x + d * math.cos(a),
                z + d * math.sin(a),
                rng.uniform(0.86, 1.14),
                a,
                0.045,
            )
    # The first three landing grounds on each coast with gulls are occupied at the start.
    for j, (x, z, _, _, _) in enumerate(points.get("Moewe", [])[:3]):
        for i in range(5):
            a = i * 2.4 + j
            r = 0.45 + 0.3 * (i % 2)
            stage.place(
                "gull", x + r * math.cos(a), z + r * math.sin(a), angle=a + 1.2, h=0.029
            )
    _, _, w, d, _ = points["Weide"][0]
    solids = points.get("Block", []) + points.get("Kies", []) + points.get("Priel", [])
    flowers = points.get("Blumen", [])
    for ix in range(round(2 * w / 0.87)):
        for iz in range(round(2 * d / 0.87)):
            x = -w + (ix + 0.5) * 0.87 + rng.uniform(-0.12, 0.12)
            z = -d + (iz + 0.5) * 0.87 + rng.uniform(-0.12, 0.12)
            if any(
                abs(x - cx) < rx + 0.10 and abs(z - cz) < rz + 0.10
                for cx, cz, rx, rz, _ in solids
            ):
                continue
            if any(math.hypot(x - cx, z - cz) < r for cx, cz, r, _, _ in flowers):
                continue
            stage.place(
                "coast_grass",
                x,
                z,
                rng.uniform(0.91, 1.14),
                rng.uniform(0, math.tau),
                0.015,
            )
    return points


def main():
    directory = ART.parent / "assets" / "ui"
    for i, key in enumerate(MODELS):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        dress(key, i + 11)
        light(*CARDS[i], (520, 200))
        photograph(directory / f"garden{i + 11}.png")


if __name__ == "__main__":
    main()
