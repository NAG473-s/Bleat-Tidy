"""Check the exported pastures, model poses and parade clip with stock Python."""

import json
import math
import struct
import unittest
from itertools import pairwise
from pathlib import Path

from alm_layouts import MEADOWS

MODELS = Path(__file__).resolve().parents[1] / "assets" / "models"


def glb(name):
    data = (MODELS / (name + ".glb")).read_bytes()
    size = struct.unpack_from("<I", data, 12)[0]
    return json.loads(data[20 : 20 + size]), memoryview(data)[28 + size :]


def float_vectors(doc, data, index, width):
    accessor = doc["accessors"][index]
    view = doc["bufferViews"][accessor["bufferView"]]
    offset = view.get("byteOffset", 0) + accessor.get("byteOffset", 0)
    stride = view.get("byteStride", width * 4)
    return [
        struct.unpack_from("<" + "f" * width, data, offset + i * stride) for i in range(accessor["count"])
    ]


def hut_block(doc, meadow):
    hx, hz = meadow.hut
    return next(
        n
        for n in doc["nodes"]
        if n["name"].startswith("Block.")
        and math.dist(n.get("translation", [0, 0, 0]), (hx, 0, hz)) < 0.001
    )


class AlpineExport(unittest.TestCase):
    def test_pasture_size_spawns_and_passages(self):
        for meadow in MEADOWS:
            with self.subTest(meadow=meadow.file):
                doc, _ = glb(meadow.file)
                nodes = doc["nodes"]
                kinds = {}
                for node in nodes:
                    if "mesh" not in node:
                        kinds.setdefault(node["name"].split(".")[0], []).append(node)
                w, d = meadow.half
                self.assertEqual(len(kinds["Weide"]), 1)
                self.assertEqual(kinds["Weide"][0]["scale"], [w, 1, d])
                for animal in ("Schaf", "Ziege"):
                    x, _, z = kinds[animal][0]["translation"]
                    self.assertLess(abs(x), w)
                    self.assertLess(abs(z), d)
                if meadow.river:
                    banks = kinds["Bach"]
                    self.assertTrue(all(type(n["extras"]["springbar"]) is bool for n in banks))
                    self.assertEqual({n["extras"]["springbar"] for n in banks}, {True, False})
                    bridge = kinds["Steg"][0]
                    self.assertTrue(kinds["Latsche"])
                    self.assertTrue(
                        any(
                            abs(
                                n.get("translation", [0, 0, 0])[2] - bridge.get("translation", [0, 0, 0])[2]
                            )
                            < n["scale"][2]
                            for n in banks
                        )
                    )
                self.assertEqual(len(kinds.get("Heuballen", [])), len(meadow.bales))
                for name, present in [
                    ("Wind", meadow.wind),
                    ("Glocke", meadow.bell),
                    ("Stall", meadow.barn),
                ]:
                    self.assertEqual(name in kinds, bool(present))

    def test_only_narrow_crossings_have_pale_stepping_stones(self):
        for meadow in (m for m in MEADOWS if m.river):
            with self.subTest(meadow=meadow.file):
                doc, data = glb(meadow.file)
                prim = doc["meshes"][0]["primitives"][0]
                points = float_vectors(doc, data, prim["attributes"]["POSITION"], 3)
                paint = float_vectors(doc, data, prim["attributes"]["COLOR_0"], 3)
                # The quartz on the flat tops distinguishes ford stones from ripples and the bridge.
                pale = [
                    p for p, (r, g, b) in zip(points, paint) if r > 0.80 and g > 0.80 and 0.66 < b < 0.72
                ]
                for node in doc["nodes"]:
                    if node["name"].split(".")[0] != "Bach":
                        continue
                    cx, _, cz = node.get("translation", [0, 0, 0])
                    width, _, length = node["scale"]
                    stones = [
                        (x - cx, y)
                        for x, y, z in pale
                        if abs(z - cz) < length and abs(x - cx) < width + 0.65
                    ]
                    if not node["extras"]["springbar"]:
                        self.assertFalse(stones, node["name"])
                        continue
                    for side in (-1, 1):
                        self.assertTrue(
                            any(
                                width - 0.10 < side * x < width + 0.55 and 0.14 < y < 0.21
                                for x, y in stones
                            )
                        )
                        self.assertTrue(any(0 < side * x < width and 0.06 < y < 0.11 for x, y in stones))

    def test_summit_yard_fence_touches_the_east_bank(self):
        doc, _ = glb("gipfelalm")
        fence = next(n for n in doc["nodes"] if n["name"] == "Block.001.gipfelalm")
        x, _, z = fence["translation"]
        bank = next(
            n
            for n in doc["nodes"]
            if n["name"].startswith("Bach.") and abs(n["translation"][2] - z) < n["scale"][2]
        )
        self.assertAlmostEqual(
            x - fence["scale"][0], bank["translation"][0] + bank["scale"][0], places=5
        )

    def test_pasture_animals_export_the_bevy_pose_order(self):
        for name in ("sheep", "goat", "cow"):
            with self.subTest(asset=name):
                doc, _ = glb(name)
                (mesh,) = doc["meshes"]
                (prim,) = mesh["primitives"]
                keys = ["Left stride", "Right stride", "Graze"]
                if name == "goat":
                    keys.append("Gather legs")
                if name in ("sheep", "goat"):
                    keys.append("Chew")
                if name == "sheep":
                    keys.append("Fliegen")
                if name in ("sheep", "goat"):
                    keys.extend([
                        "Look left", "Look right", "Mouthful", "Lift left pair", "Lift right pair",
                        "Blink", "Blink grazing", "Ear left", "Ear left grazing", "Ear right",
                        "Ear right grazing", "Breathe", "Flick tail",
                    ])
                self.assertEqual(mesh["extras"]["targetNames"], keys)
                self.assertEqual(mesh["weights"], [0] * len(keys))
                poses = [doc["accessors"][target["POSITION"]] for target in prim["targets"]]
                self.assertEqual(len(poses), len(keys))
                for foot in poses[:2]:
                    self.assertLess(foot["min"][2], -0.15)
                    self.assertGreater(foot["max"][2], 0.15)
                self.assertLess(poses[2]["min"][1], -0.4)  # The head reaches down to the plants.
                if name == "goat":
                    self.assertGreater(poses[3]["max"][1], 0.20)  # Hooves lift towards the belly.
                if name in ("sheep", "goat"):
                    jaw = poses[keys.index("Chew")]
                    self.assertGreater(jaw["max"][0], 0.045)  # The lower jaw moves sideways.
                    self.assertLess(jaw["min"][2], -0.07)
                    self.assertLess(poses[keys.index("Look left")]["min"][0], -0.12)
                    self.assertGreater(poses[keys.index("Look right")]["max"][0], .12)
                if name == "sheep":
                    flight = poses[keys.index("Fliegen")]
                    self.assertLess(flight["min"][2], -0.3)
                    self.assertGreater(flight["max"][2], 0.3)

    def test_hut_block_covers_the_exported_eaves(self):
        def linear(hex_colour):
            return tuple(((int(hex_colour[i : i + 2], 16) / 255 + 0.055) / 1.055) ** 2.4 for i in (0, 2, 4))

        # The eave logs and bargeboards form the outermost edges of the roof.
        paint = [linear(hex_colour) for hex_colour in ("b39a79", "d0b38b")]
        for meadow in MEADOWS:
            with self.subTest(meadow=meadow.file):
                doc, data = glb(meadow.file)
                prim = doc["meshes"][0]["primitives"][0]
                xyz = float_vectors(doc, data, prim["attributes"]["POSITION"], 3)
                rgb = float_vectors(doc, data, prim["attributes"]["COLOR_0"], 3)
                hx, hz = meadow.hut
                eaves = [
                    (abs(x - hx), abs(z - hz))
                    for (x, y, z), c in zip(xyz, rgb)
                    if y > 1
                    and abs(x - hx) < 2.5
                    and abs(z - hz) < 2.5
                    and any(math.dist(c, v) < 0.002 for v in paint)
                ]
                self.assertTrue(eaves)
                marker = hut_block(doc, meadow)
                self.assertIs(marker["extras"]["dach"], True)
                for extent, half in zip(map(max, zip(*eaves)), marker["scale"][::2]):
                    self.assertGreaterEqual(half + 0.00001, extent)
                    self.assertLess(half - extent, 0.012)

    def test_cow_routes_are_local_children(self):
        for meadow in MEADOWS:
            doc, _ = glb(meadow.file)
            nodes = doc["nodes"]
            cows = sorted((n for n in nodes if n["name"].split(".")[0] == "Kuh"), key=lambda n: n["name"])
            self.assertEqual(len(cows), len(meadow.cows))
            waypoints = {i for i, n in enumerate(nodes) if n["name"].startswith("Kuhweg.")}
            attached = []
            self.assertEqual(
                sum(bool(n.get("children")) for n in cows), sum(bool(route) for _, route in meadow.cows)
            )
            hx, hz = meadow.hut
            rx, _, rz = hut_block(doc, meadow)["scale"]
            for cow in cows:
                x, _, z = cow["translation"]
                route = [(x, z)]
                rotation = cow.get("rotation", [0, 0, 0, 1])
                yaw = 2 * math.atan2(rotation[1], rotation[3])
                w, d = meadow.half
                for index in sorted(cow.get("children", []), key=lambda i: nodes[i]["name"]):
                    node = nodes[index]
                    self.assertTrue(node["name"].startswith("Kuhweg."))
                    self.assertNotIn("mesh", node)
                    dx, _, dz = node.get("translation", [0, 0, 0])
                    px = x + math.cos(yaw) * dx + math.sin(yaw) * dz
                    pz = z - math.sin(yaw) * dx + math.cos(yaw) * dz
                    self.assertLess(abs(px), w)
                    self.assertLess(abs(pz), d)
                    attached.append(index)
                    route.append((px, pz))
                # Include the approach, the closing leg of each round and stationary cows.
                route.append(route[1] if len(route) > 1 else route[0])
                for a, b in pairwise(route):
                    steps = max(1, math.ceil(math.dist(a, b) / 0.10))
                    for j in range(steps + 1):
                        px = a[0] + (b[0] - a[0]) * j / steps
                        pz = a[1] + (b[1] - a[1]) * j / steps
                        distance = math.hypot(max(0, abs(px - hx) - rx), max(0, abs(pz - hz) - rz))
                        self.assertGreater(distance, 1.15, (meadow.file, cow["name"], a, b))
            self.assertCountEqual(attached, waypoints)

    def test_static_exports_preserve_the_ground_pivots(self):
        # Joining editable parts in another Blender scene must bake their evaluated transforms.
        for name, (low, high) in {
            "cow": (2.12, 2.35),
            "cow_festive": (1.40, 1.68),
            "hay_bale": (1.05, 1.16),
            "gentian_blue": (0.30, 0.39),
            "gentian_violet": (0.30, 0.39),
            "edelweiss": (0.29, 0.38),
            "scrub": (0.34, 0.55),
        }.items():
            with self.subTest(asset=name):
                doc, _ = glb(name)
                self.assertEqual(len(doc["meshes"]), 1)
                prim = doc["meshes"][0]["primitives"][0]
                self.assertIn("COLOR_0", prim["attributes"])
                positions = doc["accessors"][prim["attributes"]["POSITION"]]
                bottom, top = positions["min"], positions["max"]
                self.assertLess(abs(bottom[1]), 0.025)
                self.assertTrue(low < top[1] < high)
                if name.startswith("cow"):
                    expected_length = 2.70 if name == "cow" else 1.86
                    self.assertAlmostEqual(top[2] - bottom[2], expected_length, delta=0.06)
                    self.assertGreater(top[2], 0.95)
                if name == "scrub":
                    self.assertTrue(0.88 < top[0] - bottom[0] < 1.13)

    def test_all_four_walkers_pass_the_gate_in_order(self):
        doc, data = glb("almabtrieb")
        (clip,) = doc["animations"]
        self.assertEqual(clip["name"], "Almabtrieb")
        # Place the entire procession at Tor and drive it with one Bevy AnimationPlayer.
        self.assertEqual(len(doc["scenes"][doc.get("scene", 0)]["nodes"]), 1)
        crossings = {}
        for channel in clip["channels"]:
            node = doc["nodes"][channel["target"]["node"]]
            order = node.get("extras", {}).get("parade_order")
            if not order or channel["target"]["path"] != "translation":
                continue
            sampler = clip["samplers"][channel["sampler"]]
            xyz = float_vectors(doc, data, sampler["output"], 3)
            ts = float_vectors(doc, data, sampler["input"], 1)
            self.assertLess(xyz[0][2], 0)
            self.assertGreater(xyz[-1][2], 0)
            crossings[order] = next(t[0] for t, p in zip(ts, xyz) if p[2] >= 0)
            legs = [
                i
                for i in node["children"]
                if any(s in doc["nodes"][i]["name"] for s in (" | leg ", "walking boot"))
            ]
            self.assertGreaterEqual(len(legs), 2)
            self.assertTrue(
                all(
                    any(c["target"] == {"node": i, "path": "rotation"} for c in clip["channels"])
                    for i in legs
                )
            )
        self.assertEqual(sorted(crossings), [1, 2, 3, 4])
        self.assertTrue(all(crossings[i] < crossings[i + 1] for i in (1, 2, 3)))


if __name__ == "__main__":
    unittest.main()
