"""Contracts for the Bevy mesh indices and the two articulated wings of each flowerbed visitor."""

import unittest

from test_alm import float_vectors, glb
from test_browse import apply_pose


class VisitorExport(unittest.TestCase):
    def test_painted_wings_fold_and_open_on_both_sides_of_the_body(self):
        doc, data = glb("blossom_visitors")
        names = ["01 European peacock", "02 Mountain apollo", "03 Common blue", "04 European robin"]
        self.assertEqual([mesh["name"] for mesh in doc["meshes"]], names)
        for mesh in doc["meshes"]:
            with self.subTest(visitor=mesh["name"]):
                (prim,) = mesh["primitives"]
                self.assertIn("COLOR_0", prim["attributes"])
                self.assertEqual(mesh["extras"]["targetNames"], ["Upstroke", "Downstroke"])
                rest = float_vectors(doc, data, prim["attributes"]["POSITION"], 3)
                for side in (-1, 1):
                    reach = max(side * p[0] for p in rest)
                    raised, lowered = rest.copy(), rest.copy()
                    apply_pose(doc, data, raised, prim["targets"][0]["POSITION"])
                    apply_pose(doc, data, lowered, prim["targets"][1]["POSITION"])
                    wing = [(a, b) for p, a, b in zip(rest, raised, lowered) if side * p[0] > 0.06]
                    self.assertGreater(max(a[1] - b[1] for a, b in wing), 0.15)
                    extent = max(side * p[0] for p in raised)
                    if mesh["name"] == "04 European robin":
                        self.assertGreater(extent - reach, 0.12)
                    else:
                        self.assertGreater(reach - extent, 0.12)
                    # Wing animation keeps the body, beak or antenna bases fixed.
                    core = [p for p, q in zip(rest, raised) if p == q and abs(p[0]) < 0.016]
                    self.assertGreater(len(core), 40)

    def test_all_regional_flowers_have_low_rosettes_and_painted_fragments(self):
        species = [
            "flower_pink",
            "flower_yellow",
            "flower_white",
            "gentian_blue",
            "gentian_violet",
            "edelweiss",
            "marram",
            "sea_lavender",
            "sea_aster",
            "christmas_rose",
            "snowdrop",
            "winter_heath",
            "tulip", "daffodil", "crocus", "lavender", "cornflower", "poppy",
        ]
        for name, suffix in [("flower_rosettes", "crown"), ("flower_clippings", "clipping")]:
            doc, _ = glb(name)
            self.assertEqual(
                [m["name"] for m in doc["meshes"]],
                [f"{i:02} {key} {suffix}" for i, key in enumerate(species, 1)],
            )
            for mesh in doc["meshes"]:
                with self.subTest(asset=mesh["name"]):
                    (primitive,) = mesh["primitives"]
                    attributes = primitive["attributes"]
                    self.assertIn("COLOR_0", attributes)
                    box = doc["accessors"][attributes["POSITION"]]
                    size = [b - a for a, b in zip(box["min"], box["max"])]
                    if suffix == "crown":
                        self.assertLess(box["max"][1], 0.08)
                        self.assertGreater(max(size[0], size[2]), 0.15)
                    else:
                        self.assertTrue(0.06 < max(size) < 0.18)
