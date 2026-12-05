"""Contracts between the orchard and estate models, the map and Bevy."""

import json
import math
import struct
import unittest
from pathlib import Path

from test_alm import glb

ROOT = Path(__file__).resolve().parents[1]
GARDENS = (
    "loewenzahnwiese",
    "laemmerweide",
    "aprilgarten",
    "laemmerpferch",
    "maiwiese",
    "kirschgarten",
    "rosengarten",
    "heckenzimmer",
    "spielplatz",
    "seegut",
)


class SeasonExport(unittest.TestCase):
    def test_authored_gardens_preserve_each_shipped_gameplay_marker(self):
        for name in GARDENS:
            with self.subTest(garden=name):
                doc, _ = glb(name)
                (mesh,) = doc["meshes"]
                (prim,) = mesh["primitives"]
                self.assertIn("COLOR_0", prim["attributes"])
                template = json.loads(
                    (ROOT / "assets/gardens" / (name + ".gltf")).read_text()
                )
                markers = {
                    n["name"].removesuffix("." + name): n
                    for n in doc["nodes"]
                    if "mesh" not in n
                }
                for ref in template["nodes"]:
                    node = markers.pop(ref["name"])
                    for prop, default in [
                        ("translation", [0, 0, 0]),
                        ("scale", [1, 1, 1]),
                        ("rotation", [0, 0, 0, 1]),
                    ]:
                        val, expected = node.get(prop, default), ref.get(prop, default)
                        if (
                            prop == "rotation"
                            and sum(a * b for a, b in zip(val, expected)) < 0
                        ):
                            val = [-a for a in val]
                        for coord, source in zip(val, expected):
                            self.assertAlmostEqual(coord, source, places=4)
                    self.assertEqual(node.get("extras", {}), ref.get("extras", {}))
                ripples = [key for key in markers if key.startswith("Wasserkreis.")]
                self.assertEqual(
                    len(ripples), 6 if name in {"aprilgarten", "maiwiese"} else 0
                )
                for key in ripples:
                    self.assertGreater(markers.pop(key)["translation"][1], 0.05)
                self.assertEqual(
                    set(markers), {"Maifest"} if name == "maiwiese" else set()
                )

    def test_joint_positions_and_source_units_match_the_game(self):
        for name, keys, slots, axis, low, high in [
            (
                "lamb",
                ["Left stride", "Right stride", "Graze", "Chew"],
                1,
                2,
                0.60,
                0.72,
            ),
            ("dandelion", ["Tips", "Shoots", "Stems"], 1, 0, 1.65, 2.1),
            ("cherry_tree", ["Schuetteln"], 2, 1, 4.0, 6.0),
            ("pressure_plate", ["Gedrueckt"], 2, 0, 1.16, 1.21),
            ("raindrop", [], 1, 1, 0.119, 0.121),
            ("dandelion_seed", [], 1, 0, 0.071, 0.083),
            ("cherry", [], 1, 1, 0.060, 0.075),
            ("swing_gate", [], 1, 0, 1.58, 1.69),
        ]:
            with self.subTest(model=name):
                doc, _ = glb(name)
                self.assertEqual(len(doc["meshes"]), slots)
                m = doc["meshes"][0]
                self.assertEqual(m.get("extras", {}).get("targetNames", []), keys)
                prim = m["primitives"][0]
                box = doc["accessors"][prim["attributes"]["POSITION"]]
                self.assertTrue(
                    low <= box["max"][axis] - box["min"][axis] <= high, name
                )
                if name == "swing_gate":
                    self.assertGreater(box["min"][0], -0.07)
                if name == "pressure_plate":
                    press = doc["accessors"][prim["targets"][0]["POSITION"]]
                    self.assertLess(press["min"][1], -0.06)
                    self.assertAlmostEqual(press["max"][1], 0.0)
        doc, _ = glb("seesaw")
        self.assertEqual(
            [m["name"] for m in doc["meshes"]], ["01 Pivot stand", "02 Rocking plank"]
        )
        plank = doc["meshes"][1]["primitives"][0]
        bounds = doc["accessors"][plank["attributes"]["POSITION"]]
        self.assertAlmostEqual(bounds["min"][0], -1.8)
        self.assertAlmostEqual(bounds["max"][0], 1.8)

    def test_both_films_animate_around_their_anchor_for_nine_seconds(self):
        for name, dancer in [
            ("maifest", "Ribbon dance"),
            ("flossfahrt", "Raft carrying the party"),
        ]:
            doc, _ = glb(name)
            (clip,) = doc["animations"]
            animated = {
                doc["nodes"][c["target"]["node"]]["name"] for c in clip["channels"]
            }
            self.assertIn(dancer, animated)
            self.assertGreaterEqual(len(animated), 6)
            end = max(doc["accessors"][s["input"]]["max"][0] for s in clip["samplers"])
            self.assertTrue(math.isclose(end, 9.0, abs_tol=1 / 24))

    def test_map_images_have_the_dimensions_used_by_bevy(self):
        for name, size in [
            *((f"garden{i}", (520, 200)) for i in range(21, 31)),
            ("map_fruehling", (1944, 800)),
            ("map_sommer", (1944, 800)),
            ("icon_cherry", (64, 64)),
        ]:
            with self.subTest(image=name):
                with (ROOT / "assets/ui" / (name + ".png")).open("rb") as f:
                    header = f.read(26)
                self.assertEqual(header[:8], b"\x89PNG\r\n\x1a\n")
                self.assertEqual(struct.unpack_from(">II", header, 16), size)
                if name == "icon_cherry":
                    self.assertIn(header[25], (4, 6))
