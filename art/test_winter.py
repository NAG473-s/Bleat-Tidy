"""Contracts between the winter source, the exported meshes and the running game."""

import json
import math
import struct
import unittest
import wave
from pathlib import Path

from test_alm import float_vectors, glb
from test_browse import apply_pose

ASSETS = Path(__file__).resolve().parents[1] / "assets"
GARDENS = ("winterweide", "dorfteich", "tannenhof", "rodelhang", "winterhof")


class WinterExport(unittest.TestCase):
    def test_playable_models_keep_the_marker_layout_and_the_finale_anchor(self):
        for name in GARDENS:
            doc, _ = glb(name)
            self.assertEqual(len(doc["meshes"]), 1)
            markers = {n["name"]: n for n in doc["nodes"] if "mesh" not in n}
            layout = json.loads((ASSETS / "gardens" / (name + ".gltf")).read_text())["nodes"]
            for original in layout:
                n = markers.pop(original["name"] + "." + name)
                for key, default in [
                    ("scale", [1, 1, 1]),
                    ("rotation", [0, 0, 0, 1]),
                    ("translation", [0, 0, 0]),
                ]:
                    self.assertLess(
                        math.dist(n.get(key, default), original.get(key, default)), 0.0002, (name, key)
                    )
                self.assertEqual(n.get("extras", {}), original.get("extras", {}))
            self.assertEqual(set(markers), {"Fest.winterhof"} if name == "winterhof" else set())
        doc, data = glb("winter_kulisse")
        self.assertEqual(doc["scenes"][0]["extras"]["sky_srgb"], "#DCE6EC")
        prim = doc["meshes"][0]["primitives"][0]
        self.assertTrue(
            all(
                abs(x) >= 20 or abs(z) >= 12
                for x, y, z in float_vectors(doc, data, prim["attributes"]["POSITION"], 3)
                if y > 0
            )
        )

    def test_cap_footprint_and_the_four_independent_rims(self):
        doc, data = glb("snow_cap")
        self.assertEqual(len(doc["meshes"]), 3)
        for mesh in doc["meshes"]:
            prim = mesh["primitives"][0]
            box = doc["accessors"][prim["attributes"]["POSITION"]]
            self.assertEqual(mesh["extras"]["targetNames"], ["East", "West", "South", "North"])
            for axis in (0, 2):
                self.assertAlmostEqual(box["max"][axis] - box["min"][axis], 0.87, places=3)
            self.assertTrue(0.16 < box["max"][1] < 0.195)
            base = float_vectors(doc, data, prim["attributes"]["POSITION"], 3)
            for i, target in enumerate(prim["targets"]):
                delta = [(0.0, 0.0, 0.0)] * len(base)
                apply_pose(doc, data, delta, target["POSITION"])
                axis = 0 if i < 2 else 2
                sign = 1 if i % 2 == 0 else -1
                self.assertTrue(any(v[1] < -0.07 for v in delta))
                self.assertTrue(all(abs(v[1]) < 0.001 for p, v in zip(base, delta) if sign * p[axis] < 0))
        doc, _ = glb("snowball")
        prim = doc["meshes"][0]["primitives"][0]
        dims = doc["accessors"][prim["attributes"]["POSITION"]]
        for lo, hi in zip(dims["min"], dims["max"]):
            self.assertLess(abs(hi + lo), 0.025)
            self.assertLess(abs(hi - lo - 1.10), 0.04)

    def test_plants_and_map_images_have_their_game_sizes(self):
        for name in (
            "christmas_rose",
            "snowdrop",
            "winter_heath",
            "winter_grass",
            "winter_grass_tall",
            "winter_stubble",
        ):
            doc, _ = glb(name)
            for mesh in doc["meshes"]:
                attr = mesh["primitives"][0]["attributes"]
                self.assertIn("COLOR_0", attr)
                pos = doc["accessors"][attr["POSITION"]]
                self.assertLess(abs(pos["min"][1]), 0.03)
                if name in ("christmas_rose", "snowdrop", "winter_heath"):
                    self.assertTrue(0.27 < pos["max"][1] < 0.45)
        for name, size in [("map_winter", (1944, 800))] + [
            (f"garden{i}", (520, 200)) for i in range(16, 21)
        ]:
            data = (ASSETS / "ui" / (name + ".png")).read_bytes()
            self.assertEqual(struct.unpack_from(">II", data, 16), size)

    def test_lamps_ignite_in_order_and_the_guests_reach_the_stable(self):
        doc, data = glb("winterfest")
        (clip,) = doc["animations"]
        lit = {}
        walked = set()
        for ch in clip["channels"]:
            name = doc["nodes"][ch["target"]["node"]]["name"]
            path = ch["target"]["path"]
            sampler = clip["samplers"][ch["sampler"]]
            if path == "scale" and name.startswith("Lantern "):
                ts = float_vectors(doc, data, sampler["input"], 1)
                vals = float_vectors(doc, data, sampler["output"], 3)
                self.assertLess(vals[0][0], 0.02)
                self.assertGreater(vals[-1][0], 0.95)
                self.assertAlmostEqual(ts[-1][0], 9.0)
                lit[name] = next(t[0] for t, v in zip(ts, vals) if v[0] > 0.6)
            if path == "translation":
                poses = float_vectors(doc, data, sampler["output"], 3)
                if math.dist(poses[0], poses[-1]) > 0.9:
                    walked.add(name)
        times = [lit[f"Lantern {i} | light"] for i in range(1, 6)]
        self.assertTrue(all(0.9 < b - a < 1.1 for a, b in zip(times, times[1:])))
        self.assertTrue(
            {
                "The dairymaid from the Alm",
                "The keeper from the village",
                "Liesel and her festival bell",
                "01 Hare",
                "02 Hedgehog",
                "03 Mallard",
                "Coastal gull | gliding in",
            }
            <= walked
        )

    def test_winter_audio_format_and_cycles(self):
        for name, duration in [
            ("music_winter", 102.72),
            ("snowfall", 2),
            ("snowball", 0.80),
            ("ice_slide", 2.4),
            ("snow_scrape", 0.4),
        ]:
            with wave.open(str(ASSETS / "audio" / (name + ".wav"))) as clip:
                self.assertEqual(
                    (clip.getnchannels(), clip.getsampwidth(), clip.getframerate()), (1, 2, 22050)
                )
                self.assertAlmostEqual(clip.getnframes() / clip.getframerate(), duration, places=3)
