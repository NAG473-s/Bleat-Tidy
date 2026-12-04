"""Verify the coastal GLB exports against the original markers and the finish scene contract."""

import json
import math
import unittest
from pathlib import Path

from test_alm import float_vectors, glb

ASSETS = Path(__file__).resolve().parents[1] / "assets"
GARDENS = ("strand", "salzwiese", "seedeich", "koog", "hallig")


class CoastExport(unittest.TestCase):
    def test_authored_gameplay_markers_match_the_templates(self):
        for file in GARDENS:
            with self.subTest(garden=file):
                scene, _ = glb(file)
                reference = json.loads(
                    (ASSETS / "gardens" / (file + ".gltf")).read_text()
                )["nodes"]
                markers = {n["name"]: n for n in scene["nodes"] if "mesh" not in n}
                self.assertEqual(len(scene["meshes"]), 1)
                for src in reference:
                    n = markers.pop(src["name"] + "." + file)
                    for prop, default in [
                        ("translation", [0, 0, 0]),
                        ("scale", [1, 1, 1]),
                        ("rotation", [0, 0, 0, 1]),
                    ]:
                        self.assertLess(
                            math.dist(src.get(prop, default), n.get(prop, default)),
                            0.0002,
                            (file, src["name"], prop),
                        )
                    self.assertEqual(src.get("extras", {}), n.get("extras", {}))
                self.assertTrue(
                    all(x.startswith(("Kai.", "Stroemung.")) for x in markers)
                )
                self.assertEqual(
                    sum(x.startswith("Kai.") for x in markers), int(file == "hallig")
                )

    def test_gulls_plants_and_gate_have_their_game_origins(self):
        doc, _ = glb("gull")
        self.assertEqual(len(doc["meshes"]), 2)
        wings = []
        for i, mesh in enumerate(doc["meshes"]):
            bounds = doc["accessors"][mesh["primitives"][0]["attributes"]["POSITION"]]
            lo, hi = bounds["min"], bounds["max"]
            self.assertLess(0.47, hi[2] - lo[2])
            self.assertLess(hi[2] - lo[2], 0.54)
            self.assertLess(abs(lo[1]), 0.06)
            wings.append(hi[0] - lo[0])
            self.assertIn("Resting" if i == 0 else "Flying", mesh["name"])
        self.assertGreater(wings[1], 3 * wings[0])
        for name in (
            "seaweed",
            "sluice_gate",
            "marram",
            "sea_aster",
            "sea_lavender",
            "coast_grass",
            "coast_grass_tall",
        ):
            doc, _ = glb(name)
            attr = doc["meshes"][0]["primitives"][0]["attributes"]
            self.assertIn("COLOR_0", attr)
            lo, hi = (doc["accessors"][attr["POSITION"]][key] for key in ("min", "max"))
            self.assertLess(abs(lo[1]), 0.06, name)
            if name == "seaweed":
                self.assertGreater(max(hi[0] - lo[0], hi[2] - lo[2]), 0.87)
                self.assertLess(hi[1], 0.13)
            if name in ("marram", "sea_aster", "sea_lavender"):
                self.assertTrue(0.27 < hi[1] < 0.45, (name, hi))
            if name == "sluice_gate":
                self.assertGreater(hi[1], 1.0)

    def test_the_scenery_leaves_the_largest_playing_field_clear(self):
        doc, data = glb("kueste_kulisse")
        self.assertEqual(doc["scenes"][0]["extras"]["sky_srgb"], "#C1DCE0")
        prim = doc["meshes"][0]["primitives"][0]
        xyz = float_vectors(doc, data, prim["attributes"]["POSITION"], 3)
        self.assertTrue(all(abs(x) >= 20 or abs(z) >= 12 for x, y, z in xyz if y > 0))
        self.assertGreater(max(p[1] for p in xyz), 4.0)

    def test_the_trawler_and_gulls_leave_the_quay_in_the_same_clip(self):
        doc, data = glb("kutter")
        (clip,) = doc["animations"]
        names = [n["name"] for n in doc["nodes"]]
        moving = {}
        for channel in clip["channels"]:
            target = channel["target"]
            if target["path"] != "translation":
                continue
            sampler = clip["samplers"][channel["sampler"]]
            values = float_vectors(doc, data, sampler["output"], 3)
            moving[names[target["node"]]] = values
            duration = doc["accessors"][sampler["input"]]["max"][0]
            self.assertAlmostEqual(duration, 10.0, places=2)
        hull = next(v for k, v in moving.items() if k.startswith("Shrimp trawler"))
        self.assertGreater(hull[-1][0] - hull[0][0], 6.0)
        self.assertGreater(hull[-1][2] - hull[0][2], 4.0)
        followers = [v for k, v in moving.items() if k.startswith("Following gull")]
        self.assertEqual(len(followers), 4)
        self.assertTrue(
            all(v[-1][0] - v[0][0] > 4 and min(p[1] for p in v) > 1 for v in followers)
        )


if __name__ == "__main__":
    unittest.main()
